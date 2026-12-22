//! The same inputs must give the same bits: on a second run, from a copy, and on every machine.

use mech_sim::{Arena, Buttons, Input, Mech, Tuning, World, fp_int};

/// A minute of two mechs doing everything there is to do.
fn input(tick: u32, mech: u32) -> Input {
    let beat = tick / 23 + mech * 5;
    let mut buttons = Buttons::default();
    if beat % 4 == 1 {
        buttons = buttons.with(Buttons::JUMP);
    }
    if beat.is_multiple_of(3) && tick % 23 < 4 {
        buttons = buttons.with(Buttons::QUICK_BOOST);
    }
    if beat % 7 == 5 {
        buttons = buttons.with(Buttons::HOVER);
    }
    if beat % 11 == 2 {
        buttons = buttons.with(Buttons::AFTERBURNER);
    }
    if beat % 17 == 9 {
        buttons = buttons.with(Buttons::BOOST);
    }
    Input {
        move_right: ((beat * 53) % 255) as u8 as i8,
        move_forward: ((beat * 97 + 40) % 255) as u8 as i8,
        yaw: (tick * 131 + mech * 9_000) as u16,
        pitch: (tick * 17) as i16,
        buttons,
    }
}

fn play(world: &mut World, ticks: u32) {
    for _ in 0..ticks {
        let tick = world.tick;
        world.step(&[input(tick, 0), input(tick, 1)]);
    }
}

fn colony() -> World {
    World::new(Arena::colony(), Tuning::default(), 2)
}

/// Pins the result, so that CI on Linux, macOS and Windows proves they all agree. A change to
/// how mechs move changes it: put the new number in, once you know why it moved.
#[test]
fn a_minute_of_play_reaches_the_known_checksum() {
    let mut world = colony();
    play(&mut world, 3_600);
    assert_eq!(format!("{:016x}", world.checksum()), "33cb02c405302ef2");
}

#[test]
fn a_copy_stepped_again_matches() {
    let mut world = colony();
    play(&mut world, 600);
    let mut copy = world.clone();
    play(&mut world, 600);
    // The copy goes its own way first, then is rolled back.
    let saved = copy.clone();
    copy.step(&[Input::default(); 2]);
    copy = saved;
    play(&mut copy, 600);
    assert_eq!(world.checksum(), copy.checksum());
}

#[test]
fn a_different_input_gives_a_different_checksum() {
    let mut world = colony();
    play(&mut world, 60);
    let mut other = world.clone();
    world.step(&[Input::default(), Input::default()]);
    other.step(&[Input { move_right: 1, ..Input::default() }, Input::default()]);
    assert_ne!(world.checksum(), other.checksum());
}

#[test]
fn the_checksum_sees_every_mechs_state_and_the_tuning() {
    let world = colony();
    let changes: [fn(&mut Mech); 14] = [
        |mech| mech.position.y += mech_sim::Fp::DELTA,
        |mech| mech.velocity.x += mech_sim::Fp::DELTA,
        |mech| mech.energy -= mech_sim::Fp::DELTA,
        |mech| mech.thrust += mech_sim::Fp::DELTA,
        |mech| mech.quick_direction.z += mech_sim::Fp::DELTA,
        |mech| mech.body_yaw ^= 1,
        |mech| mech.hovering = true,
        |mech| mech.quick_windup = 1,
        |mech| mech.landing_ticks = 1,
        |mech| mech.quick_cooldown = 1,
        |mech| mech.charge += mech_sim::Fp::DELTA,
        |mech| mech.burn_ticks = 1,
        |mech| mech.burn_pitch = 1,
        |mech| mech.coasting = true,
    ];
    let mut seen = vec![world.checksum()];
    for change in changes {
        for index in 0..2 {
            let mut changed = world.clone();
            change(&mut changed.mechs[index]);
            seen.push(changed.checksum());
        }
    }
    let mut tuned = world.clone();
    tuned.tuning.gravity = fp_int(1);
    seen.push(tuned.checksum());
    let count = seen.len();
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(seen.len(), count, "two different states share a checksum");
}

/// Two mechs starting half a turn apart and doing the same thing stay half a turn apart.
#[test]
fn neither_side_moves_better_than_the_other() {
    let mut world = World::new(Arena::flat(2_000), Tuning::default(), 2);
    world.mechs[0] = Mech::new(mech_sim::Vec3Fp::ints(0, 0, 440), 0, &world.tuning);
    world.mechs[1] = Mech::new(mech_sim::Vec3Fp::ints(0, 0, -440), 0x8000, &world.tuning);
    for tick in 0..1_800 {
        let near = input(tick, 0);
        world.step(&[near, Input { yaw: near.yaw.wrapping_add(0x8000), ..near }]);
        let (near, far) = (&world.mechs[0], &world.mechs[1]);
        assert_eq!(near.position.flat(), -far.position.flat(), "tick {tick}");
        assert_eq!((near.position.y, near.energy), (far.position.y, far.energy), "tick {tick}");
    }
}
