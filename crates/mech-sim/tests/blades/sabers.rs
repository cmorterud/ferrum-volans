//! A duel of nothing but blades, as it is picked in the menu: in every arena, against everybody, whatever they carry.
#![allow(clippy::float_arithmetic)]

use mech_sim::{Arena, Bot, Buttons, EventKind, Fp, Level, Loadout, Place, Stance, Strikes, Tuning, Weapon, World};

/// The game's numbers as somebody plays with them.
fn game(strikes: Strikes) -> Tuning {
    let on = Fp::ONE;
    let game = Tuning {
        nerve_on: on,
        commit_on: on,
        grab_on: on,
        joust_on: on,
        topple_on: on,
        limb_on: on,
        acts_on: on,
        ..Tuning::default()
    };
    game.with_strikes(strikes)
}

fn duel(arena: Arena, strikes: Strikes, loadouts: [Loadout; 2]) -> World {
    let mut world = World::with_loadouts(arena, game(strikes), &loadouts);
    world.set_level(1, Level::Normal);
    world.only_sabers(true);
    world
}

/// Two bots at it for so long, and what the second loses on the way. Nothing but a blade may do anything.
fn fight(world: &mut World, seconds: u32, seed: u32) -> [f64; 2] {
    let mut bots = [0, 1].map(|me| Bot::new(seed + me, world.mechs[me as usize].aim_yaw).with_blade(100));
    let mut lost = [0.0; 2];
    for tick in 0..seconds * 60 {
        let mut inputs = [0, 1].map(|me| bots[me].think(world, me));
        // Somebody who tries everything that there is on their keys.
        let all = [Buttons::BLADE, Buttons::CORE, Buttons::GATES, Buttons::REPRISAL, Buttons::LEFT_HAND];
        inputs[0].buttons = inputs[0].buttons.with(all[(tick / 8) as usize % all.len()]);
        world.step(&inputs);
        assert!(world.projectiles.is_empty() && world.beams.is_empty() && world.drones.is_empty(), "at {tick}");
        for (me, mech) in world.mechs.iter().enumerate() {
            assert!(!mech.alive() || mech.grab.busy() || mech.blade.stance == Stance::Drawn, "{me} at {tick}");
            assert!(mech.guarding().is_none() && mech.lost == Default::default());
        }
        for event in &world.events {
            if let EventKind::Hit { weapon, damage, .. } = event.kind {
                assert_eq!(weapon, Weapon::Blade);
                lost[event.mech] += damage.to_num::<f64>();
            }
        }
    }
    lost
}

#[test]
fn nothing_but_blades_does_anything_in_any_arena() {
    std::thread::scope(|scope| {
        for (seed, place) in Place::ALL.into_iter().filter(|place| !Place::OF_MISSIONS.contains(place)).enumerate() {
            scope.spawn(move || {
                let mut world = duel(place.arena(), Strikes::ALL[seed % Strikes::ALL.len()], Default::default());
                let lost = fight(&mut world, 60, seed as u32 * 2 + 7);
                println!(
                    "{}: {lost:.0?} lost, {:?} kills",
                    place.name(),
                    world.mechs.iter().map(|mech| mech.kills).collect::<Vec<_>>()
                );
                assert!(lost[0] + lost[1] > 0.0, "they never get at each other in {}", place.name());
            });
        }
    });
}
