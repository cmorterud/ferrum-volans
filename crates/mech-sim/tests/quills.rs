//! The needles that open as a fan round their target: when they are there, who gets out of it and how.
#![allow(clippy::float_arithmetic)]

use mech_sim::{
    Alarm, Arena, Bot, Buttons, EventKind, Fp, Input, Loadout, Place, Quill, Slot, Solid, Tuning, Vec3Fp, Weapon, World, fp_int,
};

fn spiny() -> Loadout {
    let mut made = Loadout::default();
    made.set(Slot::RightHand, "entourage").unwrap();
    made
}

/// One with spines, and the standard mech over there, looking at it.
fn facing(far: i32, solids: Vec<Solid>) -> World {
    let arena = Arena::new(fp_int(3_000), fp_int(1_000), solids, [(Vec3Fp::ZERO, 0), (Vec3Fp::ints(0, 0, -far), 0x8000)]);
    World::with_loadouts(arena, Tuning::default(), &[spiny(), Loadout::default()])
}

struct Seen {
    launched: usize,
    hit: usize,
    /// Ticks that somebody had to see it coming.
    warned: u32,
    /// The most that hung there at once.
    hung: usize,
}

/// Locks, fires once, and sees what comes of it. The other one does what `does` says, given how many ticks the needles
/// have hung by then.
fn once(world: &mut World, button: Buttons, does: impl Fn(Option<u32>) -> Input) -> Seen {
    let mut seen = Seen { launched: 0, hit: 0, warned: 0, hung: 0 };
    let mut hung = None;
    for tick in 0..260 {
        let pulled = (60..63).contains(&tick);
        let mine = Input { buttons: if pulled { button } else { Buttons::default() }, yaw: toward(world), ..Input::default() };
        let theirs = does(hung);
        world.step(&[mine, Input { yaw: 0x8000_u16.wrapping_add(theirs.yaw), ..theirs }]);
        let hangs = world.projectiles.iter().filter(|shot| matches!(world.quill(shot), Some(Quill::Hangs(_)))).count();
        if hangs > 0 {
            assert!(world.is_ringed(1) && !world.is_ringed(0));
            assert_eq!(world.alarm(1), Some(Alarm { weapon: Weapon::Quill, now: true }));
            assert_eq!(world.alarm(0), None);
            seen.warned += 1;
            seen.hung = seen.hung.max(hangs);
            hung = Some(hung.map_or(0, |ticks| ticks + 1));
        } else if hung.is_some() {
            hung = hung.map(|ticks| ticks + 1);
        }
        for event in &world.events {
            match event.kind {
                EventKind::Launched { weapon: Weapon::Quill, .. } => seen.launched += 1,
                EventKind::Hit { weapon: Weapon::Quill, .. } => seen.hit += 1,
                _ => {}
            }
        }
    }
    assert!(world.projectiles.is_empty(), "they are gone after that");
    seen
}

/// Where the first one has to look to see the other.
fn toward(world: &World) -> u16 {
    let gap = world.mechs[1].position - world.mechs[0].position;
    let turn = (-gap.x.to_num::<f64>()).atan2(-gap.z.to_num::<f64>()) / std::f64::consts::TAU;
    (turn * 65_536.0).round() as i32 as u16
}

/// Goes this way all the time.
fn going(right: i8, forward: i8) -> Input {
    Input { move_right: right, move_forward: forward, ..Input::default() }
}

/// The same, and a dash that way so many ticks after they stopped round it.
fn dashes(after: u32, way: (i8, i8), before: (i8, i8)) -> impl Fn(Option<u32>) -> Input {
    move |hung| match hung {
        Some(ticks) if ticks >= after => {
            let buttons = if ticks < after + 14 { Buttons::QUICK_BOOST } else { Buttons::default() };
            Input { buttons, ..going(way.0, way.1) }
        }
        _ => going(before.0, before.1),
    }
}

#[test]
fn all_of_them_hang_there_together_and_strike_whoever_goes_on_as_before() {
    for far in [70, 150, 300] {
        for way in [(0, 0), (127, 0), (-127, 0), (60, 110), (90, -90)] {
            // It would run into the one who fires.
            if far < 100 && way.1 > 0 {
                continue;
            }
            let seen = once(&mut facing(far, vec![]), Buttons::RIGHT_HAND, |_| going(way.0, way.1));
            assert_eq!((seen.launched, seen.hung), (14, 14), "from {far} m");
            assert!(seen.warned >= 18, "{} ticks", seen.warned);
            assert!(seen.hit >= 12, "from {far} m, going {way:?}: {} hit", seen.hit);
        }
    }
}

#[test]
fn a_dash_out_of_the_open_side_beats_nearly_all_of_them() {
    for far in [90, 150, 300] {
        for before in [(0, 0), (127, 0), (-90, 90)] {
            for way in [(0, 127), (0, -127)] {
                let hits: Vec<usize> = (0..12)
                    .map(|after| once(&mut facing(far, vec![]), Buttons::RIGHT_HAND, dashes(after, way, before)).hit)
                    .collect();
                assert!(hits.iter().all(|hit| *hit <= 2), "from {far} m, {way:?} after {before:?}: {hits:?}");
            }
        }
    }
}

#[test]
fn a_dash_to_the_side_meets_some_of_them() {
    let hit = |way| -> usize {
        (0..12).map(|after| once(&mut facing(150, vec![]), Buttons::RIGHT_HAND, dashes(after, way, (0, 0))).hit).sum()
    };
    let (side, back) = (hit((127, 0)), hit((0, -127)));
    assert!(side > back && side < 12 * 6, "{side} going sideways and {back} going back");
}

#[test]
fn the_other_trigger_sends_four_sooner() {
    let fan = once(&mut facing(150, vec![]), Buttons::RIGHT_HAND, |_| going(0, 0));
    let few = once(&mut facing(150, vec![]), Buttons::LEFT_HAND, |_| going(0, 0));
    assert_eq!((few.launched, few.hung, few.hit), (4, 4, 4));
    assert!(few.warned < fan.warned && few.warned >= 12, "{} and {}", few.warned, fan.warned);
}

#[test]
fn a_wall_in_front_catches_them() {
    let wall = Solid { min: Vec3Fp::ints(-90, 0, -120), max: Vec3Fp::ints(90, 90, -110) };
    let mut world = facing(150, vec![wall]);
    let mut hit = 0;
    for tick in 0..260 {
        // Locked through the wall, as if they had just gone behind it.
        (world.mechs[0].lock_target, world.mechs[0].locked, world.mechs[0].lock) = (Some(1), true, Fp::ONE);
        let buttons = if tick < 3 { Buttons::RIGHT_HAND } else { Buttons::default() };
        world.step(&[Input { buttons, ..Input::default() }, going(0, 0)]);
        hit += world.events.iter().filter(|event| matches!(event.kind, EventKind::Hit { .. })).count();
    }
    assert_eq!(hit, 0);
}

#[test]
fn without_a_target_they_close_in_on_what_the_view_is_on() {
    let mut world = facing(800, vec![]);
    let mut nearest = Fp::MAX;
    for tick in 0..200 {
        let buttons = if tick < 3 { Buttons::RIGHT_HAND } else { Buttons::default() };
        world.mechs[0].lock = Fp::ZERO;
        world.step(&[Input { buttons, pitch: 0x0400, ..Input::default() }, going(0, 0)]);
        for shot in world.projectiles.iter().filter(|shot| shot.committed) {
            nearest = nearest.min((shot.position - world.mechs[0].middle()).length());
        }
    }
    assert!(nearest < Fp::MAX, "they get there without anybody to go for");
}

#[test]
fn a_fight_with_them_is_the_same_every_time() {
    let run = || {
        let mut world = World::with_loadouts(Place::Colony.arena(), Tuning::default(), &[spiny(), Loadout::default()]);
        let mut bots = [0, 1].map(|me| Bot::new(me as u32 + 1, world.mechs[me].aim_yaw));
        for _ in 0..1_200 {
            let inputs = [0, 1].map(|me| bots[me].think(&world, me));
            world.step(&inputs);
        }
        world.checksum()
    };
    assert_eq!(run(), run());
}
