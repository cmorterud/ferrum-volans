//! The same inputs must give the same bits: on a second run, from a copy, and on every machine.

use mech_sim::{Arena, Bot, Buttons, Fp, Input, Mech, PropState, Slot, Tuning, World, fp_int};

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

/// The arena with nothing in it that breaks, and the dash that was a burst for each press, as it was when moving
/// and fighting were approved.
fn bare_colony() -> World {
    let Arena { half, ceiling, solids, spawns, .. } = Arena::colony();
    World::new(Arena::new(half, ceiling, solids, spawns), the_old_dash(), 2)
}

/// With the weaker afterburner of that time, and a tank that hardly filled in the air.
fn the_old_dash() -> Tuning {
    Tuning {
        dash_holds: fp_int(0),
        aim_limits: fp_int(0),
        burn_speed: fp_int(340),
        burn_accel: fp_int(1_500),
        burn_time: Fp::lit("1.3"),
        burn_weakest: fp_int(55),
        regen_air: fp_int(20),
        ..Tuning::default()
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

/// The game as it was before a dash could be held. With that switched off it still has to play exactly the same.
fn colony_with_the_old_dash() -> World {
    World::new(Arena::colony(), the_old_dash(), 2)
}

fn fight(mut world: World) -> String {
    let mut bots = [Bot::new(1, 0), Bot::new(2, 0x8000)];
    for _ in 0..7_200 {
        let inputs = [0, 1].map(|index| bots[index].think(&world, index));
        world.step(&inputs);
    }
    assert!(world.mechs.iter().map(|mech| mech.kills).sum::<u16>() > 0);
    format!("{:016x}", world.checksum())
}

#[test]
fn the_old_dash_is_still_there_to_the_last_bit() {
    let mut world = colony_with_the_old_dash();
    play(&mut world, 3_600);
    assert_eq!(format!("{:016x}", world.checksum()), "39709a2d0b1970e2");
    assert_eq!(fight(colony_with_the_old_dash()), "1da11611b22ffff6");
}

/// Pins the result, so that CI on Linux, macOS and Windows proves they all agree. A change to
/// how mechs move changes it: put the new number in, once you know why it moved. Last time it was the tank, which
/// fills in the air since 2026-12-28.
#[test]
fn a_minute_of_play_reaches_the_known_checksum() {
    let mut world = colony();
    play(&mut world, 3_600);
    assert_eq!(format!("{:016x}", world.checksum()), "6ba50b430ea53f13");
}

/// The same for everything else: two bots locking on, shooting, dodging and being destroyed.
#[test]
fn two_minutes_of_fighting_reach_the_known_checksum() {
    assert_eq!(fight(colony()), "3b048786674b44ef");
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
    let changes: [fn(&mut Mech); 33] = [
        |mech| mech.gliding = true,
        |mech| mech.heat += mech_sim::Fp::DELTA,
        |mech| mech.flung = true,
        |mech| mech.carried += mech_sim::Fp::DELTA,
        |mech| mech.dash_ticks = 1,
        |mech| mech.vault_ticks = 1,
        |mech| mech.quick_rise += mech_sim::Fp::DELTA,
        |mech| mech.full_ticks = 1,
        |mech| mech.burst_ticks = 1,
        |mech| mech.sway += mech_sim::Fp::DELTA,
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
        |mech| mech.armor -= mech_sim::Fp::DELTA,
        |mech| mech.part_damage[3] += mech_sim::Fp::DELTA,
        |mech| mech.impact += mech_sim::Fp::DELTA,
        |mech| mech.stagger_ticks = 1,
        |mech| mech.down_ticks = 1,
        |mech| mech.lock_target = Some(0),
        |mech| mech.weapons[1].left = 1,
        |mech| mech.weapons[2].left = 1,
        |mech| mech.loadout.set(Slot::Head, "lookout").unwrap(),
    ];
    let mut seen = vec![world.checksum()];
    for change in changes {
        for index in 0..2 {
            let mut changed = world.clone();
            change(&mut changed.mechs[index]);
            seen.push(changed.checksum());
        }
    }
    let props: [fn(&mut PropState); 3] =
        [|prop| prop.damage += mech_sim::Fp::DELTA, |prop| prop.broken = true, |prop| prop.fuse = 1];
    for change in props {
        for index in 0..2 {
            let mut changed = world.clone();
            change(&mut changed.props[index]);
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

/// Where a minute of play takes both mechs, and nothing else about them. Weapons, damage and bots
/// must leave this alone: it is the movement that was approved by hand.
#[test]
fn moving_is_still_what_it_was_when_it_was_approved() {
    let mut world = bare_colony();
    let mut path = 0xCBF2_9CE4_8422_2325_u64;
    for tick in 0..3_600 {
        world.step(&[input(tick, 0), input(tick, 1)]);
        for mech in &world.mechs {
            let (at, going) = (mech.position, mech.velocity);
            for value in [at.x, at.y, at.z, going.x, going.y, going.z, mech.energy] {
                path = (path ^ value.to_bits() as u32 as u64).wrapping_mul(0x0100_0000_01B3);
            }
        }
    }
    assert_eq!(format!("{path:016x}"), "5f9fcd40bdaeca45");
}

/// The same for a fight between two bots: where everybody is and what armor they have left.
/// Whatever is added to the arena must leave the approved weapons and bot alone.
/// Changed twice: Cody asked for a plasma shot that charges and flies fast, in place of the slow orbs, and then for a moment to
/// dodge before every heavy shot.
#[test]
fn fighting_is_still_what_it_was_when_it_was_approved() {
    let mut world = bare_colony();
    let mut bots = [Bot::new(1, 0), Bot::new(2, 0x8000)];
    let mut fight = 0xCBF2_9CE4_8422_2325_u64;
    for _ in 0..7_200 {
        let inputs = [0, 1].map(|index| bots[index].think(&world, index));
        world.step(&inputs);
        for mech in &world.mechs {
            for value in [mech.position.x, mech.position.y, mech.position.z, mech.armor, mech.impact] {
                fight = (fight ^ value.to_bits() as u32 as u64).wrapping_mul(0x0100_0000_01B3);
            }
        }
    }
    assert_eq!(format!("{fight:016x}"), "d366f4974a3c0d7f");
}
