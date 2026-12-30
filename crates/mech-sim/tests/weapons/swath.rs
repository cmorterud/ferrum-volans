//! The two beams that are as wide as a house, Seawall's and Groundswell's: what they take with them along their way, what is
//! safe from them, and what a shield does about one.
#![allow(clippy::float_arithmetic)]

use mech_sim::parts::BARE;
use mech_sim::{
    Arena, Buttons, EventKind, Input, Loadout, Mech, Place, Prop, PropKind, Slot, Solid, Tuning, Vec3Fp, World, fp_int,
};

const FIRE: Buttons = Buttons::RIGHT_HAND;
const SHIELD: Buttons = Buttons::LEFT_HAND;
const NONE: Buttons = Buttons(0);
/// Ticks for which each holds its trigger, to have all of its beam.
const GUNS: [(&str, u32); 2] = [("seawall", 170), ("groundswell", 200)];

fn ready_made(name: &str) -> Loadout {
    let mut made = Loadout::default();
    let slots = [Slot::Head, Slot::Torso, Slot::Arms, Slot::Legs, Slot::Engines, Slot::RightHand];
    for (slot, part) in slots.into_iter().zip(["head", "torso", "arms", "legs", "engines", "gun"]) {
        made.set(slot, &format!("{name}_{part}")).unwrap();
    }
    made.set(Slot::Shoulders, BARE).unwrap();
    made
}

fn block(x: i32, z: i32, half: i32, height: i32) -> Solid {
    Solid { min: Vec3Fp::ints(x - half, 0, z - half), max: Vec3Fp::ints(x + half, height, z + half) }
}

/// It looks along -z, and the other one stands so far off, and so far to the right.
fn range(name: &str, foe: (i32, i32), solids: Vec<Solid>, props: Vec<Prop>) -> World {
    let spawns = [(Vec3Fp::ZERO, 0), (Vec3Fp::ints(foe.0, 0, -foe.1), 0x8000)];
    let arena = Arena::new(fp_int(3_000), fp_int(1_000), solids, spawns).with_props(props);
    World::with_loadouts(arena, Tuning::default(), &[ready_made(name), Loadout::default()])
}

fn press(buttons: Buttons) -> Input {
    Input { buttons, ..Input::default() }
}

fn still() -> Input {
    Input { yaw: 0x8000, ..Input::default() }
}

/// One whole beam. Tells everything that happened.
fn one_beam(world: &mut World, held: u32, foe: impl Fn(u32, &World) -> Input) -> Vec<(u32, usize, EventKind)> {
    let mut seen = Vec::new();
    for tick in 0..held + 150 {
        let foe = foe(tick, world);
        world.step(&[press(if tick < held { FIRE } else { NONE }), foe]);
        seen.extend(world.events.iter().map(|event| (tick, event.mech, event.kind)));
    }
    seen
}

fn hits(seen: &[(u32, usize, EventKind)]) -> usize {
    seen.iter().filter(|(_, mech, kind)| *mech == 1 && matches!(kind, EventKind::Hit { by: 0, .. })).count()
}

#[test]
fn seawalls_beam_burns_for_as_long_as_it_is_held_and_no_longer_than_it_can() {
    let burnt = |held: u32| {
        let mut world = range("seawall", (0, 300), vec![], vec![]);
        (0..200)
            .filter(|tick| {
                world.step(&[press(if *tick < held { FIRE } else { NONE }), still()]);
                !world.beams.is_empty()
            })
            .count()
    };
    assert_eq!(burnt(25), 0, "it has to charge first");
    assert!((25..=35).contains(&burnt(60)), "{}", burnt(60));
    assert!((105..=110).contains(&burnt(150)), "{}", burnt(150));
}

#[test]
fn it_can_be_swept_across_somebody_who_runs() {
    // At a stroll nobody gets out of it.
    let mut world = range("seawall", (0, 250), vec![], vec![]);
    let seen = one_beam(&mut world, 170, |_, _| Input { move_right: 127, ..still() });
    assert!(hits(&seen) > 5, "{}", hits(&seen));
}

/// Crates in two rows beside the middle of its way, and one far outside.
#[test]
fn everything_in_its_width_goes_and_nothing_beside_it() {
    for ((name, held), near, far) in [(GUNS[0], 5, 16), (GUNS[1], 14, 32)] {
        let crate_at = |x: i32, z: i32| Prop { kind: PropKind::Cargo, solid: block(x, z, 2, 14) };
        let rows = [-100, -180, -260].map(|z| [crate_at(-near, z), crate_at(near, z), crate_at(-far, z), crate_at(far, z)]);
        let mut world = range(name, (0, 400), vec![], rows.concat());
        one_beam(&mut world, held, |_, _| still());
        for (index, prop) in world.props.iter().enumerate() {
            assert_eq!(prop.broken, index % 4 < 2, "{name}: crate {index}");
        }
    }
}

#[test]
fn what_stands_behind_a_block_at_its_edge_is_safe() {
    for wall in [false, true] {
        // The middle of the beam goes by on the left of the block, and the mech behind that is still in its width.
        let solids = if wall { vec![block(16, -150, 11, 40)] } else { vec![] };
        let mut world = range("groundswell", (12, 300), solids, vec![]);
        // Straight ahead, whoever is there.
        world.tuning.lock_range = fp_int(1);
        let mut world =
            World::with_loadouts(world.arena.as_ref().clone(), world.tuning, &[ready_made("groundswell"), Loadout::default()]);
        let seen = one_beam(&mut world, 200, |_, _| still());
        assert_eq!(hits(&seen) > 5, !wall, "{}", hits(&seen));
    }
}

/// Down a street of the colony, and along the buildings on one side of it.
#[test]
fn it_opens_the_buildings_that_it_meets_and_those_that_it_grazes() {
    for (name, held) in GUNS {
        let mut holes = Vec::new();
        for x in [700, 725] {
            let made = [ready_made(name), Loadout::default()];
            let mut world = World::with_loadouts(Place::Colony.arena(), Tuning::default(), &made);
            world.ruins.breaks = true;
            world.mechs[0] = Mech::with_loadout(Vec3Fp::ints(x, 0, 950), 0, &world.tuning, made[0]);
            world.mechs[1].position = Vec3Fp::ints(-900, 0, -900);
            one_beam(&mut world, held, |_, _| still());
            holes.push(world.ruins.holes.len());
        }
        println!("{name}: {holes:?} holes");
        assert!(holes[0] >= 3 && holes.iter().all(|holes| *holes < 20), "{name}: {holes:?}");
    }
}

/// The shield up from so many ticks before the beam comes, or from the start.
#[test]
fn a_shield_raised_at_the_last_moment_stops_all_of_a_beam_and_one_that_was_up_wears_down() {
    for (name, held) in GUNS {
        let spawns = [(Vec3Fp::ZERO, 0), (Vec3Fp::ints(0, 0, -300), 0x8000)];
        let made = [ready_made(name), ready_made("seawall")];
        // So much that it stands to the end.
        let tuning = Tuning { armor_max: fp_int(9_000), ..Tuning::default() };
        let new = || World::with_loadouts(Arena::new(fp_int(3_000), fp_int(1_000), vec![], spawns), tuning, &made);
        let comes = one_beam(&mut new(), held, |_, _| still());
        let comes = comes.iter().find(|(.., kind)| matches!(kind, EventKind::BeamFired)).unwrap().0;
        let raised = |from: u32| {
            let mut world = new();
            let up = |tick: u32| if tick >= from { SHIELD } else { NONE };
            one_beam(&mut world, held, |tick, _| Input { buttons: up(tick), ..still() });
            let lost = (world.tuning_of(1).armor_max - world.mechs[1].armor).to_num::<f64>();
            (lost, world)
        };
        let ((late, world), (early, _)) = (raised(comes - 6), raised(0));
        assert_eq!((late, world.mechs[1].wards[1].to_num::<f64>()), (0.0, 0.0), "{name}");
        let (open, _) = raised(u32::MAX);
        println!("{name}: {open} without a shield, {early} behind one");
        assert!(early > 0.0 && early < 0.7 * open, "{name}: {early} of {open}");
    }
}

/// A whole beam of the great cannon on a shield that has been up for a while, with this much worn off it in percent, and its
/// middle so far beside whoever holds that. Gives what the mech lost, how much of the shield is left, and whether it broke.
fn on_a_shield(name: &str, worn: i32, beside: i32, turned: u16) -> (f64, f64, bool) {
    let spawns = [(Vec3Fp::ZERO, 0), (Vec3Fp::ints(beside, 0, -200), 0x8000)];
    let made = [ready_made("groundswell"), ready_made(name)];
    // So much that it stands to the end.
    let tuning = Tuning { armor_max: fp_int(9_000), ..Tuning::default() };
    let mut world = World::with_loadouts(Arena::new(fp_int(3_000), fp_int(1_000), vec![], spawns), tuning, &made);
    let own = world.rig(1).weapons[Slot::LeftHand.mount()];
    world.mechs[1].wards[1] = own.guard_most * worn / 100;
    let behind = Input { yaw: 0x8000_u16.wrapping_add(turned), buttons: SHIELD, ..Input::default() };
    let mut broke = false;
    for tick in 0..350 {
        world.step(&[press(if tick < 200 { FIRE } else { NONE }), behind]);
        broke |= world.events.iter().any(|event| matches!(event.kind, EventKind::ShieldBroken { .. }));
        if let Some(way) = &mut world.mechs[0].beam {
            *way = Vec3Fp::ints(0, 0, -1);
        }
    }
    let mech = &world.mechs[1];
    ((world.tuning_of(1).armor_max - mech.armor).to_num(), mech.guard_left(&own).to_num(), broke)
}

#[test]
fn carapaces_wall_holds_through_a_whole_beam_of_the_great_cannon() {
    // Also where only the edge of the beam gets there: its middle passes beside the wall then.
    for beside in [0, 6, 12, -15, 16] {
        let (lost, left, broke) = on_a_shield("carapace", 0, beside, 0);
        assert!(!broke && lost == 0.0, "{beside}: it lost {lost}");
        assert!(left > 0.1 && left < 0.25, "{beside}: {left} is left, so it doesn't stand a second one");
    }
    // It turned a little to the side meanwhile.
    assert_eq!(on_a_shield("carapace", 0, 0, 0x2000).0, 0.0);
}

#[test]
fn a_worn_wall_a_turned_one_and_other_shields_do_not() {
    let (lost, _, broke) = on_a_shield("carapace", 40, 0, 0);
    assert!(broke && lost > 0.0, "it lost {lost}");
    assert!(on_a_shield("carapace", 0, 0, 0x8000).0 > 2_000.0, "nothing covers its back");
    assert!(on_a_shield("seawall", 0, 0, 0).2);
}

/// The way that a place lies in from another one, as a yaw.
fn yaw_to(from: Vec3Fp, to: Vec3Fp) -> u16 {
    let gap = (to - from).flat();
    let turns = (-gap.x.to_num::<f64>()).atan2(-gap.z.to_num::<f64>()) / std::f64::consts::TAU;
    (turns * 65_536.0).round() as i32 as u16
}

#[test]
fn a_gun_points_along_its_beam_for_as_long_as_that_burns_and_nobody_turns_away_from_it() {
    for (name, held) in GUNS {
        let mut world = range(name, (0, 900), Vec::new(), Vec::new());
        let (mut burned, mut yaw) = (0, 0u16);
        for tick in 0..held + 170 {
            // Whoever looks round while it burns is half a turn ahead of it at once.
            if world.mechs[0].burns() || burned > 0 {
                yaw = 0x7000;
            }
            let own = Input { yaw, ..press(if tick < held { FIRE } else { NONE }) };
            world.step(&[own, still()]);
            let Some(beam) = world.beams.iter().find(|beam| beam.owner == 0).copied() else { continue };
            burned += 1;
            let mech = &world.mechs[0];
            let mount = usize::from(beam.mount);
            // On its last tick it has gone out by the time anybody could ask.
            if mech.beam.is_some() {
                let off =
                    yaw_to(beam.from, beam.to).wrapping_sub(yaw_to(mech.muzzle(Slot::RightHand), world.points_at(0, mount)));
                assert!((off as i16).abs() < 120, "{name}: its gun is {off} off its beam, {burned} ticks in");
            }
            let round = mech.body_yaw.wrapping_sub(yaw_to(beam.from, beam.to)) as i16;
            assert!(round.abs() < 0x2000, "{name}: it has turned {round} away from its beam, {burned} ticks in");
        }
        assert!(burned > 60, "{name} burned for {burned} ticks");
        let round = world.mechs[0].body_yaw.wrapping_sub(yaw) as i16;
        assert!(round.abs() < 0x400, "{name}: once that is over it faces where it looks, but it is {round} off");
    }
}
