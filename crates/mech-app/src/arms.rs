//! The weapons: what each is called, which key fires it, how near it is to ready, and whether it would tell if it were
//! fired now. What is ready and forgotten gets a word.
//!
//! The two in the hands stand to the left and right of the bars, as the two buttons do on a mouse, and that is all there is
//! to a ready-made mech but its blade. Whatever else a mech has is in a smaller row over the bars.

use crate::Draw;
use crate::bindings::{Act, Bindings};
use crate::controls::Controls;
use crate::greatsword::{self, Steel};
use crate::hud::{self, small};
use crate::lesson::Lesson;
use crate::letters::{BONE, DARK};
use crate::pads::Names;
use crate::sim::{PLAYER, Sim};
use crate::view_tuning::ViewTuning;
use crate::words::{self, Words};
use bevy::prelude::*;
use mech_sim::{CHEST, CoreKind, Fp, Slot, Stance, TICKS_PER_SECOND, Weapon};

/// Seconds that a word about a forgotten weapon stays, and that it is quiet after one.
const STAYS: f32 = 3.5;
const QUIET: f32 = 14.0;
/// Seconds that a weapon flashes for when it has just loaded.
const FLASH: f32 = 0.45;
/// How wide the bars are, of the two hands and of all else, and the gap from those of the hands to the armor.
const WIDE: [f32; 2] = [148.0, 104.0];
const GAP: f32 = 26.0;
/// How many of the places are beside the bars.
const HANDS: usize = 2;
/// A mouse, in pixels, and the size of each of its buttons.
const MOUSE: Vec2 = Vec2::new(28.0, 40.0);
const BUTTON: Vec2 = Vec2::new(11.0, 16.0);

const PALE: Color = BONE;
const BROKEN: Color = Color::srgb(1.0, 0.3, 0.18);
const BEHIND: Color = Color::srgba(0.0, 0.0, 0.0, 0.55);

/// A place among them: the two hands, and then the row over the bars, from the left. What only some mechs have comes last.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Spot {
    Arm(Slot),
    /// Every mech has one. While it burns, the two hands before it are the ways to strike with it.
    Blade,
    Core,
    Chest,
    Flares,
}

const SPOTS: [Spot; 7] = [
    Spot::Arm(Slot::RightHand),
    Spot::Arm(Slot::LeftHand),
    Spot::Arm(Slot::Shoulders),
    Spot::Blade,
    Spot::Core,
    Spot::Chest,
    Spot::Flares,
];

/// What is to be seen at one place in the row.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Entry {
    name: &'static str,
    /// What fires it, and nothing for what goes off by itself.
    key: Option<&'static str>,
    color: Color,
    /// How full its bar is, from 0 to 1.
    full: f32,
    /// It would go off if its key were pressed.
    ready: bool,
    /// And it would do some good: something is locked, and near enough.
    tells: bool,
}

/// What a kind of weapon is called over its bar and among the keys, and its color.
pub fn label(weapon: Weapon) -> (&'static str, &'static str, Color) {
    match weapon {
        Weapon::Cannon => ("CANNON", "laser cannon", Color::srgb(0.45, 0.8, 1.0)),
        Weapon::Missile => ("MISSILES", "missile barrage", Color::srgb(1.0, 0.75, 0.35)),
        Weapon::Plasma => ("PLASMA", "plasma, charged", Color::srgb(0.35, 1.0, 0.75)),
        Weapon::Rotary => ("ROTARY", "rotary cannon, hold", Color::srgb(1.0, 0.6, 0.3)),
        Weapon::Downpour => ("GATLINGS", "both gatling guns, hold", Color::srgb(1.0, 0.66, 0.22)),
        Weapon::Slug => ("RIFLE", "rifle, one shot a click", Color::srgb(0.85, 0.95, 0.4)),
        Weapon::Shell => ("SHELL", "shell cannon", Color::srgb(1.0, 0.5, 0.4)),
        Weapon::Scatter => ("SCATTER", "scatter cannon", Color::srgb(1.0, 0.65, 0.4)),
        Weapon::Rocket => ("ROCKETS", "rocket volley", Color::srgb(1.0, 0.7, 0.3)),
        Weapon::Mortar => ("MORTARS", "siege mortars", Color::srgb(1.0, 0.55, 0.3)),
        Weapon::Cluster | Weapon::Bomblet => ("CLUSTER", "cluster shell", Color::srgb(1.0, 0.7, 0.45)),
        Weapon::Rail => ("RAIL GUN", "rail gun, hold", Color::srgb(0.85, 0.92, 1.0)),
        Weapon::Arc => ("LIGHTNING", "lightning", Color::srgb(0.65, 0.7, 1.0)),
        Weapon::Drone => ("DRONES", "pack of drones", Color::srgb(0.8, 0.95, 0.6)),
        Weapon::Spear => ("REPRISAL", "reprisal", Color::srgb(1.0, 0.38, 0.8)),
        Weapon::Ward => ("SHIELD", "shield, hold", Color::srgb(0.6, 0.85, 1.0)),
        Weapon::Guard => ("SHIELD", "shield, hold, or raise it just before a hit", Color::srgb(0.6, 0.85, 1.0)),
        Weapon::Bare => ("", "", PALE),
        Weapon::Rifle => ("RIFLE", "beam rifle", Color::srgb(0.6, 0.95, 0.95)),
        Weapon::Swell => ("CANNON", "great cannon, hold and let go", Color::srgb(1.0, 0.7, 0.4)),
        Weapon::Brace => ("BRACE", "brace for the gun, hold", Color::srgb(0.8, 0.85, 0.9)),
        Weapon::Fan => ("FAN", "fan of beams", Color::srgb(0.5, 0.95, 1.0)),
        Weapon::Coil => ("COIL", "coil, hold and let go", Color::srgb(1.0, 0.8, 0.5)),
        Weapon::Hammer => ("HAMMERS", "hammers, hold and let go", Color::srgb(1.0, 0.62, 0.35)),
        Weapon::Sting => ("STORM", "storm, hold", Color::srgb(0.75, 0.65, 1.0)),
        Weapon::Crescent => ("SWORD", "flying cuts, hold", Color::srgb(1.0, 0.72, 0.4)),
        Weapon::Harpoon => ("HARPOON", "harpoon, hold", Color::srgb(1.0, 0.82, 0.45)),
        Weapon::Greatsword => ("GREATSWORD", "greatsword", Color::srgb(1.0, 0.5, 0.25)),
        Weapon::Quill => ("NEEDLES", "fan of needles", Color::srgb(1.0, 0.62, 0.35)),
        Weapon::Lure => ("LAMP", "false light", Color::srgb(0.8, 1.0, 0.7)),
        Weapon::Blade => ("FIREBRAND", "firebrand", Color::srgb(1.0, 0.8, 0.5)),
        Weapon::Twin => ("BEAM", "beam cannon. Both together join", Color::srgb(0.78, 0.62, 1.0)),
        Weapon::Beam => ("BEAM", "beam cannon, hold", Color::srgb(0.7, 0.9, 1.0)),
    }
}

/// The first of those, as the trigger of this place has it: a sword that both fire strikes in two ways, and so does other
/// `steel`.
fn named(weapon: Weapon, slot: Slot, steel: Steel) -> &'static str {
    match (weapon, slot) {
        (Weapon::Greatsword, Slot::RightHand) if steel == Steel::Knives => "STAB",
        (Weapon::Greatsword, _) if steel == Steel::Knives => "SHEAR",
        (Weapon::Greatsword, Slot::RightHand) if steel == Steel::Lance => "THRUST",
        (Weapon::Greatsword, _) if steel == Steel::Lance => "CHARGE",
        (Weapon::Greatsword, Slot::RightHand) => "SWEEP",
        (Weapon::Greatsword, _) => "CLEAVE",
        _ => label(weapon).0,
    }
}

/// The key or the button for a place in the row.
fn key(spot: Spot, names: Names) -> Option<&'static str> {
    names.label(match spot {
        Spot::Arm(Slot::RightHand) => Act::RightHand,
        Spot::Arm(Slot::LeftHand) => Act::LeftHand,
        Spot::Arm(_) => Act::Shoulders,
        Spot::Blade => Act::Blade,
        Spot::Core => Act::Core,
        Spot::Chest => Act::Chest,
        Spot::Flares => return None,
    })
}

/// What pulling this trigger is called now, and the key for it.
pub fn called(sim: &Sim, slot: Slot, names: Names) -> Option<(&'static str, &'static str)> {
    let entry = entry(sim, Spot::Arm(slot), names)?;
    Some((entry.name, entry.key.unwrap_or("NO KEY")))
}

/// What the player's mech has there, if it has anything.
fn entry(sim: &Sim, spot: Spot, names: Names) -> Option<Entry> {
    let mech = sim.player();
    let rig = sim.world.rig(PLAYER);
    // Whoever has fallen in a duel of blades holds none, but no guns either.
    let blade = mech.blade.open() || sim.world.blades_only();
    let seconds = |ticks: u16| f32::from(ticks) / TICKS_PER_SECOND as f32;
    let share = |part: f32, whole: Fp| part / whole.to_num::<f32>().max(0.02);
    let loaded = |wait: u16, reload: Fp| 1.0 - share(seconds(wait), reload);
    if sim.world.sabers && matches!(spot, Spot::Core | Spot::Chest | Spot::Flares) {
        return None;
    }
    let (name, color, full, ready, tells) = match spot {
        Spot::Arm(slot) if blade => {
            let (own, color) = (&rig.body, label(Weapon::Blade).2);
            let (name, wait, tells) = match slot {
                Slot::RightHand => ("LUNGE", own.lunge_wait, sim.world.lunge_connects(PLAYER).is_some()),
                Slot::LeftHand if sim.world.tuning.parries() => ("PARRY", own.sweep_wait, sim.world.could_parry(PLAYER)),
                Slot::LeftHand => ("SWEEP", own.sweep_wait, sim.world.sweep_connects(PLAYER)),
                _ => return None,
            };
            let ready = mech.blade.lit() && mech.blade.strike.is_none() && mech.blade.wait == 0;
            // Whichever was struck last, the other waits for it too.
            let full = if ready { 1.0 } else { loaded(mech.blade.wait.max(mech.blade.weight.bare), wait).clamp(0.0, 0.99) };
            // White as it gathers, as with a gun that is wound up.
            let gathered = mech.blade.gathered(own).filter(|_| slot == Slot::RightHand);
            let (name, color, full) = gathered.map_or((name, color, full), |done| ("HEAVY", Color::WHITE, done.to_num::<f32>()));
            if mech.blade.blocks() && slot == Slot::LeftHand {
                // How much of it is left.
                let worn = mech.blade.weight.worn.to_num::<f32>();
                let color = Color::srgb(0.65, 0.85, 1.0).mix(&Color::srgb(1.0, 0.16, 0.08), worn * worn);
                return Some(Entry { name: "BLOCK", key: key(spot, names), color, full: 1.0 - worn, ready: true, tells: false });
            }
            (name, color, full, ready, tells)
        }
        // Nothing wears it down where one that holds isn't any hotter for it.
        Spot::Blade if sim.world.blades_only() && sim.world.tuning.opens_strikers() => return None,
        // There it is never put away, and all that heats it is what it catches.
        Spot::Blade if sim.world.blades_only() => {
            let (heat, broken) = (mech.blade.heat.to_num::<f32>(), mech.blade.broken());
            let color = Color::srgb(0.65, 0.85, 1.0).mix(&Color::srgb(1.0, 0.16, 0.08), heat * heat);
            let full = if broken { 0.0 } else { 1.0 - heat };
            return Some(Entry { name: "GUARD", key: None, color, full, ready: !broken, tells: false });
        }
        Spot::Blade => {
            let (name, _, color) = label(Weapon::Blade);
            let (heat, near) = (mech.blade.heat.to_num::<f32>(), rig.body.lunge_reach);
            let tells = mech.locked && sim.world.nearest_foe(PLAYER).is_some_and(|far| far <= near);
            match mech.blade.stance {
                Stance::Guns => {
                    (name, color, 1.0 - heat, mech.blade_ready(&rig.body) && !sim.world.needs_its_hand(PLAYER), tells)
                }
                // What is left before it is too hot to hold.
                Stance::Drawn => (name, color.mix(&Color::srgb(1.0, 0.16, 0.08), heat * heat), 1.0 - heat, true, false),
                Stance::Drawing | Stance::Stowing => (name, color, 1.0 - heat, false, false),
            }
        }
        // It takes the place of whatever that hand has.
        Spot::Arm(Slot::RightHand) if sim.world.has_great_shot() => {
            let full = sim.world.mission.as_ref().map_or(0.0, |mission| mission.shot.charge.to_num());
            ("GREAT CANNON", label(Weapon::Beam).2, full, sim.world.lined_up(), false)
        }
        Spot::Arm(slot) => {
            let (state, weapon) = (mech.weapons[slot.mount()], mech.loadout.weapon(slot));
            if weapon == Weapon::Bare {
                return None;
            }
            let own = &rig.weapons[slot.mount()];
            let (name, color) = match (weapon, sim.world.looks_like(PLAYER, weapon)) {
                (Weapon::Scatter, Weapon::Cannon) => ("BOLTS", label(Weapon::Cannon).2),
                _ => (named(weapon, slot, greatsword::steel(&rig)), label(weapon).2),
            };
            let up = || sim.world.drones.iter().filter(|drone| usize::from(drone.owner) == PLAYER).count();
            // White is for what fills up while its trigger is held.
            let (full, color) = match weapon {
                Weapon::Cannon => (loaded(state.wait, own.cannon_reload), color),
                Weapon::Missile => (loaded(state.wait, own.missile_reload), color),
                // White as it gathers.
                Weapon::Plasma if state.windup > 0 => (1.0 - share(seconds(state.windup), own.plasma_windup), Color::WHITE),
                Weapon::Plasma => (loaded(state.wait, own.plasma_reload), color),
                Weapon::Shell if state.windup > 0 => (1.0 - share(seconds(state.windup), own.shell_windup), Color::WHITE),
                Weapon::Shell => (loaded(state.wait, own.shell_reload), color),
                Weapon::Scatter if state.windup > 0 => (1.0 - share(seconds(state.windup), own.scatter_windup), Color::WHITE),
                Weapon::Scatter => (loaded(state.wait, own.scatter_reload), color),
                // What is left in the tubes.
                Weapon::Rocket if state.left > 0 => (share(f32::from(state.left), own.volley_count), Color::WHITE),
                Weapon::Rocket => (loaded(state.wait, own.volley_reload), color),
                Weapon::Mortar => (loaded(state.wait, own.mortar_reload), color),
                Weapon::Cluster | Weapon::Bomblet => (loaded(state.wait, own.cluster_reload), color),
                // No mount has it.
                Weapon::Spear => (1.0, color),
                // While it fires, what is left in the drum.
                Weapon::Rotary if state.left > 0 => (share(f32::from(state.left), own.rotary_rounds), color),
                Weapon::Rotary => (loaded(state.wait, own.rotary_reload), color),
                // How much longer they can fire before they are too hot, and then how long until they have cooled.
                Weapon::Downpour => match mech.pouring(&rig) {
                    Some(pouring) if pouring.vents => (1.0 - pouring.heat.to_num::<f32>(), Color::srgb(1.0, 0.3, 0.1)),
                    Some(pouring) => (1.0 - pouring.heat.to_num::<f32>(), color),
                    None => (0.0, color),
                },
                // What is in the magazine, or how far the next one is in.
                Weapon::Slug => match mech.magazine(&rig) {
                    Some(mech_sim::Magazine { changes: Some(changes), .. }) => (changes.to_num::<f32>(), color),
                    Some(magazine) => (share(f32::from(magazine.rounds), own.shell_count), color),
                    None => (0.0, color),
                },
                // It fills with white light, and then runs out as it burns.
                Weapon::Beam | Weapon::Rail if mech.beam.is_some() && state.windup > 0 => {
                    (sim.world.charge(PLAYER).map_or(0.0, |full| full.to_num::<f32>()), Color::WHITE)
                }
                // White while it is wound, and then it runs out.
                Weapon::Coil if mech.beam.is_some() => {
                    let full = sim.world.charge(PLAYER).map_or(0.0, |full| full.to_num::<f32>());
                    (full, if state.left > 0 { color } else { Color::WHITE })
                }
                Weapon::Coil => (loaded(state.wait, own.coil_vent), color),
                // White as the springs are drawn.
                Weapon::Hammer if state.windup > 0 => (mech.drawn(&rig).map_or(0.0, |drawn| drawn.to_num::<f32>()), Color::WHITE),
                Weapon::Hammer => (loaded(state.wait, own.hammer_reload), color),
                // White as it gathers, and then it runs out.
                Weapon::Sting if state.windup > 0 => (1.0 - share(seconds(state.windup), own.sting_windup), Color::WHITE),
                Weapon::Sting if state.left > 0 => (share(seconds(state.left), own.sting_time), color),
                Weapon::Sting => (loaded(state.wait, own.sting_reload), color),
                // White as it is drawn back, and then the cuts that are left.
                Weapon::Crescent if state.windup > 0 => (1.0 - share(seconds(state.windup), own.crescent_windup), Color::WHITE),
                Weapon::Crescent if state.left > 0 => (share(f32::from(state.left), own.crescent_cuts), color),
                Weapon::Crescent => (loaded(state.wait, own.crescent_reload), color),
                // White for as long as somebody is on the hook, and how long it still holds.
                Weapon::Harpoon if mech.line.is_some() => {
                    let age = mech.line.map_or(0, |line| line.age);
                    (1.0 - share(seconds(age), own.harpoon_hold), Color::WHITE)
                }
                Weapon::Harpoon => (loaded(state.wait, own.harpoon_reload), color),
                // White as it burns down.
                Weapon::Lure if let Some(lamp) = sim.world.lamp_of(PLAYER) => {
                    (1.0 - share(seconds(lamp.age), own.lure_burn), Color::WHITE)
                }
                Weapon::Lure => (loaded(state.wait, own.lure_reload), color),
                // White as the spines open. The left trigger only sends a few, and has them back sooner.
                Weapon::Quill if state.windup > 0 || state.left > 0 => {
                    (mech.bristling(&rig).map_or(0.0, |bristling| bristling.on.to_num::<f32>()), Color::WHITE)
                }
                Weapon::Quill if slot == Slot::LeftHand => (loaded(state.wait, own.quill_few_reload), color),
                Weapon::Quill => (loaded(state.wait, own.quill_reload), color),
                // White from when it is raised until it has struck.
                Weapon::Greatsword if state.windup > 0 || state.left > 0 => {
                    (share(seconds(state.windup), own.sword_windup), Color::WHITE)
                }
                Weapon::Greatsword => (loaded(state.wait, own.sword_reload), color),
                // White as it gathers, and then what is left in its tank.
                Weapon::Twin => {
                    let cells = mech.cells(&rig).map_or([1.0; 2], |cells| cells.map(|cell| cell.to_num::<f32>()));
                    let gathers = state.windup > 0 || mech.joins();
                    (cells[usize::from(slot == Slot::LeftHand)], if gathers { Color::WHITE } else { color })
                }
                // Some have another round in them, which is there sooner.
                Weapon::Rail => (loaded(state.wait, if state.left > 0 { own.rail_next } else { own.rail_reload }), color),
                Weapon::Arc => (loaded(state.wait, own.arc_reload), color),
                Weapon::Fan if state.left > 0 => (share(seconds(state.left), own.fan_burn), color),
                Weapon::Fan => (loaded(state.wait, own.fan_reload), color),
                // How many of them are still up.
                Weapon::Drone if up() > 0 => (share(up() as f32, own.drone_count), color),
                Weapon::Drone => (loaded(state.wait, own.drone_reload), color),
                // How much it has swallowed.
                Weapon::Ward if state.left > 0 => {
                    let store = mech.wards[usize::from(slot == Slot::LeftHand)].to_num::<f32>();
                    (share(store, own.ward_most).max(0.03), Color::WHITE)
                }
                Weapon::Ward => (loaded(state.wait, own.ward_reload), color),
                // What is left of it, white while it is up. Once broken it fills until it is back.
                Weapon::Guard if state.wait > 0 => (loaded(state.wait, own.guard_gone), BROKEN),
                Weapon::Guard => (mech.guard_left(own).to_num(), if mech.guarding().is_some() { Color::WHITE } else { color }),
                Weapon::Beam if mech.beam.is_some() => (share(seconds(state.left), own.beam_burn), color),
                Weapon::Beam => (loaded(state.wait, own.beam_vent), color),
                Weapon::Rifle if state.windup > 0 => (1.0 - share(seconds(state.windup), own.rifle_windup), Color::WHITE),
                Weapon::Rifle => (loaded(state.wait, own.rifle_reload), color),
                // White as it charges, and it says when no more goes in.
                Weapon::Swell if mech.beam.is_some() => {
                    (sim.world.charge(PLAYER).map_or(0.0, |left| left.to_num::<f32>()), color)
                }
                Weapon::Swell if state.left > 0 => (mech.swelling(&rig).map_or(0.0, |full| full.to_num::<f32>()), Color::WHITE),
                Weapon::Swell => (loaded(state.wait, own.swell_reload), color),
                // How far it has settled, and white once its gun is the better for it.
                Weapon::Brace if state.left > 0 => {
                    let firm = mech.steadied(&rig).to_num::<f32>();
                    (firm, if firm >= 1.0 { Color::WHITE } else { color })
                }
                Weapon::Brace => (1.0, color),
                // It is no gun, and has a place of its own.
                Weapon::Blade | Weapon::Bare => (0.0, color),
            };
            // The two ways that a great gun fires share its barrel.
            let ready = state.wait == 0 && state.left == 0 && mech.beam.is_none();
            // It says when to let go.
            let ready = ready || matches!(weapon, Weapon::Downpour | Weapon::Slug) && state.wait == 0;
            let ready = ready || weapon == Weapon::Rail && state.wait == 0 && mech.beam.is_none();
            let ready = ready || weapon == Weapon::Coil && mech.is_wound_up();
            let fills = weapon == Weapon::Hammer && state.windup > 0
                || matches!(weapon, Weapon::Swell | Weapon::Brace) && state.left > 0 && state.windup == 0;
            let ready = if fills { full >= 1.0 } else { ready };
            // A shield is of use once there is something to stop.
            let (ready, tells) = if weapon == Weapon::Guard {
                (state.wait == 0, state.left == 0 && is_shot_at(sim))
            } else {
                (ready, sim.world.in_reach(PLAYER, slot))
            };
            let name = if weapon == Weapon::Guard && state.wait > 0 { "SHIELD BROKEN" } else { name };
            (name, color, full, ready, tells)
        }
        Spot::Core => {
            let kind = mech.loadout.core()?;
            let color = Color::srgb(0.75, 0.7, 1.0);
            if mech.core.left > 0 {
                let whole = match kind {
                    CoreKind::Floodtide => rig.body.flood_time,
                    CoreKind::Broadside => rig.body.broadside_time,
                    CoreKind::Molt => rig.body.molt_time,
                };
                ("CORE", Color::WHITE, share(seconds(mech.core.left), whole), false, false)
            } else {
                ("CORE", color, mech.core.charge.to_num(), mech.core_ready(), mech.locked)
            }
        }
        Spot::Chest => {
            if !mech.loadout.has_chest_guns() {
                return None;
            }
            let guns = &rig.weapons[CHEST];
            // While they fire, what is left in the drums.
            let full = if mech.gates_open() {
                share(f32::from(mech.chest.left), guns.rotary_rounds)
            } else {
                loaded(mech.chest.wait, guns.rotary_reload)
            };
            ("CHEST", Color::srgb(1.0, 0.6, 0.3), full, mech.chest.wait == 0 && !mech.gates_open(), mech.locked)
        }
        Spot::Flares => {
            if !mech.loadout.has_flares() {
                return None;
            }
            let full = loaded(mech.flares.wait, rig.body.flare_reload);
            ("FLARES", Color::srgb(1.0, 0.85, 0.55), full, mech.flares.wait == 0, true)
        }
    };
    let able = mech.alive() && mech.stagger_ticks == 0;
    Some(Entry { name, key: key(spot, names), color, full: full.clamp(0.0, 1.0), ready, tells: tells && able })
}

/// Whether there is anything to say about this place yet: not while the mech is shut in a shell, where none of it works, and in a
/// first flight only once it comes to that.
fn is_known(sim: &Sim, spot: Spot) -> bool {
    let learned = |lesson: &Lesson| if spot == Spot::Blade { lesson.has_blade() } else { lesson.has_guns() };
    !sim.world.in_the_shell() && sim.lesson().is_none_or(learned)
}

/// Whether something is about to hit the player, or a gun glows for them.
fn is_shot_at(sim: &Sim) -> bool {
    /// Seconds before it does.
    const SOON: Fp = Fp::lit("0.8");
    let world = &sim.world;
    world.alarm(PLAYER).is_some()
        || world.projectiles.iter().any(|shot| world.on_course(shot, PLAYER).is_some_and(|after| after < SOON))
}

/// How long each weapon has been of use and not used, in seconds, and what is being said about it.
#[derive(Default, Debug)]
struct Forgotten {
    unused: [f32; SPOTS.len()],
    /// Which it is about, and seconds left of that.
    word: Option<(usize, f32)>,
    quiet: f32,
}

impl Forgotten {
    /// Another `seconds` have gone by. A word comes after `patience` seconds, or never if that is 0.
    fn pass(&mut self, entries: &[Option<Entry>; SPOTS.len()], seconds: f32, patience: f32) {
        for (unused, entry) in self.unused.iter_mut().zip(entries) {
            match entry {
                // What is not ready was used just now.
                Some(entry) if entry.ready && entry.key.is_some() => *unused += if entry.tells { seconds } else { 0.0 },
                _ => *unused = 0.0,
            }
        }
        self.quiet = (self.quiet - seconds).max(0.0);
        if let Some((which, left)) = self.word {
            // It has said enough as soon as the weapon is used.
            self.word = (self.unused[which] > 0.0 && left > seconds).then_some((which, left - seconds));
            if self.word.is_none() {
                self.unused[which] = 0.0;
                self.quiet = QUIET;
            }
        } else if patience > 0.0 && self.quiet == 0.0 {
            let longest = (0..SPOTS.len()).max_by(|a, b| self.unused[*a].total_cmp(&self.unused[*b]));
            self.word = longest.filter(|which| self.unused[*which] >= patience).map(|which| (which, STAYS));
        }
    }
}

#[derive(Component, Clone, Copy)]
enum Piece {
    /// A whole place in the row, by its number in [`SPOTS`], and what is in it.
    Column(usize),
    Key(usize),
    KeyWord(usize),
    /// In place of its key, if that is the left or the right button of a mouse: a mouse, and the buttons of that.
    Mouse(usize),
    Button(usize, &'static str),
    Name(usize),
    Frame(usize),
    Bar(usize),
    /// The word about a forgotten weapon.
    Word,
    WordKey,
    WordText,
}

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, build).add_systems(Update, show.after(words::decide).in_set(Draw::Hud));
}

fn build(mut commands: Commands) {
    let line = |bottom: f32, gap: f32| Node {
        position_type: PositionType::Absolute,
        bottom: px(bottom),
        width: percent(100),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        column_gap: px(gap),
        ..default()
    };
    // Each hand on its side of the bars, with the mouse at the outer end.
    commands.spawn(line(hud::FOOT, hud::WIDE + 2.0 * GAP)).with_children(|row| {
        for at in 0..HANDS {
            let (flex_direction, align_items) =
                if at == 0 { (FlexDirection::Row, AlignItems::Start) } else { (FlexDirection::RowReverse, AlignItems::End) };
            let whole = Node {
                width: px(WIDE[0] + MOUSE.x + 12.0),
                height: px(hud::TALL),
                flex_direction,
                align_items: AlignItems::End,
                column_gap: px(12),
                ..default()
            };
            // It keeps its place even with nothing in it, so that the bars stay in the middle.
            row.spawn((Piece::Column(at), whole, Visibility::Hidden)).with_children(|whole| {
                mouse(whole, at);
                chip(whole, Piece::Key(at), Piece::KeyWord(at), 17.0);
                let column = Node { flex_direction: FlexDirection::Column, align_items, row_gap: px(4), ..default() };
                whole.spawn(column).with_children(|column| {
                    column.spawn((Piece::Name(at), Text::default(), small(17.0), TextColor(PALE), TextLayout::no_wrap()));
                    bar(column, at, Vec2::new(WIDE[0], 9.0));
                });
            });
        }
    });
    commands.spawn(line(hud::FOOT + hud::TALL + 14.0, 18.0)).with_children(|row| {
        for at in HANDS..SPOTS.len() {
            let column = Node {
                display: Display::None,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(4),
                ..default()
            };
            row.spawn((Piece::Column(at), column)).with_children(|column| {
                column.spawn(Node { column_gap: px(7), align_items: AlignItems::Center, ..default() }).with_children(|top| {
                    chip(top, Piece::Key(at), Piece::KeyWord(at), 12.0);
                    top.spawn((Piece::Name(at), Text::default(), small(13.0), TextColor(PALE), TextLayout::no_wrap()));
                });
                bar(column, at, Vec2::new(WIDE[1], 5.0));
            });
        }
    });
    // In a line of its own, because that is what gets put away with everything else, whatever this one does.
    let word = Node { display: Display::None, column_gap: px(9), align_items: AlignItems::Center, ..default() };
    commands.spawn(line(hud::FOOT + hud::TALL + 45.0, 0.0)).with_children(|row| {
        row.spawn((Piece::Word, word)).with_children(|word| {
            chip(word, Piece::WordKey, Piece::WordKey, 17.0);
            word.spawn((Piece::WordText, Text::default(), small(17.0), TextColor(PALE)));
        });
    });
}

/// A key as it is on a keyboard, with its name on it.
fn chip(into: &mut ChildSpawnerCommands, key: Piece, name: Piece, size: f32) {
    let node = Node {
        min_width: px(size * 1.7),
        padding: UiRect::axes(px(size * 0.4), px(0)),
        border: UiRect::all(px(1.5)),
        justify_content: JustifyContent::Center,
        flex_shrink: 0.0,
        ..default()
    };
    let word = (name, Text::default(), small(size).0, TextColor(PALE), TextLayout::no_wrap());
    into.spawn((key, node, BackgroundColor(BEHIND), BorderColor::all(PALE))).with_child(word);
}

/// A mouse with its two buttons, one of which lights up.
fn mouse(into: &mut ChildSpawnerCommands, at: usize) {
    let body = Node {
        display: Display::None,
        width: px(MOUSE.x),
        height: px(MOUSE.y),
        padding: UiRect::all(px(1.5)),
        border: UiRect::all(px(1.5)),
        border_radius: BorderRadius::all(px(MOUSE.x / 2.0)),
        justify_content: JustifyContent::SpaceBetween,
        flex_shrink: 0.0,
        ..default()
    };
    into.spawn((Piece::Mouse(at), body, BackgroundColor(BEHIND), BorderColor::all(PALE))).with_children(|body| {
        for key in MOUSE_KEYS {
            let mut round = BorderRadius::all(px(2));
            *if key == MOUSE_KEYS[0] { &mut round.top_left } else { &mut round.top_right } = px(BUTTON.x).into();
            let button = Node { width: px(BUTTON.x), height: px(BUTTON.y), border_radius: round, ..default() };
            body.spawn((Piece::Button(at, key), button, BackgroundColor(Color::NONE)));
        }
    });
}

/// How near it is to ready, or how much is left.
fn bar(into: &mut ChildSpawnerCommands, at: usize, size: Vec2) {
    let frame = Node { width: px(size.x), height: px(size.y), ..default() };
    let fill = Node { width: percent(0), height: percent(100), ..default() };
    into.spawn((Piece::Frame(at), frame, BackgroundColor(BEHIND))).with_child((Piece::Bar(at), fill, BackgroundColor(PALE)));
}

/// What [`Bindings::label`] calls the two buttons that are drawn and not written.
const MOUSE_KEYS: [&str; 2] = ["L-CLICK", "R-CLICK"];

fn show(
    time: Res<Time>,
    sim: Res<Sim>,
    controls: Res<Controls>,
    bindings: Res<Bindings>,
    (view, words): (Res<ViewTuning>, Res<Words>),
    mut pieces: Query<(
        &Piece,
        Option<&mut Node>,
        Option<&mut Text>,
        Option<&mut TextColor>,
        Option<&mut BackgroundColor>,
        Option<&mut BorderColor>,
        &mut Visibility,
    )>,
    mut forgotten: Local<Forgotten>,
    mut flash: Local<[f32; SPOTS.len()]>,
    mut before: Local<[bool; SPOTS.len()]>,
) {
    let entries = SPOTS.map(|spot| entry(&sim, spot, controls.names(&bindings)).filter(|_| is_known(&sim, spot)));
    let seconds = time.delta_secs();
    for (at, entry) in entries.iter().enumerate() {
        let ready = entry.is_some_and(|entry| entry.ready);
        flash[at] = if ready && !before[at] { FLASH } else { (flash[at] - seconds).max(0.0) };
        before[at] = ready;
    }
    let over = sim.world.mission.as_ref().is_some_and(|mission| mission.outcome.is_some());
    if sim.world.tick == 0 || sim.alone() || !sim.player().alive() || over || sim.stage.has_the_screen() {
        *forgotten = default();
    }
    // One thing at a time: a reprisal that waits to be let go is worth more than any of these, and so is a warning.
    let patience = if sim.player().nerve_ready() || !words.quiet() { 0.0 } else { view.weapon_hints };
    forgotten.pass(&entries, seconds, patience);
    let word = forgotten.word.and_then(|(at, _)| entries[at]);
    for (piece, node, text, ink, fill, edge, mut visibility) in &mut pieces {
        let of = |at: usize| (entries[at], flash[at] / FLASH, forgotten.word.is_some_and(|(which, _)| which == at));
        let (entry, flash, forgotten) = match *piece {
            Piece::Column(at) | Piece::Key(at) | Piece::KeyWord(at) | Piece::Mouse(at) | Piece::Button(at, _) => of(at),
            Piece::Name(at) | Piece::Frame(at) | Piece::Bar(at) => of(at),
            Piece::Word | Piece::WordKey | Piece::WordText => (word, 0.0, false),
        };
        let shown = |node: Option<Mut<Node>>, on: bool| {
            let display = if on { Display::Flex } else { Display::None };
            if let Some(mut node) = node.filter(|node| node.display != display) {
                node.display = display;
            }
        };
        // What stands beside the bars keeps its room.
        if let Piece::Column(at) = *piece
            && at < HANDS
        {
            visibility.set_if_neq(if entry.is_some() { Visibility::Inherited } else { Visibility::Hidden });
            continue;
        }
        let Some(entry) = entry else {
            if matches!(piece, Piece::Column(_) | Piece::Word) {
                shown(node, false);
            }
            continue;
        };
        let lit = entry.ready && entry.tells;
        // A slow beat, for what waits to be used.
        let beat = if forgotten { 0.5 + 0.5 * (time.elapsed_secs() * 9.0).sin() } else { 0.0 };
        let bright = entry.color.mix(&Color::WHITE, flash.max(beat * 0.6));
        let paint = |fill: Option<Mut<BackgroundColor>>, color: Color| {
            if let Some(mut fill) = fill {
                fill.set_if_neq(BackgroundColor(color));
            }
        };
        let write = |text: Option<Mut<Text>>, words: &str| {
            if let Some(mut text) = text.filter(|text| text.0 != words) {
                text.0 = words.into();
            }
        };
        let color = |ink: Option<Mut<TextColor>>, color: Color| {
            if let Some(mut ink) = ink {
                ink.set_if_neq(TextColor(color));
            }
        };
        let drawn = |at: usize| at < HANDS && entry.key.is_some_and(|key| MOUSE_KEYS.contains(&key));
        match *piece {
            Piece::Column(_) | Piece::Word => shown(node, true),
            Piece::Mouse(at) => {
                shown(node, drawn(at));
                if let Some(mut edge) = edge {
                    edge.set_if_neq(BorderColor::all(PALE.with_alpha(if entry.ready { 0.9 } else { 0.45 })));
                }
            }
            Piece::Button(_, key) => {
                let paint_of = |ready| if ready { bright } else { PALE.with_alpha(0.3) };
                paint(fill, if Some(key) == entry.key { paint_of(entry.ready) } else { PALE.with_alpha(0.1) });
            }
            Piece::Key(at) => {
                shown(node, entry.key.is_some() && !drawn(at));
                paint(fill, if lit { bright } else { BEHIND });
                if let Some(mut edge) = edge {
                    edge.set_if_neq(BorderColor::all(if entry.ready { bright } else { PALE.with_alpha(0.35) }));
                }
            }
            Piece::KeyWord(_) => {
                write(text, entry.key.unwrap_or_default());
                color(ink, if lit { DARK } else { PALE.with_alpha(if entry.ready { 0.95 } else { 0.7 }) });
            }
            Piece::Name(_) => {
                write(text, entry.name);
                color(ink, if lit { Color::WHITE } else { PALE.with_alpha(if entry.ready { 0.9 } else { 0.7 }) });
            }
            Piece::Frame(_) => paint(fill, if lit { bright.with_alpha(0.55) } else { BEHIND }),
            Piece::Bar(_) => {
                if let Some(mut node) = node {
                    node.width = percent(entry.full * 100.0);
                }
                paint(fill, if entry.ready { bright } else { entry.color.with_alpha(0.45) });
            }
            Piece::WordKey => {
                write(text, entry.key.unwrap_or_default());
                paint(fill, entry.color);
            }
            Piece::WordText => write(text, &format!("{} READY", entry.name)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::design::Design;
    use crate::sim::Fight;
    use mech_sim::{Buttons, Input};
    use std::sync::LazyLock;

    static AS_NEW: LazyLock<Bindings> = LazyLock::new(Bindings::default);

    /// The keys as they are in a new game.
    fn keys() -> Names<'static> {
        Names::Keys(&AS_NEW)
    }

    fn facing(design: &str) -> Sim {
        let own = Design::find(design).unwrap().loadout;
        let mut sim = Sim::new(default(), Fight::Duel, default(), &[own, default()]);
        sim.world.tuning.bot_fights = Fp::ZERO;
        sim.world.mechs[1].position = sim.world.mechs[0].position - mech_sim::Vec3Fp::ints(0, 0, 150);
        sim
    }

    fn hold(sim: &mut Sim, buttons: Buttons, ticks: u32) {
        for _ in 0..ticks {
            sim.world.step(&[Input { buttons, ..default() }, Input::default()]);
        }
    }

    #[test]
    fn a_weapon_is_ready_then_it_would_tell_and_once_fired_it_loads() {
        let mut sim = facing("standard");
        let left = |sim: &Sim| entry(sim, Spot::Arm(Slot::LeftHand), keys()).unwrap();
        assert!(left(&sim).ready && !left(&sim).tells, "nothing is locked yet");
        hold(&mut sim, Buttons::default(), 60);
        assert!(sim.player().locked && left(&sim).ready && left(&sim).tells);
        assert_eq!((left(&sim).name, left(&sim).key), ("PLASMA", Some("R-CLICK")));
        hold(&mut sim, Buttons::LEFT_HAND, 1);
        assert!(!left(&sim).ready && left(&sim).full < 0.1);
        hold(&mut sim, Buttons::default(), 90);
        assert!((0.3..0.8).contains(&left(&sim).full));
        assert!([Spot::Core, Spot::Chest, Spot::Flares].iter().all(|spot| entry(&sim, *spot, keys()).is_none()));
    }

    #[test]
    fn whatever_is_in_a_place_has_its_own_name_there() {
        for slot in Slot::MOUNTS {
            for item in slot.choices() {
                let mut own = mech_sim::Loadout::default();
                own.set(slot, item.id).unwrap();
                let sim = Sim::new(default(), Fight::Duel, default(), &[own, default()]);
                let steel = match item.id {
                    "misericords" => Steel::Knives,
                    "precedence" => Steel::Lance,
                    _ => Steel::Sword,
                };
                for slot in Slot::MOUNTS {
                    if sim.player().loadout.weapon(slot) == Weapon::Bare {
                        assert!(entry(&sim, Spot::Arm(slot), keys()).is_none(), "{} is no weapon", item.id);
                        continue;
                    }
                    let name = named(sim.player().loadout.weapon(slot), slot, steel);
                    assert_eq!(entry(&sim, Spot::Arm(slot), keys()).unwrap().name, name, "{}: {slot:?}", item.id);
                }
                // A weapon for both hands is another one in each.
                if let (Some(right), Some(left)) = (item.fires, item.also_fires) {
                    let names = [Slot::RightHand, Slot::LeftHand].map(|slot| entry(&sim, Spot::Arm(slot), keys()).unwrap().name);
                    let expected = [named(right, Slot::RightHand, steel), named(left, Slot::LeftHand, steel)];
                    assert_eq!(names, expected, "{}", item.id);
                }
            }
        }
    }

    #[test]
    fn every_design_has_a_full_row_and_every_button_its_key() {
        for (design, spots) in [("gatekeeper", vec![Spot::Chest]), ("undertow", vec![Spot::Core]), ("standard", vec![])] {
            let sim = facing(design);
            for spot in SPOTS.into_iter().take(3).chain(spots) {
                let [keys, pad] = [keys(), Names::Pad(default())].map(|keys| entry(&sim, spot, keys).unwrap());
                assert!(keys.key.is_some() && pad.key.is_some() && keys.key != pad.key, "{design}: {spot:?}");
            }
        }
    }

    #[test]
    fn the_blade_takes_the_place_of_the_guns() {
        let mut sim = facing("standard");
        let names = |sim: &Sim| SPOTS.map(|spot| entry(sim, spot, keys()).map_or("", |entry| entry.name));
        assert_eq!(names(&sim)[..4], ["CANNON", "PLASMA", "MISSILES", "FIREBRAND"]);
        hold(&mut sim, Buttons::BLADE, 1);
        hold(&mut sim, Buttons::default(), 60);
        assert_eq!(names(&sim)[..4], ["LUNGE", "SWEEP", "", "FIREBRAND"]);
        assert!(entry(&sim, Spot::Arm(Slot::RightHand), keys()).unwrap().ready);
        let both = [keys(), Names::Pad(default())];
        assert_eq!(both.map(|names| entry(&sim, SPOTS[1], names).unwrap().key), [Some("R-CLICK"), Some("LB")]);
        assert!(entry(&sim, Spot::Blade, keys()).unwrap().full < 1.0, "it heats up");
    }

    #[test]
    fn a_ready_made_mech_has_its_two_buttons_and_its_blade_and_nothing_else() {
        for (design, left) in [("seawall", "SHIELD"), ("carapace", "SHIELD"), ("cloudburst", "MISSILES"), ("marlin", "BRACE")] {
            let sim = facing(design);
            let row = SPOTS.map(|spot| entry(&sim, spot, keys()).map_or("", |entry| entry.name));
            assert_eq!(row[1..], [left, "", "FIREBRAND", "", "", ""], "{design}");
            assert!(!row[0].is_empty(), "{design}");
        }
    }

    #[test]
    fn a_shield_calls_for_its_button_once_something_comes_and_says_when_it_is_gone() {
        let mut sim = facing("seawall");
        let shield = |sim: &Sim| entry(sim, Spot::Arm(Slot::LeftHand), keys()).unwrap();
        hold(&mut sim, Buttons::default(), 60);
        assert!(sim.player().locked && shield(&sim).ready && !shield(&sim).tells, "nobody shoots");
        let mut called = false;
        for tick in 0..240 {
            let theirs = Input { buttons: if tick < 5 { Buttons::RIGHT_HAND } else { default() }, yaw: 0x8000, ..default() };
            sim.world.step(&[Input::default(), theirs]);
            called |= shield(&sim).tells;
        }
        assert!(called, "a shot was on its way");
        hold(&mut sim, Buttons::LEFT_HAND, 5);
        assert!(shield(&sim).ready && !shield(&sim).tells && shield(&sim).color == Color::WHITE, "it is up");
        sim.world.mechs[PLAYER].weapons[Slot::LeftHand.mount()].wait = 100;
        assert!(!shield(&sim).ready && shield(&sim).name == "SHIELD BROKEN" && shield(&sim).full < 1.0);
    }

    #[test]
    fn a_duel_of_blades_shows_the_guard() {
        let fight = Fight::Mission(mech_sim::MissionKind::Flashover);
        let mut sim = Sim::new(default(), fight, default(), &[default(); 2]);
        let row = |sim: &Sim| SPOTS.map(|spot| entry(sim, spot, keys()).map_or("", |entry| entry.name));
        assert_eq!(row(&sim), ["LUNGE", "SWEEP", "", "GUARD", "", "", ""]);
        sim.world.mechs[PLAYER].blade.heat = Fp::lit("0.75");
        assert_eq!(entry(&sim, Spot::Blade, keys()).unwrap().full, 0.25);
    }

    #[test]
    fn a_parry_that_is_held_shows_how_much_of_the_block_is_left() {
        let tuning = mech_sim::Tuning::default().with_strikes(mech_sim::Strikes::Parry);
        let mut sim = Sim::new(default(), Fight::Duel, tuning, &[default(); 2]).with_only_sabers(true);
        let left = |sim: &Sim| entry(sim, Spot::Arm(Slot::LeftHand), keys()).map(|entry| (entry.name, entry.full)).unwrap();
        hold(&mut sim, Buttons::default(), 5);
        assert_eq!(left(&sim).0, "PARRY");
        hold(&mut sim, Buttons::SHOULDERS, 120);
        let (name, full) = left(&sim);
        assert!(name == "BLOCK" && full > 0.7 && full < 1.0, "{name} {full}");
        hold(&mut sim, Buttons::default(), 5);
        assert_eq!(left(&sim).0, "PARRY");
    }

    #[test]
    fn a_duel_of_nothing_but_blades_shows_no_gun_and_no_core() {
        for (strikes, right, guard) in [(mech_sim::Strikes::Parry, "PARRY", ""), (mech_sim::Strikes::Quick, "SWEEP", "GUARD")] {
            for design in crate::design::built_in() {
                let tuning = mech_sim::Tuning::default().with_strikes(strikes);
                let sim = Sim::new(default(), Fight::Duel, tuning, &[design.loadout; 2]).with_only_sabers(true);
                let row = SPOTS.map(|spot| entry(&sim, spot, keys()).map_or("", |entry| entry.name));
                assert_eq!(row, ["LUNGE", right, "", guard, "", "", ""], "{}", design.name);
            }
        }
    }

    #[test]
    fn a_word_comes_for_what_is_of_use_and_unused_and_goes_once_it_is_used() {
        let entry = |ready, tells| Some(Entry { name: "MISSILES", key: Some("Q"), color: Color::WHITE, full: 1.0, ready, tells });
        let row = |missiles: Option<Entry>| [entry(false, true), entry(false, true), missiles, None, None, None, None];
        let run = |forgotten: &mut Forgotten, missiles, seconds: u32, patience: f32| {
            (0..seconds * 10).for_each(|_| forgotten.pass(&row(missiles), 0.1, patience));
            forgotten.word.map(|(which, _)| which)
        };
        let mut forgotten = Forgotten::default();
        assert_eq!(run(&mut forgotten, entry(true, false), 60, 8.0), None, "nothing to shoot at");
        assert_eq!(run(&mut forgotten, entry(true, true), 7, 8.0), None);
        assert_eq!(run(&mut forgotten, entry(true, true), 2, 8.0), Some(2));
        assert_eq!(run(&mut forgotten, entry(false, true), 1, 8.0), None, "it was fired");
        assert_eq!(run(&mut forgotten, entry(true, true), 10, 8.0), None, "quiet for a while");
        assert_eq!(run(&mut forgotten, entry(true, true), 5, 8.0), Some(2));
        assert_eq!(run(&mut forgotten, entry(true, true), 5, 8.0), None, "it doesn't stay for ever");
        assert_eq!(run(&mut Forgotten::default(), entry(true, true), 60, 0.0), None, "turned off");
    }
}
