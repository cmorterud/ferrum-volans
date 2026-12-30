//! What a raised shield stops ends where it stands, and not at the body behind it: every weapon there is against each of them.
#![allow(clippy::float_arithmetic)]

use mech_sim::parts::BARE;
use mech_sim::{Arena, Buttons, EventKind, Input, Loadout, Prop, PropKind, Slot, Solid, Tuning, Vec3Fp, Weapon, World, fp_int};

const SHIELD: Buttons = Buttons::LEFT_HAND;

fn ready_made(name: &str) -> Loadout {
    let mut made = Loadout::default();
    let slots = [Slot::Head, Slot::Torso, Slot::Arms, Slot::Legs, Slot::Engines, Slot::RightHand];
    for (slot, part) in slots.into_iter().zip(["head", "torso", "arms", "legs", "engines", "gun"]) {
        made.set(slot, &format!("{name}_{part}")).unwrap();
    }
    made.set(Slot::Shoulders, BARE).unwrap();
    made
}

/// Somebody with this weapon at the start, and `far` down -z whoever holds up a shield.
fn range(weapon: (Slot, &str), shield: &str, far: i32, props: Vec<Prop>) -> World {
    let spawns = [(Vec3Fp::ZERO, 0), (Vec3Fp::ints(0, 0, -far), 0x8000)];
    let arena = Arena::new(fp_int(3_000), fp_int(1_000), vec![], spawns).with_props(props);
    let shooter = if weapon.1.ends_with("_gun") {
        ready_made(weapon.1.trim_end_matches("_gun"))
    } else {
        let mut made = Loadout::default();
        made.set(weapon.0, weapon.1).unwrap();
        made
    };
    // So much that both of them stand to the end.
    let tuning = Tuning { armor_max: fp_int(9_000), ..Tuning::default() };
    World::with_loadouts(arena, tuning, &[shooter, ready_made(shield)])
}

fn hold(buttons: Buttons, yaw: u16) -> Input {
    Input { buttons, yaw, ..Input::default() }
}

/// How far in front of the second mech this is.
fn before(world: &World, at: Vec3Fp) -> f64 {
    (at - world.mechs[1].position).z.to_num()
}

#[test]
fn nothing_gets_as_far_as_the_mech_behind_carapaces_wall() {
    let hands = Slot::RightHand.choices().map(|item| (Slot::RightHand, Buttons::RIGHT_HAND, item));
    let shoulders = Slot::Shoulders.choices().map(|item| (Slot::Shoulders, Buttons::SHOULDERS, item));
    let mut met = 0;
    for (slot, trigger, item) in hands.chain(shoulders) {
        // Those come from above or go round, or are swung from close by, and one of them throws light and no shots.
        let others = [
            Weapon::Bare,
            Weapon::Mortar,
            Weapon::Cluster,
            Weapon::Drone,
            Weapon::Sting,
            Weapon::Hammer,
            Weapon::Greatsword,
            Weapon::Blade,
            Weapon::Lure,
            Weapon::Harpoon,
            Weapon::Quill,
            Weapon::Ward,
            Weapon::Spear,
        ];
        let mut world = range((slot, item.id), "carapace", 90, vec![]);
        if others.contains(&world.mechs[0].loadout.weapon(slot)) {
            continue;
        }
        let mut fended = 0;
        for tick in 0..420 {
            // Some have to be let go.
            let fires = tick % 200 < 140;
            world.step(&[hold(if fires { trigger } else { Buttons(0) }, 0), hold(SHIELD, 0x8000)]);
            // Of many at once the last ones come after it has broken.
            let stands = |event: &&mech_sim::Event| !matches!(event.kind, EventKind::ShieldBroken { .. });
            for event in world.events.iter().take_while(stands).filter(|event| event.mech == 1) {
                match event.kind {
                    // Some missiles come round to where it is open.
                    EventKind::Hit { at, .. } => assert!(before(&world, at) < 1.0, "{} went through", item.id),
                    EventKind::Fended { at, .. } => {
                        // It bends back to both sides, and a missile may come round its edge.
                        let gap: f64 = (at - world.mechs[1].position).flat().length().to_num();
                        let far = before(&world, at);
                        assert!(far > 5.0 || far < gap * 0.45, "{} got to {far} of {gap}", item.id);
                        fended += 1;
                    }
                    _ => {}
                }
            }
            // One shot of the heaviest breaks it.
            if world.mechs[1].guarding().is_none() {
                break;
            }
            for shot in &world.projectiles {
                let gap = (shot.position - world.mechs[1].position).flat().length();
                let aside = before(&world, shot.position) < gap.to_num::<f64>() * 0.6;
                assert!(gap > 8 || shot.position.y > 20 || aside, "{} flies on behind the wall", item.id);
            }
            for beam in &world.beams {
                if let Some(shield) = beam.met {
                    assert_eq!(shield.whose, 1);
                    // It bends back to both sides.
                    assert!(before(&world, shield.at) > 5.0);
                    assert!(!shield.ends || beam.to == shield.at);
                    fended += 1;
                }
            }
        }
        let homes = world.mechs[0].loadout.weapon(slot) == Weapon::Missile;
        assert!(fended > 0 || homes, "{} never got there", item.id);
        met += 1;
    }
    assert!(met > 12, "{met}");
}

#[test]
fn a_steel_shield_ends_beams_too() {
    for (gun, shield) in [("seawall_gun", "seawall"), ("solstice", "skipjack"), ("volute", "seawall"), ("loom", "skipjack")] {
        let mut world = range((Slot::RightHand, gun), shield, 120, vec![]);
        let mut seen = 0;
        for tick in 0..300 {
            let trigger = if tick % 200 < 140 { Buttons::RIGHT_HAND } else { Buttons(0) };
            world.step(&[hold(trigger, 0), hold(SHIELD, 0x8000)]);
            if world.mechs[1].guarding().is_none() {
                break;
            }
            for beam in &world.beams {
                let far = before(&world, beam.to);
                // Of a fan some pass on both sides.
                assert!(far > 4.0 || gun == "loom" && beam.met.is_none(), "{gun} gets to {far}");
                seen += u32::from(beam.met.is_some());
            }
        }
        assert!(seen > 5, "{gun}: {seen}");
    }
}

#[test]
fn a_beam_goes_on_once_the_shield_has_broken_or_is_down() {
    let mut world = range((Slot::RightHand, "seawall_gun"), "skipjack", 120, vec![]);
    let (mut held, mut past) = (0, 0);
    for _ in 0..170 {
        world.step(&[hold(Buttons::RIGHT_HAND, 0), hold(SHIELD, 0x8000)]);
        let up = world.mechs[1].guarding().is_some();
        for beam in &world.beams {
            let there = before(&world, beam.to);
            if beam.met.is_some() {
                assert_eq!(past, 0, "it doesn't come back");
                held += 1;
            } else {
                assert!(!up && there < -20.0, "{there}");
                past += 1;
            }
        }
    }
    assert!(held > 5 && past > 20, "{held} {past}");
}

#[test]
fn the_great_beam_goes_round_a_shield_and_spares_what_is_right_behind_it() {
    let crate_at = |x: i32, z: i32| Prop {
        kind: PropKind::Cargo,
        solid: Solid { min: Vec3Fp::ints(x - 2, 0, z - 2), max: Vec3Fp::ints(x + 2, 4, z + 2) },
    };
    // One in the lee, and one beside that.
    let props = vec![crate_at(0, -150), crate_at(12, -150)];
    let mut world = range((Slot::RightHand, "groundswell_gun"), "carapace", 120, props);
    let mut burnt = 0;
    for tick in 0..340 {
        world.step(&[hold(if tick < 200 { Buttons::RIGHT_HAND } else { Buttons(0) }, 0), hold(SHIELD, 0x8000)]);
        for beam in &world.beams {
            let shield = beam.met.expect("it is right in its way");
            assert!(!shield.ends && before(&world, beam.to) < -100.0);
            assert!((8.0..12.0).contains(&before(&world, shield.at)), "{}", before(&world, shield.at));
            burnt += 1;
        }
    }
    assert!(burnt > 90, "{burnt}");
    assert!(!world.props[0].broken, "that one stood behind the wall");
    assert!(world.props[1].broken);
}

#[test]
fn what_passes_beside_a_shield_or_comes_from_behind_is_not_stopped() {
    let stands = |yaw: u16, x: i32| {
        let mut world = range((Slot::RightHand, "solstice"), "carapace", 120, vec![]);
        world.mechs[1].position.x = fp_int(x);
        (0..200).any(|_| {
            // It looks straight ahead, whatever it has locked.
            world.mechs[0].locked = false;
            world.step(&[hold(Buttons::RIGHT_HAND, 0), hold(SHIELD, yaw)]);
            world.beams.iter().any(|beam| beam.met.is_some())
        })
    };
    assert!(stands(0x8000, 0));
    assert!(!stands(0, 0), "its back is open");
    assert!(!stands(0x8000, 40), "it is nowhere near");
}
