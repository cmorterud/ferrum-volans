//! A duel seen from the other side is the same duel.

#[allow(dead_code)]
mod common;

use mech_sim::{Bot, Place, Strikes, Tuning, World, fp_int};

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
        ("falconer", "carapace", Place::Drum, Strikes::Heavy),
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
                let mechs = [one, other].map(|name| common::design(name).expect("a design"));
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
