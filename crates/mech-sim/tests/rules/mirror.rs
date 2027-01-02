//! A duel seen from the other side is the same duel, and a battle seen by the other one of two friends the same battle.

#[allow(dead_code)]
use mech_sim::{Army, Bot, Input, Level, Place, Strikes, Tuning, World, fp_int};

/// Everything that whoever plays has on.
fn tuning(strikes: Strikes) -> Tuning {
    let on = fp_int(1);
    let all = Tuning { nerve_on: on, commit_on: on, grab_on: on, joust_on: on, topple_on: on, limb_on: on, ..Tuning::default() };
    all.with_strikes(strikes)
}

/// The first mech acts first, so now and then the other way round comes out a little different. But if somebody were forgotten
/// who a missile is after, or whose it is, it would be different all the time.
#[test]
fn a_tick_comes_out_the_same_with_the_mechs_in_each_others_place() {
    let pairs = [
        ("seawall", "cloudburst", Place::Colony, Strikes::Quick),
        ("falconer", "carapace", Place::Drum, Strikes::Parry),
        ("groundswell", "marlin", Place::Glacier, Strikes::Parry),
        ("crosscurrent", "skipjack", Place::Shipfall, Strikes::Parry),
        ("man_o_war", "highwayman", Place::Drift, Strikes::Quick),
        ("lamplighter", "thumbsplitter", Place::Headlong, Strikes::Quick),
        ("wrecklight", "avalanche", Place::Tether, Strikes::Quick),
        ("penitent", "volans", Place::Colony, Strikes::Quick),
    ];
    std::thread::scope(|scope| {
        for (one, other, place, strikes) in pairs {
            scope.spawn(move || {
                let mechs = [one, other].map(|name| crate::common::design(name).expect("a design"));
                let mut world = World::with_loadouts(place.arena(), tuning(strikes), &mechs);
                let mut bots = [Bot::new(1, 0).with_blade(40), Bot::new(2, 0x8000).with_blade(40)];
                let (mut same, mut alike, mut told) = (0, 0, 0);
                const TICKS: u32 = 7_200;
                for _ in 0..TICKS {
                    let inputs = [0, 1].map(|index| bots[index].think(&world, index));
                    let mut seen = world.mirrored();
                    assert_eq!(format!("{:?}", seen.mirrored().events), format!("{:?}", world.events));
                    assert_eq!(seen.mirrored().checksum(), world.checksum());
                    seen.step(&[inputs[1], inputs[0]]);
                    world.step(&inputs);
                    if seen.checksum() == world.mirrored().checksum() {
                        same += 1;
                        let sorted = |world: &World| {
                            let mut events: Vec<_> = world.events.iter().map(|event| format!("{event:?}")).collect();
                            events.sort();
                            events
                        };
                        told += u32::from(sorted(&seen) == sorted(&world.mirrored()));
                    }
                    let places = |world: &World| world.mechs.iter().map(|mech| (mech.position, mech.armor)).collect::<Vec<_>>();
                    alike += u32::from(places(&seen) == places(&world.mirrored()));
                }
                let kills: u16 = world.mechs.iter().map(|mech| mech.kills).sum();
                println!("{one} {other}: {same} the same and {alike} alike of {TICKS}, {told} told alike, {kills} destroyed");
                assert!(told > same * 99 / 100, "{one} {other}: only {told} of {same} were told of alike");
                assert!(alike > TICKS * 95 / 100 && same > TICKS * 80 / 100, "{one} {other}: {same}, {alike}");
            });
        }
    });
}

/// The same for two friends with a third one and light mechs on each side. Whoever of the two fires first in a tick changes which
/// way the next shots of everybody go, so fewer ticks come out the same. What it must not be is different all the time.
#[test]
fn a_battle_comes_out_the_same_for_either_of_two_friends() {
    let all = [
        ("falconer", "groundswell", Place::Colony, false),
        ("lamplighter", "skipjack", Place::Glacier, false),
        ("wrecklight", "seawall", Place::Drift, false),
        ("cloudburst", "falconer", Place::Forge, true),
    ];
    std::thread::scope(|scope| {
        for (one, other, place, goals) in all {
            scope.spawn(move || {
                let side = [one, other, "standard"].map(|name| crate::common::design(name).expect("a design"));
                let mut world = World::for_battle(place.arena(), tuning(Strikes::Parry), [&side, &side], 15);
                world.field(Army::Mixed);
                if goals {
                    world.stake_out();
                }
                world.steady_ids();
                [0, 1].into_iter().for_each(|mech| world.cover(mech, Level::Normal));
                (2..6).for_each(|mech| world.set_level(mech, Level::Normal));
                let mut bots: Vec<_> =
                    (0..6).map(|mech| Bot::new(mech, world.mechs[mech as usize].aim_yaw).with_blade(40)).collect();
                let (mut same, mut alike) = (0, 0);
                const TICKS: u32 = 5_400;
                for _ in 0..TICKS {
                    let inputs: Vec<Input> = bots.iter_mut().enumerate().map(|(mech, bot)| bot.think(&world, mech)).collect();
                    let mut seen = world.mirrored();
                    assert_eq!(seen.mirrored().checksum(), world.checksum());
                    let mut turned = inputs.clone();
                    turned.swap(0, 1);
                    seen.step(&turned);
                    world.step(&inputs);
                    let (now, other) = (world.mirrored(), seen);
                    same += u32::from(other.checksum() == now.checksum());
                    let places = |world: &World| world.units().map(|(_, unit)| (unit.position, unit.alive)).collect::<Vec<_>>();
                    alike += u32::from(places(&other) == places(&now));
                }
                println!("{one} {other}: {same} the same and {alike} alike of {TICKS}");
                assert!(alike > TICKS * 95 / 100 && same > TICKS * 80 / 100, "{one} {other}: {same}, {alike}");
            });
        }
    });
}
