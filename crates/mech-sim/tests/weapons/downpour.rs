//! Two rotary guns on one trigger: faster the hotter they get, and still once they are too hot. And the forty-eight missiles on
//! the other one, which come in waves.
#![allow(clippy::float_arithmetic)]

use mech_sim::{Arena, Buttons, EventKind, Input, Loadout, Pouring, Slot, Tuning, Vec3Fp, Weapon, World, fp_int};

fn barrage() -> Loadout {
    let mut made = Loadout::default();
    made.set(Slot::RightHand, "cloudburst_gun").unwrap();
    made
}

/// One with such guns, and the standard mech so far in front of it, each looking at the other.
fn facing(far: i32) -> World {
    let arena = Arena::new(fp_int(3_000), fp_int(1_000), vec![], [(Vec3Fp::ZERO, 0), (Vec3Fp::ints(0, 0, -far), 0x8000)]);
    World::with_loadouts(arena, Tuning::default(), &[barrage(), Loadout::default()])
}

fn pulls(button: Buttons) -> Input {
    Input { buttons: button, ..Input::default() }
}

fn rests() -> Input {
    Input { yaw: 0x8000, ..Input::default() }
}

fn guns(world: &World) -> Pouring {
    world.mechs[0].pouring(&world.rig(0)).unwrap()
}

/// How many rounds left each gun in this tick, right and left.
fn rounds(world: &World) -> [usize; 2] {
    [Slot::RightHand, Slot::LeftHand].map(|hand| {
        let leaves = |kind: &EventKind| matches!(kind, EventKind::Launched { weapon: Weapon::Rotary, mount, .. } if usize::from(*mount) == hand.mount());
        world.events.iter().filter(|event| event.mech == 0 && leaves(&event.kind)).count()
    })
}

#[test]
fn one_trigger_fires_both_guns_faster_and_faster_until_they_are_too_hot() {
    let mut world = facing(300);
    let (mut each, mut when, mut stopped) = ([0, 0], Vec::new(), None);
    for tick in 0..900 {
        world.step(&[pulls(Buttons::RIGHT_HAND), rests()]);
        let now = rounds(&world);
        each = [each[0] + now[0], each[1] + now[1]];
        when.extend(std::iter::repeat_n(tick, now[0] + now[1]));
        if guns(&world).vents {
            stopped = Some(tick);
            break;
        }
    }
    let stopped = stopped.expect("held for ever, they run too hot");
    assert!((180..480).contains(&stopped), "after {stopped} ticks");
    assert!(each[0].abs_diff(each[1]) <= 1 && each[0] > 40, "{each:?}");
    let gap = |from: usize| when[from + 10] - when[from];
    assert!(gap(0) > 2 * gap(when.len() - 12), "{} and then {}", gap(0), gap(when.len() - 12));
    // They stand still for a while, trigger or no trigger, and then fire again.
    let mut still = 0;
    while rounds(&world) == [0, 0] || still == 0 {
        world.step(&[pulls(Buttons::RIGHT_HAND), rests()]);
        still += 1;
        assert!(still < 400);
    }
    assert!(still > 120, "{still}");
}

#[test]
fn let_go_in_time_and_they_cool() {
    let mut world = facing(300);
    (0..150).for_each(|_| world.step(&[pulls(Buttons::RIGHT_HAND), rests()]));
    let hot = guns(&world);
    assert!(hot.heat > 0 && !hot.vents && hot.spin == 1, "{hot:?}");
    let mut ticks = 0;
    while guns(&world).heat > 0 {
        world.step(&[Input::default(), rests()]);
        assert_eq!(rounds(&world), [0, 0]);
        ticks += 1;
        assert!(ticks < 180, "{:?}", guns(&world));
    }
    assert_eq!(guns(&world).spin, 0);
    // With the blade out they cool as well.
    (0..150).for_each(|_| world.step(&[pulls(Buttons::RIGHT_HAND), rests()]));
    let hot = guns(&world).heat;
    (0..60).for_each(|_| world.step(&[pulls(Buttons::BLADE), rests()]));
    assert!(world.mechs[0].blade.open() && guns(&world).heat < hot);
}

#[test]
fn both_streams_meet_at_whoever_is_locked() {
    for far in [60, 200, 450] {
        let mut world = facing(far);
        (0..60).for_each(|_| world.step(&[Input::default(), rests()]));
        let mut from = [0, 0];
        for _ in 0..200 {
            world.step(&[pulls(Buttons::RIGHT_HAND), rests()]);
            for event in world.events.iter().filter(|event| event.mech == 1) {
                if let EventKind::Hit { weapon: Weapon::Rotary, id, .. } = event.kind {
                    from[(id % 2) as usize] += 1;
                }
            }
        }
        // They fire in turn, so every other round is the left one's.
        assert!(from[0] > 8 && from[1] > 8, "{far} m away: {from:?}");
    }
}

/// Ticks at which missiles leave, and at which they hit somebody who does this.
fn barrage_at(far: i32, does: impl Fn(u32) -> Input) -> (Vec<u32>, Vec<u32>) {
    let mut world = facing(far);
    (0..90).for_each(|_| world.step(&[Input::default(), rests()]));
    assert!(world.mechs[0].locked);
    let (mut left, mut hit) = (Vec::new(), Vec::new());
    for tick in 0..420 {
        let mine = if tick == 0 { pulls(Buttons::LEFT_HAND) } else { Input::default() };
        world.step(&[mine, Input { yaw: 0x8000, ..does(tick) }]);
        for event in &world.events {
            match event.kind {
                EventKind::Launched { weapon: Weapon::Missile, .. } if event.mech == 0 => left.push(tick),
                EventKind::Hit { weapon: Weapon::Missile, .. } if event.mech == 1 => hit.push(tick),
                _ => {}
            }
        }
    }
    (left, hit)
}

#[test]
fn the_other_trigger_empties_both_racks_in_three_waves() {
    let (left, hit) = barrage_at(260, |_| Input::default());
    assert_eq!(left.len(), 48);
    let pauses = left.windows(2).filter(|two| two[1] - two[0] > 10).count();
    assert_eq!(pauses, 2, "{left:?}");
    assert!(hit.len() > 40, "{} of them hit somebody who stands there", hit.len());
}

/// It is a lot, but no more than a pilot can get away from.
#[test]
fn whoever_keeps_dashing_gets_away_from_most_of_them() {
    let (_, stands) = barrage_at(260, |_| Input::default());
    let first = stands[0];
    let side = |tick: u32| if (tick / 40).is_multiple_of(2) { 127 } else { -127 };
    let mut fewest = usize::MAX;
    for late in 0..6 {
        let from = first.saturating_sub(24) + late * 4;
        let dashes = |tick: u32| {
            let buttons = if tick >= from && (tick - from) % 40 < 3 { Buttons::QUICK_BOOST } else { Buttons::default() };
            Input { buttons, move_right: side(tick - tick.min(from)), ..Input::default() }
        };
        fewest = fewest.min(barrage_at(260, dashes).1.len());
    }
    assert!(fewest * 3 < stands.len(), "{fewest} of {}", stands.len());
}
