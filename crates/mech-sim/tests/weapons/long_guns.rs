//! The two ready-made mechs with a gun in both hands: Marlin's rifle, Groundswell's cannon, and what bracing does for each.
#![allow(clippy::float_arithmetic)]

use mech_sim::parts::BARE;
use mech_sim::{
    Arena, Bot, Buttons, EventKind, Fp, Input, Level, Loadout, Mech, MissionKind, Outcome, Pilot, Slot, Tuning, Vec3Fp, World,
};

const FIRE: Buttons = Buttons::RIGHT_HAND;
const BRACE: Buttons = Buttons::LEFT_HAND;
const NONE: Buttons = Buttons(0);

fn ready_made(name: &str) -> Loadout {
    let mut made = Loadout::default();
    let slots = [
        (Slot::Head, "head"),
        (Slot::Torso, "torso"),
        (Slot::Arms, "arms"),
        (Slot::Legs, "legs"),
        (Slot::Engines, "engines"),
        (Slot::RightHand, "gun"),
    ];
    for (slot, part) in slots {
        made.set(slot, &format!("{name}_{part}")).unwrap();
    }
    made.set(Slot::Shoulders, BARE).unwrap();
    made
}

/// This mech, and a plain one so many metres in front of it.
fn range(name: &str, far: i32) -> World {
    let mut world = World::with_loadouts(Arena::flat(4_000), Tuning::default(), &[ready_made(name), Loadout::default()]);
    world.mechs[0] = Mech::with_loadout(Vec3Fp::ZERO, 0, &world.tuning, ready_made(name));
    world.mechs[1] = Mech::new(Vec3Fp::ints(0, 0, -far), 0x8000, &world.tuning);
    world
}

fn press(buttons: Buttons) -> Input {
    Input { buttons, ..Input::default() }
}

/// Steps on. The other mech does what `foe` says. Tells what happened, and when.
fn play(world: &mut World, ticks: u32, own: impl Fn(u32) -> Input, foe: impl Fn(u32) -> Input) -> Vec<(u32, usize, EventKind)> {
    let mut seen = Vec::new();
    for tick in 0..ticks {
        world.step(&[own(tick), Input { yaw: 0x8000, ..foe(tick) }]);
        seen.extend(world.events.iter().map(|event| (tick, event.mech, event.kind)));
    }
    seen
}

fn hurt(world: &World) -> f64 {
    (world.tuning_of(1).armor_max - world.mechs[1].armor).to_num()
}

fn still(_: u32) -> Input {
    press(NONE)
}

fn when(seen: &[(u32, usize, EventKind)], what: impl Fn(&EventKind) -> bool) -> Option<u32> {
    seen.iter().find(|(_, mech, kind)| *mech == 0 && what(kind)).map(|(tick, ..)| *tick)
}

/// Locks for a second first. The rifle's trigger is pulled at 60, when it has been steady for a while if it is to be.
fn one_shot(far: i32, steady: bool, foe: impl Fn(u32) -> Input) -> (World, Vec<(u32, usize, EventKind)>) {
    let mut world = range("marlin", far);
    let stance = if steady { BRACE } else { NONE };
    let own = |tick| press(if (60..64).contains(&tick) { stance.with(FIRE) } else { stance });
    let seen = play(&mut world, 120, own, foe);
    (world, seen)
}

#[test]
fn a_rifle_that_is_held_steady_shoots_further_and_harder() {
    let (loose, _) = one_shot(400, false, still);
    let (steady, seen) = one_shot(400, true, still);
    assert!(hurt(&loose) > 0.0);
    assert!((hurt(&steady) / hurt(&loose) - 1.75).abs() < 0.05, "{} and {}", hurt(&steady), hurt(&loose));
    assert!(when(&seen, |kind| matches!(kind, EventKind::Braced)).unwrap() < 60);
    assert!(seen.iter().any(|(.., kind)| matches!(kind, EventKind::Needled { sharp: true, .. })));

    let long = |steady| match one_shot(400, steady, still).1.iter().find(|(.., kind)| matches!(kind, EventKind::Needled { .. })) {
        Some((.., EventKind::Needled { from, to, .. })) => (*to - *from).length().to_num::<f64>(),
        _ => panic!("no shot"),
    };
    // It goes on through whoever it strikes.
    assert!(long(false) > 800.0 && long(true) > 2.0 * long(false), "{} and {}", long(false), long(true));
}

#[test]
fn a_dash_a_quarter_of_a_second_into_the_flash_gets_out_of_its_line() {
    let flash = {
        let mut world = range("marlin", 400);
        (0..120).find(|tick| {
            world.step(&[press(if (60..64).contains(tick) { FIRE } else { NONE }), Input { yaw: 0x8000, ..Input::default() }]);
            world.flashes(0, Slot::RightHand)
        })
    };
    let flash = flash.unwrap();
    // About as long as people take to answer something they see.
    let late = 15;
    for steady in [false, true] {
        let dash = move |tick: u32| {
            let on = (flash + late..flash + late + 20).contains(&tick);
            Input {
                move_right: if on { 127 } else { 0 },
                buttons: if on { Buttons::QUICK_BOOST } else { NONE },
                ..Input::default()
            }
        };
        let (world, seen) = one_shot(400, steady, dash);
        assert!(when(&seen, |kind| matches!(kind, EventKind::Needled { .. })).is_some());
        assert_eq!(hurt(&world), 0.0, "steady: {steady}");
    }
}

#[test]
fn every_shot_shows_its_line_first_and_goes_along_it() {
    for steady in [false, true] {
        let stance = if steady { BRACE } else { NONE };
        let mut world = range("marlin", 400);
        // Each line that was shown, and whether it had flashed. The other one runs, so that it has something to follow.
        let (mut lines, mut shot) = (Vec::new(), None);
        for tick in 0..120 {
            let fire = if (60..64).contains(&tick) { stance.with(FIRE) } else { stance };
            world.step(&[press(fire), Input { yaw: 0x8000, move_right: 127, ..Input::default() }]);
            lines.extend(world.rifle_line(0).map(|(from, to)| (world.flashes(0, Slot::RightHand), from, to)));
            shot = shot.or(world.events.iter().find_map(|event| match event.kind {
                EventKind::Needled { from, to, .. } => Some((from, to)),
                _ => None,
            }));
        }
        let (follows, stands): (Vec<_>, Vec<_>) = lines.iter().partition(|(flashed, ..)| !flashed);
        let way = |(_, from, to): &(bool, Vec3Fp, Vec3Fp)| (*to - *from).normalized();
        let off = |one: Vec3Fp, other: Vec3Fp| (one - other).length().to_num::<f64>();
        assert!(follows.len() >= 5 && off(way(&follows[0]), way(follows.last().unwrap())) > 0.001, "steady: {steady}");
        // 0.4 s, and one tick less, as the last of them is that of the shot.
        assert!(stands.len() >= 23, "steady: {steady}, {} ticks", stands.len());
        let (from, to) = shot.unwrap();
        let shot = (to - from).normalized();
        assert!(stands.iter().all(|line| off(way(line), shot) < 0.001), "steady: {steady}");
        assert!(off(stands[0].2, to) < 5.0, "steady: {steady}, it ends elsewhere");
    }
}

#[test]
fn a_dash_throws_it_off() {
    let mut world = range("marlin", 400);
    let own = |tick: u32| {
        let dash = (60..70).contains(&tick);
        Input {
            move_right: if dash { 127 } else { 0 },
            buttons: if dash { BRACE.with(Buttons::QUICK_BOOST) } else { BRACE },
            ..Input::default()
        }
    };
    let mut firm = Vec::new();
    for tick in 0..75 {
        world.step(&[own(tick), Input::default()]);
        firm.push(world.mechs[0].steadied(&world.rig(0)));
    }
    assert_eq!((firm[59], firm[66]), (Fp::ONE, Fp::ZERO));
}

/// Braced or not, holds the trigger from tick 60 for so many ticks, and waits until the beam is over.
fn one_blast(far: i32, braced: bool, held: u32, foe: impl Fn(u32) -> Input) -> (World, Vec<(u32, usize, EventKind)>) {
    let mut world = range("groundswell", far);
    let stance = if braced { BRACE } else { NONE };
    let own = |tick| press(if (60..60 + held).contains(&tick) { stance.with(FIRE) } else { stance });
    let seen = play(&mut world, 60 + held + 130, own, foe);
    (world, seen)
}

#[test]
fn a_braced_cannon_charges_in_half_the_time_and_stands_still() {
    let full = |braced| {
        let (_, seen) = one_blast(300, braced, 200, still);
        when(&seen, |kind| matches!(kind, EventKind::Brimming)).unwrap() - 60
    };
    let (usual, soon) = (full(false), full(true));
    assert!((125..140).contains(&usual) && soon * 9 < usual * 5, "{usual} and {soon} ticks");

    let mut world = range("groundswell", 300);
    play(&mut world, 120, |_| Input { move_right: 127, ..press(BRACE) }, still);
    let way = world.mechs[0].position.x.to_num::<f64>().abs();
    assert!(way < 4.0, "went {way} m");
}

/// The beams of a cannon that was held for so long: how many ticks they burnt, and half as wide as what.
fn burns(held: u32) -> (usize, f64) {
    let mut world = range("groundswell", 900);
    let (mut ticks, mut half) = (0, 0.0);
    for tick in 0..60 + held + 180 {
        let fire = if (60..60 + held).contains(&tick) { FIRE } else { NONE };
        world.step(&[press(fire), Input { yaw: 0x8000, ..Input::default() }]);
        if !world.beams.is_empty() {
            ticks += 1;
            half = world.swath_of(0, 0).map_or(half, |half| half.to_num());
        }
    }
    (ticks, half)
}

#[test]
fn its_beam_is_wider_than_a_mech_is_tall_and_a_short_charge_is_worth_less() {
    let (whole, half) = (burns(150), burns(66));
    // A mech is 17 m tall.
    assert!(2.0 * whole.1 > 1.5 * 17.0 && half.1 < 0.75 * whole.1, "{whole:?} and {half:?}");
    assert!((100..=110).contains(&whole.0) && half.0 < whole.0 * 3 / 4, "{whole:?} and {half:?}");
    // Hardly anything in it, and nothing comes.
    assert_eq!(burns(15).0, 0);

    // Whoever stands there and takes all of it is gone.
    let falls = |held| {
        let seen = one_blast(300, false, held, still).1;
        let hits = seen.iter().filter(|(.., kind)| matches!(kind, EventKind::Hit { by: 0, .. })).count();
        (seen.iter().any(|(.., kind)| matches!(kind, EventKind::Destroyed { .. })), hits)
    };
    let (all, some) = (falls(150), falls(66));
    assert!(all.0 && !some.0 && some.1 > 5, "{all:?} and {some:?}");
}

#[test]
fn a_dash_in_the_flash_gets_away_from_the_beam_and_a_step_does_not() {
    let (_, seen) = one_blast(400, false, 150, still);
    let comes = when(&seen, |kind| matches!(kind, EventKind::BeamFired)).unwrap();
    // It goes on for as long as the beam burns, which swings after it.
    let after = |walks: bool| {
        move |tick: u32| {
            let on = (comes - 10..comes + 110).contains(&tick);
            let buttons = if on && !walks { Buttons::QUICK_BOOST } else { NONE };
            Input { move_right: if on { 127 } else { 0 }, buttons, ..Input::default() }
        }
    };
    let (away, walked) = (hurt(&one_blast(400, false, 150, after(false)).0), hurt(&one_blast(400, false, 150, after(true)).0));
    assert!(away < 250.0 && walked > 2.0 * away.max(200.0), "{away} and {walked}");
}

#[test]
fn nothing_calls_it_back_but_the_afterburner_and_a_stagger() {
    let burnt = |own: fn(u32) -> Input| {
        let mut world = range("groundswell", 400);
        let mut ticks = 0;
        for tick in 0..400 {
            world.step(&[own(tick), Input { yaw: 0x8000, ..Input::default() }]);
            ticks += usize::from(!world.beams.is_empty());
        }
        (ticks, world.mechs[0].beam)
    };
    let (whole, _) = burnt(|tick| press(if tick < 200 { FIRE } else { NONE }));
    // Pulling again does nothing.
    let (again, _) = burnt(|tick| press(if tick < 200 || (230..240).contains(&tick) { FIRE } else { NONE }));
    assert_eq!(whole, again);
    let (short, left) = burnt(|tick| {
        press(if tick < 200 {
            FIRE
        } else if tick > 240 {
            Buttons::AFTERBURNER
        } else {
            NONE
        })
    });
    assert!(short < whole / 2 && short > 0 && left.is_none(), "{short} of {whole}");
}

#[test]
fn the_slow_one_gets_up_a_cliff_and_after_a_rocket() {
    for kind in [MissionKind::Landfall, MissionKind::Liftoff] {
        let mut world = World::for_mission(kind, Tuning::default(), ready_made("groundswell"), Loadout::default());
        world.set_mission_level(Level::Normal);
        let (mut pilot, mut rival) = (Pilot::new(2), Bot::new(52, 0x8000));
        while world.mission.as_ref().unwrap().outcome.is_none() && world.tick < 60 * 60 * 6 {
            // Whether it wins the fights on the way is not the question here.
            world.mechs[0].armor = world.tuning_of(0).armor_max;
            let inputs = [pilot.think(&world), rival.think(&world, 1)];
            world.step(&inputs);
        }
        let mission = world.mission.as_ref().unwrap();
        assert_eq!(mission.outcome, Some(Outcome::Won), "{} at goal {}", kind.name(), mission.goal);
    }
}
