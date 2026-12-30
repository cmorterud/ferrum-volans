//! Mechs that fly at buildings on the afterburner with the blade out.
#![allow(clippy::float_arithmetic)]

use mech_sim::{
    EventKind, Fate, Footing, Fp, Input, Loadout, MissionKind, Place, PropKind, Solid, Stance, Tuning, Vec3Fp, World, fp_int,
    mech::forward,
};

/// A mech that comes at the middle of this side of a block, launched so that it is there in a moment.
fn launched(place: Place, block: &Solid, yaw: u16) -> World {
    let mut world = World::new(place.arena(), Tuning { topple_on: Fp::ONE, ..Tuning::default() }, 2);
    let way = forward(yaw);
    let size = block.max - block.min;
    let half = if way.x.abs() > way.z.abs() { size.x } else { size.z } / 2;
    let clouds = world.arena.storm.map_or(Fp::ZERO, |storm| storm.top + fp_int(20));
    let foot = block.min.y.max(world.arena.floor).max(Fp::ZERO).max(clouds);
    let at = Vec3Fp::up(foot).with_flat(block.middle().flat() - way.scaled(half + fp_int(45)));
    world.mechs[1].position = Vec3Fp::ints(-960, 0, 960);
    let mech = &mut world.mechs[0];
    (mech.position, mech.velocity) = (at, Vec3Fp::ZERO.with_flat(way.scaled(fp_int(400))));
    (mech.aim_yaw, mech.body_yaw, mech.burn_yaw, mech.burn_pitch) = (yaw, yaw, yaw, 0);
    (mech.burn_ticks, mech.charge, mech.boosting) = (70, Fp::ONE, true);
    mech.blade.stance = Stance::Drawn;
    world
}

struct Ran {
    went_in: Option<u32>,
    came_out: Option<u32>,
    hit: bool,
    slowest: f32,
}

fn fly(world: &mut World, yaw: u16, ticks: u32) -> Ran {
    let mut ran = Ran { went_in: None, came_out: None, hit: false, slowest: f32::MAX };
    for tick in 0..ticks {
        world.step(&[Input { yaw, ..Input::default() }, Input::default()]);
        for event in world.events.iter().filter(|event| event.mech == 0) {
            match event.kind {
                EventKind::BurstIn { .. } => ran.went_in = ran.went_in.or(Some(tick)),
                EventKind::BurstOut { .. } => ran.came_out = ran.came_out.or(Some(tick)),
                EventKind::HitWall { .. } => ran.hit |= ran.came_out.is_none(),
                _ => {}
            }
        }
        if ran.came_out.is_none() {
            ran.slowest = ran.slowest.min(world.mechs[0].velocity.length().to_num());
        }
    }
    ran
}

/// Whether somebody can be launched from there at all.
fn is_free(world: &World) -> bool {
    let (at, half) = (world.mechs[0].position, world.arena.half);
    let inside =
        |solid: &Solid| solid.under(at.flat(), fp_int(5)) && solid.max.y > at.y + fp_int(3) && solid.min.y < at.y + fp_int(18);
    at.x.abs() < half && at.z.abs() < half && !world.arena.solids.iter().any(inside)
}

const WAYS: [u16; 4] = [0, 0x4000, 0x8000, 0xC000];

/// Houses, towers and hulls, but not the floors that people stand on.
fn is_in_the_way(solid: &Solid) -> bool {
    let size = solid.max - solid.min;
    solid.max.y > 24 && size.y > 20
}

#[test]
fn every_building_of_every_arena_is_cut_from_every_side() {
    for place in Place::ALL {
        let (mut flown, mut held, mut slowed) = (0, Vec::new(), 0);
        for block in place.arena().solids.iter().filter(|block| is_in_the_way(block)) {
            for yaw in WAYS {
                let mut world = launched(place, block, yaw);
                if !is_free(&world) {
                    continue;
                }
                // The longest are 700 m through.
                let ran = fly(&mut world, yaw, 90);
                // Some start in the middle of a row of fuel tanks.
                if !world.mechs[0].alive() {
                    continue;
                }
                flown += 1;
                if ran.came_out.is_none() || ran.hit {
                    held.push((block.middle(), yaw));
                }
                slowed += u32::from(ran.slowest < 330.0);
            }
        }
        println!("{}: {flown} flown, {} held, {slowed} slowed", place.name(), held.len());
        if place == Place::FrozenSea {
            assert_eq!(held.len(), flown, "its waves are all of one piece");
            continue;
        }
        // What is left are places that nobody gets to at that height.
        assert!(held.len() * 50 <= flown, "{}: {held:?}", place.name());
        assert!(slowed * 50 <= flown as u32, "{}: {slowed}", place.name());
    }
}

/// A building of the colony of this height, and one of its size.
fn building(place: Place, wanted: impl Fn(&Solid) -> bool) -> Solid {
    *place.arena().solids.iter().find(|solid| wanted(solid)).expect("there is one")
}

fn mark(world: &World) -> usize {
    world.ruins.passages.first().expect("somebody went through").landmark
}

fn house(place: Place, high: std::ops::Range<i32>) -> Solid {
    let arena = place.arena();
    let wide = |solid: &Solid| {
        let size = solid.max - solid.min;
        solid.min.y == 0
            && size.x.min(size.z) > 50
            && high.contains(&size.y.to_num::<i32>())
            && arena.landmark_of(solid).is_none()
    };
    building(place, |solid| wide(solid) && WAYS[..3].iter().all(|yaw| is_free(&launched(place, solid, *yaw))))
}

#[test]
fn a_wide_building_slips_along_the_cut_and_stands_open() {
    let block = house(Place::Drum, 40..75);
    let mut world = launched(Place::Drum, &block, 0);
    let ran = fly(&mut world, 0, 60);
    assert!(ran.went_in.is_some() && ran.came_out.is_some() && !ran.hit);
    let one = mark(&world);
    assert_eq!(world.arena.landmarks[one].fate, Fate::Slips);
    let cut = world.wear(one).cut.expect("the blade went through it");
    assert!(cut.iter().all(|end| end.y > block.min.y && end.y < block.max.y), "{cut:?}");
    // Its walls still stop shots and people, and there is a way through.
    let [from, to] = world.ruins.passages[0].path;
    let middle = (from + to).scaled(Fp::lit("0.5")) + Vec3Fp::up(fp_int(9));
    assert!(world.arena.solids.iter().all(|solid| solid.closest(middle) != middle), "it is open");
    let beside = middle + Vec3Fp::ints(18, 0, 0);
    assert!(world.arena.solids.iter().any(|solid| solid.closest(beside) == beside), "the rest stands");
}

#[test]
fn a_slim_one_topples_out_of_the_way() {
    let block = house(Place::Drum, 90..400);
    let mut world = launched(Place::Drum, &block, 0);
    let ran = fly(&mut world, 0, 30);
    assert!(ran.came_out.is_some() && !ran.hit);
    let one = mark(&world);
    assert_eq!((world.arena.landmarks[one].fate, world.wear(one).footing), (Fate::Topples, Footing::Falls));
    let lane = world.ruins.toppling[0].lane.way();
    assert!(lane.x.abs() > 0.6, "to the side of whoever goes through it: {lane:?}");
}

#[test]
fn what_is_left_of_it_is_no_harder_to_get_through() {
    let block = house(Place::Drum, 40..75);
    let mut world = launched(Place::Drum, &block, 0);
    fly(&mut world, 0, 200);
    // Across the way that they went before.
    let start = launched(Place::Drum, &block, 0x4000);
    world.mechs[0] = start.mechs[0].clone();
    let ran = fly(&mut world, 0x4000, 60);
    assert!(ran.went_in.is_some() && ran.came_out.is_some() && !ran.hit);
    let one = mark(&world);
    // Its halves are more than one block.
    assert!(world.ruins.passages.iter().filter(|passage| passage.landmark == one).count() >= 2);
}

/// How far they are after a second and a half.
fn gets(world: &mut World) -> (bool, f32) {
    let from = world.mechs[0].position;
    let ran = fly(world, 0, 60);
    (ran.went_in.is_some(), (world.mechs[0].position - from).length().to_num())
}

#[test]
fn it_takes_the_blade_and_the_afterburner() {
    let block = house(Place::Drum, 40..75);
    let (cuts, far) = gets(&mut launched(Place::Drum, &block, 0));
    assert!(cuts && far > 300.0, "{far}");
    let mut away = launched(Place::Drum, &block, 0);
    away.mechs[0].blade.stance = Stance::Guns;
    let mut slow = launched(Place::Drum, &block, 0);
    (slow.mechs[0].burn_ticks, slow.mechs[0].charge, slow.mechs[0].boosting) = (0, Fp::ZERO, false);
    slow.mechs[0].velocity = Vec3Fp::ints(0, 0, -100);
    let mut off = launched(Place::Drum, &block, 0);
    off.tuning.topple_on = Fp::ZERO;
    for (mut world, why) in [(away, "without a blade"), (slow, "at a walk"), (off, "where it is switched off")] {
        let (cuts, far) = gets(&mut world);
        assert!(!cuts && far < 200.0, "{why}: {far}");
        assert!(world.ruins.passages.is_empty());
    }
}

#[test]
fn a_mech_in_front_of_the_building_comes_first() {
    let block = house(Place::Drum, 40..75);
    let mut world = launched(Place::Drum, &block, 0);
    let foe = world.mechs[0].position + Vec3Fp::ints(0, 0, -30);
    world.mechs[1].position = foe;
    world.step(&[Input::default(), Input::default()]);
    assert!(world.ruins.bursts.is_empty(), "a clash is not to be spoiled");
}

#[test]
fn cargo_in_the_way_is_cut_too() {
    let arena = Place::Colony.arena();
    let clear = |solid: &Solid| {
        let world = launched(Place::Colony, solid, 0);
        is_free(&world) && solid.min.y == 0
    };
    let (prop, one) = arena.props().iter().enumerate().find(|(_, one)| one.kind == PropKind::Cargo && clear(&one.solid)).unwrap();
    let mut world = launched(Place::Colony, &one.solid, 0);
    let mut cut = false;
    for _ in 0..30 {
        world.step(&[Input::default(), Input::default()]);
        cut |= world
            .events
            .iter()
            .any(|event| matches!(event.kind, EventKind::PropBroken { prop: broken, cut: true, .. } if broken == prop));
    }
    assert!(cut);
}

#[test]
fn it_goes_the_same_way_every_time() {
    let block = house(Place::Drum, 40..75);
    let run = || {
        let mut world = launched(Place::Drum, &block, 0x8000);
        (0..120)
            .map(|_| {
                world.step(&[Input { yaw: 0x8000, ..Input::default() }, Input::default()]);
                world.checksum()
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(run(), run());
}

#[test]
fn missions_keep_the_walls_that_they_need() {
    // How many blocks of each place give way, from the front.
    let cut = |place: Place, wanted: &dyn Fn(&Solid) -> bool| {
        let blocks: Vec<_> = place.arena().solids.iter().filter(|solid| wanted(solid)).copied().collect();
        let through = |block: &&Solid| {
            WAYS.iter().any(|yaw| {
                let mut world = launched(place, block, *yaw);
                is_free(&world) && fly(&mut world, *yaw, 50).went_in.is_some()
            })
        };
        (blocks.iter().filter(through).count(), blocks.len())
    };
    // The houses along the way of the fortress that walks.
    let (cuts, all) = cut(Place::Outskirts, &|solid| solid.max.y > 60 && solid.max.x - solid.min.x < 90);
    assert_eq!(cuts, all);
    assert!(all > 10);
    // The wall of the fortress on the coast, with its gate.
    let wall = |solid: &Solid| solid.min.y == 0 && solid.max.y == 110;
    let (cuts, all) = cut(Place::Cape, &wall);
    assert_eq!((cuts, all), (0, 12));
    for place in [Place::Gravamen, Place::Candlemas, Place::Bulkhead, Place::Halyard] {
        assert_eq!(cut(place, &|_| true).0, 0, "{place:?} is a hull");
    }
}

#[test]
fn wrecks_that_float_at_an_angle_are_torn_open() {
    let arena = Place::Drift.arena();
    let (mut flown, mut held) = (0, Vec::new());
    for (number, hulk) in arena.hulks.iter().enumerate().filter(|(_, hulk)| !hulk.level) {
        for yaw in WAYS {
            let way = Vec3Fp::ZERO.with_flat(forward(yaw));
            let mut world = launched(Place::Drift, &arena.solids[0], yaw);
            world.mechs[0].position = hulk.middle - way.scaled(hulk.reach + fp_int(40)) - Vec3Fp::up(fp_int(9));
            let ran = fly(&mut world, yaw, 90);
            let bored = world.ruins.bores.iter().any(|bore| bore.hulk == number);
            flown += 1;
            let far = (world.mechs[0].position - hulk.middle).dot(way);
            if ran.hit || far < hulk.reach.min(fp_int(60)) || ran.slowest < 330.0 && bored {
                held.push((hulk.name, hulk.middle, yaw, bored, far, ran.slowest));
            }
        }
    }
    println!("{flown} flown, {held:?} held");
    assert!(held.len() * 20 <= flown, "{} of {flown}: {held:?}", held.len());
}

#[test]
fn whoever_brakes_among_what_they_brought_down_is_not_stuck() {
    let tuning = Tuning { topple_on: Fp::ONE, ..Tuning::default() };
    let mut world = World::for_mission(MissionKind::Aftershock, tuning, Loadout::default(), Loadout::default());
    let mut longest = (0, Vec3Fp::ZERO, 0);
    // All in the same city, so that more and more of it lies about.
    for block in Place::Outskirts.arena().solids.iter().filter(|block| is_in_the_way(block)) {
        for start in WAYS {
            let mut mech = launched(Place::Outskirts, block, start).mechs[0].clone();
            mech.position = mech.position - Vec3Fp::ZERO.with_flat(forward(start).scaled(fp_int(125)));
            (mech.velocity, mech.burn_ticks) = (Vec3Fp::ZERO, 80);
            world.mechs[0] = mech;
            let (mut stays, mut yaw) = (0, start);
            for tick in 0..210 {
                // It brakes and turns round.
                let back = if (60..75).contains(&tick) { -127 } else { 0 };
                yaw = yaw.wrapping_add(if (75..107).contains(&tick) { 0x0400 } else { 0 });
                let mut inputs = vec![Input::default(); world.mechs.len()];
                inputs[0] = Input { yaw, move_forward: back, ..Input::default() };
                world.step(&inputs);
                stays = if world.is_in_a_wall(0) { stays + 1 } else { 0 };
                if stays > longest.0 {
                    longest = (stays, block.middle(), start);
                }
            }
        }
    }
    // The deepest building in the city takes about a second at the pace whoever has braked still gets out with.
    assert!(longest.0 < 65, "{longest:?}");
}

#[test]
fn whoever_sinks_in_a_wall_comes_out_on_top_of_the_floor_behind_it() {
    // One of the legs of the cable's foot, over the deck that it carries. A strike in there pulls a mech down.
    let leg = building(Place::Tether, |block| block.min.x == 48 && block.min.z == 48 && block.max.y == 96);
    let yaw = WAYS.into_iter().find(|yaw| forward(*yaw).z < fp_int(-1) / 2).unwrap();
    let mut world = launched(Place::Tether, &leg, yaw);
    world.mechs[0].position.y = fp_int(88);
    let mut before = world.mechs[0].position;
    for _ in 0..60 {
        if world.is_in_a_wall(0) {
            world.mechs[0].position.y -= Fp::ONE;
        }
        world.step(&[Input { yaw, ..Input::default() }, Input::default()]);
        let at = world.mechs[0].position;
        assert!((at - before).length() < 12, "it is thrown from {before:?} to {at:?}");
        before = at;
        if world.events.iter().any(|event| event.mech == 0 && matches!(event.kind, EventKind::BurstOut { .. })) {
            assert!(at.y >= fp_int(85) && is_free(&world), "it comes out at {at:?}");
            return;
        }
    }
    panic!("it never got through");
}
