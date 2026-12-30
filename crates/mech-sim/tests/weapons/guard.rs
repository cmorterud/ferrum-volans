//! The shields of the ready-made mechs, how fast those are, and that nothing of them gets on any other mech.
#![allow(clippy::float_arithmetic)]

use mech_sim::parts::{BARE, ITEMS};
use mech_sim::{Arena, Bot, Buttons, EventKind, Fp, Input, Loadout, Mech, Slot, Tuning, Vec3Fp, Weapon, World, fp_int};

const NAMES: [&str; 7] = ["seawall", "groundswell", "carapace", "skipjack", "cloudburst", "crosscurrent", "marlin"];
const SHIELD: Buttons = Buttons::LEFT_HAND;
/// Its place among the weapons.
const HAND: usize = 2;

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
        made.set(slot, &format!("{name}_{part}")).unwrap_or_else(|why| panic!("{name}_{part}: {why:?}"));
    }
    made.set(Slot::Shoulders, BARE).unwrap();
    made
}

/// A default mech in front of a ready-made one, 300 m apart and face to face.
fn range(name: &str, set: impl Fn(&mut Tuning)) -> World {
    let mut tuning = Tuning::default();
    set(&mut tuning);
    let mut world = World::with_loadouts(Arena::flat(4_000), tuning, &[Loadout::default(), ready_made(name)]);
    world.mechs[0] = Mech::new(Vec3Fp::ints(0, 0, 150), 0, &world.tuning);
    world.mechs[1] = Mech::with_loadout(Vec3Fp::ints(0, 0, -150), 0x8000, &world.tuning, ready_made(name));
    world
}

fn fires(buttons: Buttons) -> Input {
    Input { buttons, ..Input::default() }
}

fn holds(buttons: Buttons) -> Input {
    Input { yaw: 0x8000, buttons, ..Input::default() }
}

/// Steps on, and tells what happened to the second mech.
fn play(world: &mut World, ticks: u32, inputs: impl Fn(u32, &World) -> [Input; 2]) -> Vec<(u32, EventKind)> {
    let mut seen = Vec::new();
    for tick in 0..ticks {
        let inputs = inputs(tick, world);
        world.step(&inputs);
        seen.extend(world.events.iter().filter(|event| event.mech == 1).map(|event| (tick, event.kind)));
    }
    seen
}

fn lost(world: &World) -> f64 {
    (world.tuning_of(1).armor_max - world.mechs[1].armor).to_num()
}

fn missing(world: &World) -> f64 {
    world.mechs[1].wards[1].to_num()
}

/// The gatling gun for this many ticks, with the shield up the whole time or never.
fn under_fire(name: &str, ticks: u32, up: bool) -> World {
    let mut world = range(name, |_| {});
    let shield = if up { SHIELD } else { Buttons(0) };
    // Up long enough before for its moment to be over.
    play(&mut world, 60, |_, _| [Input::default(), holds(shield)]);
    play(&mut world, ticks, |_, _| [fires(Buttons::RIGHT_HAND), holds(shield)]);
    world
}

#[test]
fn a_shield_takes_most_of_it_and_lets_the_rest_through() {
    let (open, behind) = (under_fire("seawall", 150, false), under_fire("seawall", 150, true));
    assert!(lost(&open) > 100.0, "{}", lost(&open));
    let share = lost(&behind) / lost(&open);
    assert!((0.2..0.4).contains(&share), "{share}");
    assert!((missing(&behind) + lost(&behind) - lost(&open)).abs() < lost(&open) * 0.1);
    assert_eq!(behind.mechs[1].impact, Fp::ZERO, "what a shield takes never throws anyone off balance");
}

#[test]
fn carapace_stops_all_of_it() {
    let world = under_fire("carapace", 150, true);
    assert_eq!(lost(&world), 0.0);
    assert!(missing(&world) > 100.0);
}

/// The numbers of the shield itself, which the mech as a whole knows nothing of.
fn own(world: &World) -> Tuning {
    world.rig(1).weapons[HAND]
}

#[test]
fn it_breaks_is_gone_for_a_while_and_comes_back_whole() {
    let mut world = range("carapace", |_| {});
    let seen = play(&mut world, 3_000, |_, world| {
        let gone = world.mechs[1].weapons[HAND].wait > 0;
        [fires(if gone { Buttons(0) } else { Buttons::RIGHT_HAND }), holds(SHIELD)]
    });
    let broke = seen.iter().find(|(_, kind)| matches!(kind, EventKind::ShieldBroken { .. })).expect("it breaks").0;
    let gone = (own(&world).guard_gone * 60).to_num::<u32>();
    let back =
        seen.iter().find(|(tick, kind)| *tick > broke && matches!(kind, EventKind::Primed { mount } if *mount == HAND as u8));
    let back = back.expect("it comes back").0;
    assert!((gone..gone + 5).contains(&(back - broke)), "{broke} {back}");
}

#[test]
fn it_mends_while_it_is_down() {
    let mut world = under_fire("carapace", 150, true);
    let had = missing(&world);
    // The last shots in the air run into it first.
    play(&mut world, 60, |_, _| [Input::default(), holds(SHIELD)]);
    assert!(missing(&world) >= had, "not while it is up");
    let mends = (own(&world).guard_mends * 60).to_num::<u32>();
    // It is let go in the first tick, and mends from the next one on.
    play(&mut world, mends + 1, |_, _| [Input::default(), holds(Buttons(0))]);
    assert_eq!(missing(&world), 0.0);
}

/// The cannon once, and the shield up from when the shot is this many ticks away.
fn raised(name: &str, before: i32) -> (World, bool) {
    let mut world = range(name, |_| {});
    let seen = play(&mut world, 240, |tick, world| {
        let near = world.projectiles.iter().any(|shot| {
            shot.owner == 0
                && (shot.position.z - world.mechs[1].position.z).abs() < shot.velocity.length() * before / 60 + fp_int(8)
        });
        [fires(if tick < 90 { Buttons::LEFT_HAND } else { Buttons(0) }), holds(if near { SHIELD } else { Buttons(0) })]
    });
    let stopped = seen.iter().any(|(_, kind)| matches!(kind, EventKind::Stopped { .. }));
    (world, stopped)
}

#[test]
fn raised_at_the_last_moment_it_takes_everything_for_nothing() {
    let (world, stopped) = raised("seawall", 6);
    assert!(stopped && lost(&world) == 0.0 && missing(&world) == 0.0, "{} {}", lost(&world), missing(&world));
    let (world, stopped) = raised("seawall", 22);
    assert!(!stopped && lost(&world) > 0.0, "too early for that");
}

#[test]
fn tapping_it_all_the_time_makes_no_wall() {
    let mut world = range("seawall", |_| {});
    let taps = |tick: u32| holds(if tick % 8 < 4 { SHIELD } else { Buttons(0) });
    let seen = play(&mut world, 240, |tick, _| [fires(Buttons::RIGHT_HAND), taps(tick)]);
    let stopped = seen.iter().filter(|(_, kind)| matches!(kind, EventKind::Stopped { .. })).count();
    let took = seen.iter().filter(|(_, kind)| matches!(kind, EventKind::Hit { by: 0, .. })).count();
    assert!(took > stopped * 3 && lost(&world) > 100.0, "{stopped} {took} {}", lost(&world));
}

#[test]
fn it_goes_with_the_arm_that_raises_it() {
    for name in ["seawall", "carapace"] {
        let mut world = range(name, |_| {});
        world.take_arm(1, Slot::LeftHand, mech_sim::Vec3Fp::ZERO);
        play(&mut world, 90, |_, _| [Input::default(), holds(Buttons::LEFT_HAND)]);
        let mech = &world.mechs[1];
        assert!(mech.guarding().is_none() && mech.guard_left(&own(&world)) == 0, "{name}");
        assert!(!mech.has_lost(Slot::RightHand), "{name} keeps its gun");
    }
}

#[test]
fn it_only_covers_the_front() {
    let mut world = range("carapace", |_| {});
    let away = Input { buttons: SHIELD, ..Input::default() };
    play(&mut world, 60, |_, _| [Input::default(), away]);
    play(&mut world, 150, |_, _| [fires(Buttons::RIGHT_HAND), away]);
    assert!(lost(&world) > 100.0 && missing(&world) == 0.0);
}

#[test]
fn nobody_shoots_from_behind_it_but_carapace() {
    let shot = |name: &str, buttons: Buttons| {
        let mut world = range(name, |_| {});
        // What was pulled before the shield went up still goes off.
        play(&mut world, 10, |_, _| [Input::default(), holds(Buttons(buttons.0 & SHIELD.0))]);
        let seen = play(&mut world, 200, |_, _| [Input::default(), holds(buttons)]);
        seen.iter().any(|(_, kind)| matches!(kind, EventKind::Launched { .. } | EventKind::BeamFired))
    };
    for name in ["seawall", "skipjack", "carapace"] {
        assert!(shot(name, Buttons::RIGHT_HAND), "{name}");
        assert_eq!(shot(name, Buttons(Buttons::RIGHT_HAND.0 | SHIELD.0)), name == "carapace", "{name}");
    }
}

/// With Q held, the weapons of nobody in the lineup do anything.
#[test]
fn there_is_nothing_on_the_third_trigger() {
    for name in NAMES {
        let made = ready_made(name);
        assert!(made.is_ready_made() && made.two_handed() && made.weapon(Slot::Shoulders) == Weapon::Bare, "{name}");
        let mut world = range(name, |_| {});
        let before = world.mechs[1].weapons;
        let seen = play(&mut world, 120, |_, _| [Input::default(), holds(Buttons::SHOULDERS)]);
        assert!(!seen.iter().any(|(_, kind)| matches!(kind, EventKind::Launched { .. } | EventKind::Primed { .. })), "{name}");
        assert_eq!(world.mechs[1].weapons, before, "{name}");
    }
}

#[test]
fn slow_average_and_fast_can_be_told_apart() {
    let top = |made: Loadout, button: Buttons| {
        let mut world = World::with_loadouts(Arena::flat(8_000), Tuning::default(), &[made]);
        for _ in 0..240 {
            world.step(&[Input { move_forward: 127, buttons: button, ..Input::default() }]);
        }
        world.mechs[0].velocity.flat().length().to_num::<f64>()
    };
    let usual = top(Loadout::default(), Buttons(0));
    for (name, least, most) in [
        ("seawall", 0.96, 1.04),
        ("groundswell", 0.82, 0.88),
        ("carapace", 0.82, 0.88),
        ("skipjack", 1.2, 1.3),
        ("cloudburst", 0.96, 1.04),
        ("crosscurrent", 0.96, 1.04),
        ("marlin", 0.96, 1.04),
    ] {
        let share = top(ready_made(name), Buttons(0)) / usual;
        assert!((least..most).contains(&share), "{name}: {share}");
    }
}

#[test]
fn all_of_them_have_a_bigger_tank_and_skipjack_dashes_for_less() {
    let own = |made: Loadout| World::with_loadouts(Arena::flat(900), Tuning::default(), &[made]).rig(0).body;
    let usual = own(Loadout::default());
    let dashes = |of: &Tuning| of.energy_max / of.quick_cost;
    for name in NAMES {
        let own = own(ready_made(name));
        assert!(own.energy_max * 10 >= usual.energy_max * 13, "{name}");
        assert!(name == "skipjack" || dashes(&own) < dashes(&self::range("skipjack", |_| ()).rig(1).body), "{name}");
    }
}

#[test]
fn none_of_it_goes_on_another_mech() {
    let own: Vec<_> = ITEMS.iter().filter(|item| item.ready_made).map(|item| item.id).collect();
    assert_eq!(own.len(), NAMES.len() * 6 + 1);
    for slot in Slot::ALL {
        assert!(slot.choices().all(|item| !own.contains(&item.id)), "{slot:?}");
    }
}

#[test]
fn bots_can_play_all_of_them() {
    std::thread::scope(|scope| {
        for (index, name) in NAMES.into_iter().enumerate() {
            scope.spawn(move || {
                let made = [ready_made(name), Loadout::default()];
                let mut world = World::with_loadouts(Arena::colony(), Tuning::default(), &made);
                let mut bots = [Bot::new(index as u32 * 13 + 1, 0), Bot::new(index as u32 + 90, 0x8000)];
                // Not how often it hits: one of them is slow to charge.
                let mut dealt = Fp::ZERO;
                for _ in 0..60 * 90 {
                    let inputs = [0, 1].map(|index| bots[index].think(&world, index));
                    world.step(&inputs);
                    dealt += world.events.iter().filter(|event| event.mech == 1).fold(Fp::ZERO, |all, event| match event.kind {
                        EventKind::Hit { by: 0, damage, .. } | EventKind::Blasted { by: 0, damage } => all + damage,
                        _ => all,
                    });
                }
                assert!(dealt > 900, "{name} did {dealt}");
            });
        }
    });
}

/// `cargo test --release -p mech-sim --test weapons guard::lineup_table -- --ignored --nocapture`. ONLY=seawall and
/// AGAINST=standard pick some.
#[test]
#[ignore = "prints how the ready-made mechs fare against the default one and each other, to tune by"]
fn lineup_table() {
    let only = std::env::var("ONLY").unwrap_or_default();
    let sides = NAMES.map(|name| (name, ready_made(name)));
    let versus = std::env::var("AGAINST").unwrap_or_default();
    let against = [("standard", Loadout::default())].into_iter().chain(sides);
    let against = against.filter(|(name, _)| versus.is_empty() || versus.split(',').any(|one| one == *name));
    println!("{:14}{}", "", against.clone().map(|(name, _)| format!("{name:>13}")).collect::<String>());
    for (name, made) in sides.into_iter().filter(|(name, _)| only.is_empty() || only.split(',').any(|one| one == *name)) {
        let row = std::thread::scope(|scope| {
            let running: Vec<_> = against
                .clone()
                .map(|(_, other)| {
                    scope.spawn(move || {
                        let mut score = [0, 0];
                        for seed in 0..24_u32 {
                            let turned = (seed % 2) as usize;
                            let both = if turned == 0 { [made, other] } else { [other, made] };
                            let mut world = World::with_loadouts(Arena::colony(), Tuning::default(), &both);
                            let mut bots = [Bot::new(seed * 13 + 1, 0), Bot::new(seed * 13 + 78, 0x8000)];
                            for _ in 0..180 * 60 {
                                let inputs = [0, 1].map(|index| bots[index].think(&world, index));
                                world.step(&inputs);
                            }
                            score[0] += u32::from(world.mechs[turned].kills);
                            score[1] += u32::from(world.mechs[1 - turned].kills);
                        }
                        let all = (score[0] + score[1]).max(1);
                        format!("{:>6}% {:>4.1}/m", 100 * score[0] / all, f64::from(all) / 72.0)
                    })
                })
                .collect();
            running.into_iter().map(|cell| cell.join().unwrap()).collect::<String>()
        });
        println!("{name:14}{row}");
    }
}
