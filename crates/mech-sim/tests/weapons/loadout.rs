//! Mechs made of other parts: that they work, differ as they should, and fight each other fairly.
#![allow(clippy::float_arithmetic)]

use mech_sim::loadout::{By, Fits, Misfit};
use mech_sim::parts::{BARE, ITEMS};
use mech_sim::{
    Arena, Bot, Buttons, EventKind, Fp, Input, Item, Loadout, Mech, Slot, Solid, Tuning, Vec3Fp, Weapon, World, fp_int,
};

fn made_of(items: &[(Slot, &str)]) -> Loadout {
    let mut loadout = Loadout::default();
    for (slot, id) in items {
        loadout.set(*slot, id).unwrap_or_else(|why| panic!("{id}: {why:?}"));
    }
    loadout
}

/// One of each other item on an otherwise default mech.
fn each_change() -> impl Iterator<Item = (&'static Item, Loadout)> {
    Slot::ALL.into_iter().flat_map(|slot| {
        // What takes both hands is the same from either.
        let items = slot.choices().filter(move |item| slot != Slot::LeftHand || item.fits != Fits::BothHands);
        items.map(move |item| (item, made_of(&[(slot, item.id)]))).filter(|(_, made)| *made != Loadout::default())
    })
}

/// Fights for `seconds`, and says how often each was destroyed by the other.
fn duel(loadouts: [Loadout; 2], seed: u32, seconds: u32) -> ([u32; 2], World) {
    let mut world = World::with_loadouts(Arena::colony(), Tuning::default(), &loadouts);
    let mut bots = [Bot::new(seed, 0), Bot::new(seed + 77, 0x8000)];
    for _ in 0..seconds * 60 {
        let inputs = [0, 1].map(|index| bots[index].think(&world, index));
        world.step(&inputs);
    }
    ([0, 1].map(|index| u32::from(world.mechs[index].kills)), world)
}

/// As heavy as it gets with every weapon a different one, the lightest, and one that only shoots straight.
fn heavy() -> Loadout {
    made_of(&[
        (Slot::Torso, "rampart"),
        (Slot::Arms, "stonemason"),
        (Slot::Legs, "buttress"),
        (Slot::Engines, "thunderhead"),
        (Slot::RightHand, "daybreaker"),
        (Slot::Shoulders, "monsoon"),
        (Slot::LeftHand, "landslide"),
    ])
}

/// As in designs/ammonite.toml.
fn ammonite() -> Loadout {
    made_of(&[
        (Slot::Head, "anchorite"),
        (Slot::Torso, "whorl"),
        (Slot::Arms, "stevedore"),
        (Slot::Legs, "pedestal"),
        (Slot::Engines, "bellows"),
        (Slot::RightHand, "volute"),
        (Slot::Fitting1, "gyros"),
        (Slot::Fitting2, "flares"),
    ])
}

/// As in designs/hermit.toml.
fn hermit() -> Loadout {
    made_of(&[
        (Slot::Head, "masthead"),
        (Slot::Torso, "barbette"),
        (Slot::Arms, "bosun"),
        (Slot::Legs, "outrigger"),
        (Slot::Engines, "stokehold"),
        (Slot::RightHand, "epitaph"),
        (Slot::Shoulders, "carillon"),
        (Slot::Fitting1, "range_finder"),
        (Slot::Fitting2, "flares"),
    ])
}

/// As in designs/thumbsplitter.toml.
fn thumbsplitter() -> Loadout {
    made_of(&[
        (Slot::Head, "gimlet"),
        (Slot::Torso, "hogback"),
        (Slot::Arms, "pugilist"),
        (Slot::Legs, "hobnail"),
        (Slot::Engines, "catapult"),
        (Slot::RightHand, "haymaker"),
        (Slot::Shoulders, "stampede"),
        (Slot::Fitting1, "gyros"),
        (Slot::Fitting2, "flares"),
    ])
}

/// As in designs/man_o_war.toml.
fn man_o_war() -> Loadout {
    made_of(&[
        (Slot::Head, "ocelli"),
        (Slot::Torso, "canopy"),
        (Slot::Arms, "palps"),
        (Slot::Legs, "pendant"),
        (Slot::Engines, "siphon"),
        (Slot::RightHand, "medusa"),
        (Slot::Shoulders, "brood"),
        (Slot::Fitting1, "spare_tank"),
        (Slot::Fitting2, "flares"),
    ])
}

/// As in designs/fiddler.toml.
fn fiddler() -> Loadout {
    made_of(&[
        (Slot::Head, "lorgnette"),
        (Slot::Torso, "doublet"),
        (Slot::Arms, "braggart"),
        (Slot::Legs, "fleche"),
        (Slot::Engines, "coattails"),
        (Slot::RightHand, "estoc"),
        (Slot::Shoulders, "quiver"),
        (Slot::Fitting1, "spare_tank"),
        (Slot::Fitting2, "flares"),
    ])
}

/// As in designs/wrecklight.toml.
fn wrecklight() -> Loadout {
    made_of(&[
        (Slot::Head, "souwester"),
        (Slot::Torso, "keelson"),
        (Slot::Arms, "longshore"),
        (Slot::Legs, "wader"),
        (Slot::Engines, "snuffer"),
        (Slot::RightHand, "gaffer"),
        (Slot::Shoulders, "falselight"),
        (Slot::Fitting1, "spare_tank"),
        (Slot::Fitting2, "gyros"),
    ])
}

/// As in designs/volans.toml.
fn volans() -> Loadout {
    made_of(&[
        (Slot::Head, "diadem"),
        (Slot::Torso, "corselet"),
        (Slot::Arms, "openhand"),
        (Slot::Legs, "procession"),
        (Slot::Engines, "regalia"),
        (Slot::RightHand, "entourage"),
        (Slot::Shoulders, "vestment"),
        (Slot::Fitting1, "spare_tank"),
        (Slot::Fitting2, "flares"),
    ])
}

/// As in designs/penitent.toml.
fn penitent() -> Loadout {
    made_of(&[
        (Slot::Head, "cowl"),
        (Slot::Torso, "sackcloth"),
        (Slot::Arms, "penance"),
        (Slot::Legs, "pilgrim"),
        (Slot::Engines, "censer"),
        (Slot::RightHand, "vow"),
        (Slot::Shoulders, "litany"),
        (Slot::Fitting1, "spare_tank"),
        (Slot::Fitting2, "gyros"),
    ])
}

/// Every part of it is its own, and nothing is on its shoulders.
fn ready_made(name: &str) -> Loadout {
    let mut made = Loadout::default();
    for slot in [Slot::Head, Slot::Torso, Slot::Arms, Slot::Legs, Slot::Engines] {
        let piece = format!("{name}_{slot:?}").to_lowercase();
        made.set(slot, &piece).unwrap();
    }
    made.set(Slot::RightHand, &format!("{name}_gun")).unwrap();
    made.set(Slot::Shoulders, "bare").unwrap();
    made
}

/// As in designs/cloudburst.toml.
fn cloudburst() -> Loadout {
    ready_made("cloudburst")
}

/// As in designs/skipjack.toml.
fn skipjack() -> Loadout {
    ready_made("skipjack")
}

fn light() -> Loadout {
    made_of(&[(Slot::Torso, "crucible"), (Slot::Legs, "heron"), (Slot::Engines, "dragonfly")])
}

fn gunner() -> Loadout {
    made_of(&[(Slot::RightHand, "bellringer"), (Slot::LeftHand, "millstone")])
}

fn two_cannons() -> Loadout {
    made_of(&[(Slot::Head, "lookout"), (Slot::Shoulders, "hammerfall"), (Slot::LeftHand, "sunspear")])
}

#[test]
fn the_default_mech_is_exactly_what_the_tuning_says() {
    let mut tuning = Tuning::default();
    for step in 0..3 {
        let rig = Loadout::default().rig(&tuning);
        assert_eq!((rig.weight, rig.lightness), (fp_int(100), Fp::ONE));
        assert_eq!(rig.body, tuning);
        assert!(rig.weapons.iter().all(|weapon| *weapon == tuning));
        // Whatever it has been tuned to.
        for (index, param) in Tuning::PARAMS.iter().enumerate() {
            param.set(&mut tuning, if (index + step) % 2 == 0 { param.max } else { param.min });
        }
    }
}

#[test]
fn every_item_is_sound() {
    let mut ids: Vec<_> = ITEMS.iter().map(|item| item.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), ITEMS.len(), "two items share an id");
    for item in ITEMS {
        assert!(
            (item.weight > 0 || ["empty", BARE].contains(&item.id)) && !item.name.is_empty() && !item.about.is_empty(),
            "{}",
            item.id
        );
        let picked = Slot::ALL.iter().any(|slot| slot.choices().any(|choice| choice.id == item.id));
        assert!(picked != item.ready_made && Slot::ALL.iter().any(|slot| slot.takes(item.fits)), "{} fits nowhere", item.id);
        for change in item.changes {
            let (name, group) = (change.param.name, change.param.group);
            assert_ne!(group, "bot", "{}: how a bot plays is not a part of a mech", item.id);
            // A weapon only changes itself, or the other hand would get it too.
            if item.fires.is_some() {
                let its = |weapon| match weapon {
                    Weapon::Cannon => "cannon_",
                    Weapon::Missile => "missile_",
                    Weapon::Plasma => "plasma_",
                    Weapon::Rotary | Weapon::Downpour => "rotary_",
                    Weapon::Shell | Weapon::Slug => "shell_",
                    Weapon::Beam => "beam_",
                    Weapon::Coil => "coil_",
                    Weapon::Hammer => "hammer_",
                    Weapon::Sting => "sting_",
                    Weapon::Scatter => "scatter_",
                    Weapon::Rocket => "volley_",
                    Weapon::Rail => "rail_",
                    Weapon::Arc => "arc_",
                    Weapon::Fan => "fan_",
                    Weapon::Drone => "drone_",
                    Weapon::Ward => "ward_",
                    Weapon::Blade => "lunge_",
                    Weapon::Crescent => "crescent_",
                    Weapon::Harpoon => "harpoon_",
                    Weapon::Lure => "lure_",
                    Weapon::Quill => "quill_",
                    Weapon::Greatsword => "sword_",
                    Weapon::Guard => "guard_",
                    Weapon::Twin => "twin_",
                    // It is armor.
                    Weapon::Bare => "",
                    Weapon::Rifle => "rifle_",
                    Weapon::Swell => "swell_",
                    Weapon::Brace => "brace_",
                    Weapon::Mortar => "mortar_",
                    Weapon::Spear => "reprisal_",
                    Weapon::Cluster | Weapon::Bomblet => "cluster_",
                };
                let fires = item.fires.into_iter().chain(item.also_fires);
                assert!(fires.into_iter().any(|weapon| name.starts_with(its(weapon))), "{} changes {name}", item.id);
            }
            // Out of range it would be cut off, and do less than it says.
            let default = change.param.get(&Tuning::default());
            let changed = match change.by {
                By::Times(factor) => default * factor,
                By::Plus(more) => default + more,
            };
            assert!(changed != default && changed >= change.param.min && changed <= change.param.max, "{}: {name}", item.id);
        }
    }
    for slot in Slot::ALL {
        assert!(slot.choices().count() > 1, "nothing to choose for {}", slot.id());
    }
}

/// Whatever is put together: or whoever has it would never have to come down.
#[test]
fn standing_fills_the_tank_faster_than_the_air_does() {
    for torso in Slot::Torso.choices() {
        for engines in Slot::Engines.choices() {
            for fittings in Slot::Fitting1.choices().flat_map(|one| Slot::Fitting2.choices().map(move |two| (one, two))) {
                let mut made = Loadout::default();
                made.set(Slot::Torso, torso.id).unwrap();
                made.set(Slot::Engines, engines.id).unwrap();
                made.set(Slot::Fitting1, fittings.0.id).unwrap();
                // Not the same one twice.
                let _ = made.set(Slot::Fitting2, fittings.1.id);
                let body = World::with_loadouts(Arena::flat(1_000), Tuning::default(), &[made]).tuning_of(0);
                assert!(body.regen_air < body.regen_ground, "{} {} {fittings:?}", torso.id, engines.id);
            }
        }
    }
}

#[test]
fn an_item_only_goes_where_it_fits() {
    let mut loadout = Loadout::default();
    assert_eq!(loadout.set(Slot::Head, "rampart"), Err(Misfit::WrongSlot));
    assert_eq!(loadout.set(Slot::Shoulders, "sunspear"), Err(Misfit::WrongSlot));
    assert_eq!(loadout.set(Slot::Head, "nothing"), Err(Misfit::NoSuchItem));
    assert_eq!(loadout, Loadout::default());
    assert_eq!(loadout.set(Slot::Torso, "rampart"), Ok(()));
    assert_eq!(loadout.get(Slot::Torso).id, "rampart");
}

/// Metres after `ticks` of `input` over open ground, with a clear view of how fast it ended up.
fn run(loadout: Loadout, input: Input, ticks: u32) -> (f64, f64) {
    let mut world = World::with_loadouts(Arena::flat(8_000), Tuning::default(), &[loadout]);
    let from = world.mechs[0].position;
    for _ in 0..ticks {
        world.step(&[input]);
    }
    let mech = &world.mechs[0];
    ((mech.position - from).length().to_num(), mech.velocity.flat().length().to_num())
}

#[test]
fn a_heavy_mech_is_slower_off_the_mark_and_a_light_one_quicker() {
    let ahead = Input { move_forward: 127, ..Input::default() };
    let [heavy_far, normal_far, light_far] = [heavy(), Loadout::default(), light()].map(|made| run(made, ahead, 30).0);
    assert!(heavy_far < normal_far * 0.9 && normal_far * 1.05 < light_far, "{heavy_far} {normal_far} {light_far}");
    let [heavy_top, normal_top, light_top] = [heavy(), Loadout::default(), light()].map(|made| run(made, ahead, 240).1);
    assert!(heavy_top < normal_top && normal_top < light_top, "{heavy_top} {normal_top} {light_top}");
    // Heavy, but not helpless.
    assert!(heavy_top > normal_top * 0.75, "{heavy_top} of {normal_top}");
}

#[test]
fn the_same_hit_shoves_a_heavy_mech_less_and_it_lasts_longer() {
    let hits = |made: Loadout| {
        let mut world = World::with_loadouts(Arena::flat(4_000), Tuning::default(), &[Loadout::default(), made]);
        world.mechs[0] = Mech::new(Vec3Fp::ints(0, 0, 150), 0, &world.tuning);
        world.mechs[1] = Mech::with_loadout(Vec3Fp::ints(0, 0, -150), 0x8000, &world.tuning, made);
        let (mut shove, mut count) = (0.0_f64, 0);
        for _ in 0..6_000 {
            let there = world.mechs[1].velocity;
            let gap = world.mechs[1].position - world.mechs[0].position;
            let yaw = mech_sim::math::yaw_of(gap.flat());
            world.step(&[
                Input { yaw, buttons: Buttons::RIGHT_HAND, ..Input::default() },
                Input { yaw: yaw.wrapping_add(0x8000), ..Input::default() },
            ]);
            if world.events.iter().any(|event| matches!(event.kind, EventKind::Hit { .. })) {
                count += 1;
                shove = shove.max((world.mechs[1].velocity - there).length().to_num());
            }
            if !world.mechs[1].alive() {
                break;
            }
        }
        (shove, count)
    };
    let (heavy, normal, light) = (hits(heavy()), hits(Loadout::default()), hits(light()));
    assert!(heavy.0 < normal.0 * 0.8 && light.0 > normal.0 * 1.1, "{heavy:?} {normal:?} {light:?}");
    assert!(heavy.1 > normal.1 && normal.1 > light.1, "{heavy:?} {normal:?} {light:?}");
}

/// How much of a barrage from 400 m lands on a mech that strafes, and quick boosts once with the
/// nearest missile this many ticks away.
fn barrage(missiles: &str, target: Loadout, ticks_out: i32) -> f64 {
    let shooter = made_of(&[(Slot::Shoulders, missiles)]);
    let mut world = World::with_loadouts(Arena::flat(4_000), Tuning::default(), &[shooter, target]);
    // Tough enough to take it all without staggering, so that each missile is counted.
    world.tuning.armor_max = fp_int(16_000);
    world.tuning.stagger_limit = fp_int(1_300);
    world.mechs[0] = Mech::with_loadout(Vec3Fp::ints(0, 0, 200), 0, &world.tuning, shooter);
    world.mechs[1] = Mech::with_loadout(Vec3Fp::ints(0, 0, -200), 0x8000, &world.tuning, target);
    let (mut fired, mut struck, mut boosted) = (0, 0, 0);
    for tick in 0..700 {
        let gap = world.mechs[1].position - world.mechs[0].position;
        let near = world.projectiles.iter().filter(|shot| shot.age > 20).any(|shot| {
            let left: f64 = (world.mechs[1].middle() - shot.position).length().to_num();
            left / shot.velocity.length().to_num::<f64>() * 60.0 <= f64::from(ticks_out)
        });
        boosted += i32::from(near || boosted > 0);
        let quick = if (1..4).contains(&boosted) { Buttons::QUICK_BOOST } else { Buttons::default() };
        let fire = if tick == 60 { Buttons::SHOULDERS } else { Buttons::default() };
        world.step(&[
            Input { yaw: mech_sim::math::yaw_of(gap.flat()), buttons: fire, ..Input::default() },
            Input { yaw: 0x8000, move_right: 127, buttons: quick, ..Input::default() },
        ]);
        for event in &world.events {
            fired += i32::from(matches!(event.kind, EventKind::Launched { .. }));
            struck += i32::from(matches!(event.kind, EventKind::Hit { .. }));
        }
    }
    f64::from(struck) / f64::from(fired)
}

/// What the game promises about missiles holds for every kind, and for the heaviest mech too.
#[test]
fn a_well_timed_quick_boost_dodges_every_kind_of_missile() {
    for missiles in Slot::Shoulders.choices().filter(|item| item.fires == Some(Weapon::Missile)) {
        for (name, target) in [("default", Loadout::default()), ("heavy", heavy()), ("light", light())] {
            let hit = barrage(missiles.id, target, -1);
            assert!(hit > 0.8, "only {hit} of {} hit a {name} mech that didn't dodge", missiles.id);
            for ticks_out in [8, 10, 12] {
                let hit = barrage(missiles.id, target, ticks_out);
                assert!(hit < 0.45, "{hit} of {} hit a {name} mech through a dodge {ticks_out} ticks out", missiles.id);
            }
        }
    }
}

/// Two of the same kind, each its own weapon: its own place, trigger, reload and damage.
#[test]
fn both_hands_can_hold_the_same_kind_of_weapon() {
    let made = made_of(&[(Slot::RightHand, "daybreaker"), (Slot::LeftHand, "sunspear")]);
    let mut world = World::with_loadouts(Arena::flat(4_000), Tuning::default(), &[made, Loadout::default()]);
    world.mechs[0] = Mech::with_loadout(Vec3Fp::ints(0, 0, 150), 0, &world.tuning, made);
    world.mechs[1] = Mech::new(Vec3Fp::ints(0, 0, -150), 0x8000, &world.tuning);
    let (mut from, mut hits) = (Vec::new(), Vec::new());
    for tick in 0..120 {
        let buttons = if tick < 3 { Buttons::RIGHT_HAND.with(Buttons::LEFT_HAND) } else { Buttons::default() };
        world.step(&[Input { buttons, ..Input::default() }, Input { yaw: 0x8000, ..Input::default() }]);
        for event in &world.events {
            match event.kind {
                EventKind::Launched { at, weapon, .. } => {
                    assert_eq!(weapon, Weapon::Cannon);
                    from.push(at.x.to_num::<f64>());
                }
                EventKind::Hit { damage, .. } => hits.push(damage),
                _ => {}
            }
        }
    }
    // The quick one from the left hand first, then the big one from the right.
    let rig = world.rig(0);
    assert!(from.len() == 2 && from[0] < -3.0 && from[1] > 3.0, "{from:?}");
    assert_eq!(hits, [rig.weapons[2].cannon_damage, rig.weapons[0].cannon_damage]);
    assert!(hits[1] > hits[0]);
    assert!(world.mechs[0].weapons[0].wait > 0 && world.mechs[0].weapons[2].wait == 0);
}

#[test]
fn a_mech_comes_back_as_what_it_was() {
    let (kills, world) = duel([heavy(), light()], 5, 240);
    assert!(kills[0] > 0 && kills[1] > 0, "{kills:?}");
    assert_eq!((world.mechs[0].loadout, world.mechs[1].loadout), (heavy(), light()));
    let full = [0, 1].map(|index| world.tuning_of(index).armor_max);
    assert!(full[0] > world.tuning.armor_max && full[1] < world.tuning.armor_max);
    assert!(world.mechs[0].armor <= full[0] && world.mechs[1].armor <= full[1]);
}

/// The same on every machine, for what the default fight never works out: weight, changed numbers
/// and the other weapons.
#[test]
fn a_fight_between_different_mechs_reaches_the_known_checksum() {
    let sum = |sides| format!("{:016x}", duel(sides, 1, 120).1.checksum());
    assert_eq!(sum([heavy(), gunner()]), "1e6c3d076ed6627b");
    assert_ne!(sum([gunner(), heavy()]), sum([heavy(), gunner()]));
}

/// One mech over open ground with a wall ahead of it, which holds these triggers for `held` ticks.
fn at_a_wall(made: Loadout, buttons: Buttons, held: u32) -> Vec<(u32, EventKind)> {
    let wall = Solid { min: Vec3Fp::ints(-60, 0, -120), max: Vec3Fp::ints(60, 80, -100) };
    let spawns = [(Vec3Fp::ZERO, 0); 2];
    let arena = Arena::new(fp_int(1_000), fp_int(1_000), vec![wall], spawns);
    let mut world = World::with_loadouts(arena, Tuning::default(), &[made]);
    let mut seen = Vec::new();
    for tick in 0..240 {
        world.step(&[Input { buttons: if tick < held { buttons } else { Buttons::default() }, ..Input::default() }]);
        seen.extend(world.events.iter().map(|event| (tick, event.kind)));
    }
    seen
}

#[test]
fn a_rotary_cannon_spins_up_and_fires_until_it_is_let_go_or_empty() {
    let launches = |held| -> Vec<u32> {
        let seen = at_a_wall(gunner(), Buttons::LEFT_HAND, held).into_iter();
        seen.filter(|(_, kind)| matches!(kind, EventKind::Launched { weapon: Weapon::Rotary, mount: 2, .. }))
            .map(|(tick, _)| tick)
            .collect()
    };
    let whole = launches(239);
    assert_eq!(whole.len(), 26);
    assert_eq!((whole[0], whole[1] - whole[0]), (36, 5), "0.6 s to spin up, then 12 a second");
    assert_eq!(launches(68).len(), 7, "let go, it stops");
    assert_eq!(launches(10).len(), 0);
}

#[test]
fn a_shell_cannon_glows_fires_one_shell_and_kicks() {
    let seen = at_a_wall(gunner(), Buttons::RIGHT_HAND, 1);
    let fired: Vec<_> = seen.iter().filter(|(_, kind)| matches!(kind, EventKind::Launched { .. })).collect();
    assert!(matches!(fired[..], [(30, EventKind::Launched { weapon: Weapon::Shell, mount: 0, .. })]), "{fired:?}");
    let fire = Input { buttons: Buttons::RIGHT_HAND, ..Input::default() };
    let kicked = |ticks| run(gunner(), fire, ticks).1;
    assert!(kicked(31) > 30.0 && kicked(29) == 0.0);
}

/// Anything on anything, with the game's numbers at their ends: nothing overflows, and every shot ends.
#[test]
fn any_mech_survives_any_tuning() {
    let mut dice = 7_u32;
    let mut roll = |most: usize| {
        dice = dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (dice >> 16) as usize % most
    };
    for round in 0..60 {
        let mut tuning = Tuning::default();
        for param in Tuning::PARAMS {
            match roll(if round < 20 { 40 } else { 4 }) {
                0 => param.set(&mut tuning, param.min),
                1 => param.set(&mut tuning, param.max),
                _ => {}
            }
        }
        let made = [0, 1].map(|_| {
            let mut made = Loadout::default();
            for slot in Slot::ALL {
                let choices: Vec<_> = slot.choices().collect();
                made.set(slot, choices[roll(choices.len())].id).unwrap();
            }
            made
        });
        let mut world = World::with_loadouts(Arena::colony(), tuning, &made);
        let mut bots = [Bot::new(round + 1, 0), Bot::new(round + 90, 0x8000)];
        for _ in 0..600 {
            let inputs = [0, 1].map(|index| bots[index].think(&world, index));
            world.step(&inputs);
        }
        for (index, mech) in world.mechs.iter().enumerate() {
            let own = world.tuning_of(index);
            assert!(mech.armor <= own.armor_max && mech.energy <= own.energy_max && mech.energy >= 0, "round {round}");
        }
    }
}

/// No choice may be the only good one, or a wasted one. `balance_table` has the closer look.
#[test]
fn every_item_wins_fights_and_loses_some() {
    std::thread::scope(|scope| {
        for (item, made) in each_change() {
            scope.spawn(move || {
                // Fewer than this and chance decides.
                let fights: Vec<_> = (1..9).map(|seed| duel([made, Loadout::default()], seed * 13, 120).0).collect();
                let [won, lost] = [0, 1].map(|side| fights.iter().map(|kills| kills[side]).sum::<u32>());
                assert!(won * 4 > lost && lost * 4 > won, "{}: {won} to {lost}", item.id);
            });
        }
    });
}

#[test]
#[ignore = "prints how each item fares against the default mech, to tune by. ONLY=stampede,thresher picks some"]
fn balance_table() {
    let rows: Vec<_> = std::thread::scope(|scope| {
        let whole = [
            ("(heavy)", heavy()),
            ("(light)", light()),
            ("(two cannons)", two_cannons()),
            ("(gunner)", gunner()),
            ("(ammonite)", ammonite()),
            ("(hermit)", hermit()),
            ("(thumbsplitter)", thumbsplitter()),
            ("(man_o_war)", man_o_war()),
            ("(fiddler)", fiddler()),
            ("(wrecklight)", wrecklight()),
            ("(volans)", volans()),
            ("(penitent)", penitent()),
            ("(verdict)", crate::common::forms(mech_sim::Ace::Verdict)[0]),
            ("(vigil)", crate::common::forms(mech_sim::Ace::Vigil)[0]),
            ("(cinder)", crate::common::forms(mech_sim::Ace::Cinder)[0]),
            ("(marshal)", crate::common::forms(mech_sim::Ace::Marshal)[0]),
            ("(cloudburst)", cloudburst()),
            ("(skipjack)", skipjack()),
        ];
        let only = std::env::var("ONLY").unwrap_or_default();
        let running: Vec<_> = (each_change().map(|(item, made)| (item.id, made)).chain(whole))
            .filter(|(name, _)| only.is_empty() || only.split(',').any(|one| one == *name))
            .map(|(name, made)| {
                scope.spawn(move || {
                    let mut score = [0, 0];
                    for seed in 0..30 {
                        // Half of them from the other side.
                        let sides = if seed % 2 == 0 { [made, Loadout::default()] } else { [Loadout::default(), made] };
                        let (kills, _) = duel(sides, seed * 13 + 1, 180);
                        score[0] += kills[(seed % 2) as usize];
                        score[1] += kills[1 - (seed % 2) as usize];
                    }
                    let share = 100 * score[0] / (score[0] + score[1]).max(1);
                    format!("{:14} {:3} t  {:3} : {:3}  {share}%", name, made.weight(), score[0], score[1])
                })
            })
            .collect();
        running.into_iter().map(|row| row.join().unwrap()).collect()
    });
    println!("{}", rows.join("\n"));
}
