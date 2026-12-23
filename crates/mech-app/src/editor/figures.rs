//! What a choice in the editor changes, in numbers a player can use: each one for the mech as it
//! is and as it would be, and which way is better.

use mech_sim::{CHEST, CoreKind, Fp, Loadout, Rig, Slot, TICKS_PER_SECOND, Tuning, Weapon};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Better {
    More,
    Less,
    /// Good for some things and bad for others.
    Depends,
}

#[derive(Clone, Copy, Debug)]
pub struct Figure {
    pub name: &'static str,
    pub unit: &'static str,
    /// Digits after the point.
    pub digits: usize,
    pub better: Better,
    pub now: f32,
    pub then: f32,
    /// The most that any choice makes of it, for the length of a full bar.
    pub top: f32,
}

impl Figure {
    /// How far it moves, as it would be written. Nothing if that is no difference anybody could see.
    pub fn change(&self) -> Option<String> {
        let (now, then) = (self.words(self.now), self.words(self.then));
        (now != then).then(|| {
            // Of the numbers as they are written, so that it always adds up.
            let round = |value: f32| (value * 10f32.powi(self.digits as i32)).round() / 10f32.powi(self.digits as i32);
            let by = round(self.then) - round(self.now);
            format!("{}{}", if by > 0.0 { "+" } else { "-" }, number(by.abs(), self.digits))
        })
    }

    pub fn words(&self, value: f32) -> String {
        number(value, self.digits)
    }

    /// Whether the change is a gain. Nothing if it is neither.
    pub fn gain(&self) -> Option<bool> {
        match self.better {
            Better::More => Some(self.then > self.now),
            Better::Less => Some(self.then < self.now),
            Better::Depends => None,
        }
    }
}

/// `7564` as `7,564`.
fn number(value: f32, digits: usize) -> String {
    let text = format!("{value:.digits$}");
    let whole = text.find('.').unwrap_or(text.len());
    if whole > 3 { format!("{},{}", &text[..whole - 3], &text[whole - 3..]) } else { text }
}

type Kind = (&'static str, &'static str, usize, Better);

const BODY: &[(Kind, fn(&Rig, &Loadout) -> f32)] = &[
    (("Weight", "t", 0, Better::Depends), |rig, _| rig.weight.to_num()),
    (("Armor", "AP", 0, Better::More), |rig, _| rig.body.armor_max.to_num()),
    (("Staggers after", "", 0, Better::More), |rig, _| rig.body.stagger_limit.to_num()),
    (("Firepower, all weapons", "/s", 0, Better::More), |rig, loadout| {
        let held: f32 = Slot::MOUNTS.iter().map(|slot| Volley::of(rig, loadout, *slot).each_second()).sum();
        held + Volley::of_chest(rig, loadout).map_or(0.0, |volley| volley.each_second())
    }),
    (("Chest guns, all hits", "AP", 0, Better::More), |rig, loadout| {
        Volley::of_chest(rig, loadout).map_or(0.0, |volley| volley.shots * volley.damage)
    }),
    (("Boost speed", "m/s", 0, Better::More), |rig, _| rig.body.boost_speed.to_num()),
    (("Boost push", "m/s2", 0, Better::More), |rig, _| rig.body.boost_accel.to_num()),
    (("Dash, first burst", "m/s", 0, Better::More), |rig, _| rig.body.quick_speed.to_num()),
    (("Dash again in", "s", 2, Better::Less), |rig, _| rig.body.quick_cooldown.to_num()),
    (("Dash energy", "", 0, Better::Less), |rig, _| rig.body.quick_cost.to_num()),
    (("Dash held, speed", "m/s", 0, Better::More), |rig, _| rig.body.dash_speed.to_num()),
    (("Dash held, turns", "deg/s", 0, Better::More), |rig, _| rig.body.dash_turn.to_num()),
    (("Dash held, energy", "/s", 0, Better::Less), |rig, _| rig.body.dash_drain.to_num()),
    (("Afterburner speed", "m/s", 0, Better::More), |rig, _| rig.body.burn_speed.to_num()),
    (("Afterburner lasts", "s", 2, Better::More), |rig, _| rig.body.burn_time.to_num()),
    (("Afterburner charges in", "s", 2, Better::Less), |rig, _| rig.body.burn_charge_time.to_num()),
    (("Walk speed", "m/s", 0, Better::More), |rig, _| rig.body.walk_speed.to_num()),
    (("Jump", "m/s", 0, Better::More), |rig, _| rig.body.jump_speed.to_num()),
    (("Climb speed", "m/s", 0, Better::More), |rig, _| rig.body.climb_speed.to_num()),
    (("Turn", "deg/s", 0, Better::More), |rig, _| rig.body.turn_speed.to_num()),
    (("Energy", "", 0, Better::More), |rig, _| rig.body.energy_max.to_num()),
    (("Energy back, standing", "/s", 0, Better::More), |rig, _| rig.body.regen_ground.to_num()),
    (("Energy back, airborne", "/s", 0, Better::More), |rig, _| rig.body.regen_air.to_num()),
    (("Lock range", "m", 0, Better::More), |rig, _| rig.body.lock_range.to_num()),
    (("Locks in", "s", 2, Better::Less), |rig, _| rig.body.lock_time.to_num()),
    (("Lock cone", "deg", 0, Better::More), |rig, _| rig.body.lock_cone.to_num()),
    (("Back up from a landing", "s", 2, Better::Less), |rig, _| rig.body.landing_time.to_num()),
    (
        ("Missiles drawn off", "%", 0, Better::More),
        |rig, loadout| {
            if loadout.has_flares() { rig.body.flare_fools.to_num() } else { 0.0 }
        },
    ),
    (("Decoy lamp burns for", "s", 1, Better::More), |rig, loadout| {
        let lamp = Slot::MOUNTS.into_iter().find(|slot| loadout.weapon(*slot) == Weapon::Lure);
        lamp.map_or(0.0, |slot| rig.weapons[slot.mount()].lure_burn.to_num())
    }),
    (("Core: full energy for", "s", 1, Better::More), |rig, loadout| core(loadout, CoreKind::Floodtide, rig.body.flood_time)),
    (("Core: every weapon at once for", "s", 2, Better::More), |rig, loadout| {
        core(loadout, CoreKind::Broadside, rig.body.broadside_time)
    }),
    (("Core: blast of armor", "AP", 0, Better::More), |rig, loadout| core(loadout, CoreKind::Molt, rig.body.molt_damage)),
    (("Core: weight thrown off", "t", 0, Better::More), |rig, loadout| core(loadout, CoreKind::Molt, rig.body.molt_weight)),
];

/// A number that only means something with one of the cores.
fn core(loadout: &Loadout, kind: CoreKind, value: Fp) -> f32 {
    if loadout.core() == Some(kind) { value.to_num() } else { 0.0 }
}

const WEAPON: &[(Kind, fn(&Volley) -> f32)] = &[
    (("Damage, all hits", "AP", 0, Better::More), |volley| volley.shots * volley.damage),
    (("Shots", "", 0, Better::Depends), |volley| volley.shots),
    (("Damage over time", "/s", 0, Better::More), Volley::each_second),
    (("Toward a stagger", "", 0, Better::More), |volley| volley.shots * volley.impact),
    (("Loads in", "s", 2, Better::Less), |volley| volley.reload),
    ((SPEED, "m/s", 0, Better::More), |volley| volley.speed),
    (("Fires after", "s", 2, Better::Less), |volley| volley.windup),
    (("Kick", "m/s", 1, Better::Less), |volley| volley.recoil),
];

/// A beam has none: it is there at once.
const SPEED: &str = "Speed of a shot";

/// What one pull of a trigger does.
struct Volley {
    shots: f32,
    damage: f32,
    impact: f32,
    /// From this pull to the next one.
    reload: f32,
    speed: f32,
    windup: f32,
    /// From each shot.
    recoil: f32,
}

impl Volley {
    fn of(rig: &Rig, loadout: &Loadout, slot: Slot) -> Self {
        Self::from(&rig.weapons[slot.mount()], loadout.weapon(slot))
    }

    /// Of the guns in the torso, if it has any.
    fn of_chest(rig: &Rig, loadout: &Loadout) -> Option<Self> {
        loadout.has_chest_guns().then(|| Self::from(&rig.weapons[CHEST], Weapon::Rotary))
    }

    /// What a weapon with these numbers does.
    fn from(own: &Tuning, weapon: Weapon) -> Self {
        // The simulation fires whole shots only.
        let whole = |count: Fp| count.to_num::<i32>() as f32;
        let (shots, damage, impact, reload, speed, windup, recoil) = match weapon {
            Weapon::Cannon => (
                1.0,
                own.cannon_damage,
                own.cannon_impact,
                own.cannon_reload,
                own.cannon_speed,
                own.cannon_windup,
                own.cannon_recoil,
            ),
            Weapon::Missile => (
                whole(own.missile_count),
                own.missile_damage,
                own.missile_impact,
                own.missile_reload,
                own.missile_speed,
                Fp::ZERO,
                Fp::ZERO,
            ),
            Weapon::Plasma => (
                whole(own.plasma_waves) * whole(own.plasma_orbs),
                own.plasma_damage,
                own.plasma_impact,
                own.plasma_reload,
                own.plasma_speed,
                Fp::ZERO,
                Fp::ZERO,
            ),
            Weapon::Rotary => (
                whole(own.rotary_rounds),
                own.rotary_damage,
                own.rotary_impact,
                own.rotary_reload,
                own.rotary_speed,
                own.rotary_windup,
                own.rotary_recoil,
            ),
            Weapon::Shell => (
                whole(own.shell_count),
                own.shell_damage,
                own.shell_impact,
                own.shell_reload,
                own.shell_speed,
                Fp::ZERO,
                own.shell_recoil,
            ),
            Weapon::Scatter => (
                whole(own.scatter_slugs),
                own.scatter_damage,
                own.scatter_impact,
                own.scatter_reload,
                own.scatter_speed,
                Fp::ZERO,
                own.scatter_recoil,
            ),
            Weapon::Rocket => (
                whole(own.volley_count),
                own.volley_damage,
                own.volley_impact,
                own.volley_reload,
                own.volley_speed,
                Fp::ZERO,
                Fp::ZERO,
            ),
            // They come from above, so their speed says nothing.
            Weapon::Mortar => (
                whole(own.mortar_count),
                own.mortar_damage,
                own.mortar_impact,
                own.mortar_reload,
                Fp::ZERO,
                own.mortar_fall,
                Fp::ZERO,
            ),
            Weapon::Cluster | Weapon::Bomblet => (
                whole(own.cluster_count),
                own.cluster_damage,
                own.cluster_impact,
                own.cluster_reload,
                own.cluster_speed,
                Fp::ZERO,
                own.cluster_recoil,
            ),
            Weapon::Rail => (
                1.0,
                own.rail_damage,
                own.rail_impact,
                own.rail_charge + own.rail_reload,
                Fp::ZERO,
                own.rail_charge,
                own.rail_recoil,
            ),
            // Just the first it leaps to.
            Weapon::Arc => (1.0, own.arc_damage, own.arc_impact, own.arc_reload, Fp::ZERO, own.arc_windup, Fp::ZERO),
            // What one of its beams does that stays on a mech from first to last.
            Weapon::Fan => {
                let bites = own.fan_burn * TICKS_PER_SECOND / i32::from(mech_sim::BITE);
                let (damage, impact) = (own.fan_damage * bites, own.fan_impact * bites);
                (whole(own.fan_beams), damage, impact, own.fan_reload, Fp::ZERO, own.fan_windup, Fp::ZERO)
            }
            // What one drone does if it lives as long as it can and never misses.
            Weapon::Drone => {
                let damage = own.drone_life / own.drone_fire / own.drone_count.max(Fp::ONE);
                (
                    whole(own.drone_count),
                    own.drone_damage * damage,
                    own.drone_impact * damage,
                    own.drone_reload,
                    own.drone_bolt,
                    Fp::ZERO,
                    Fp::ZERO,
                )
            }
            // The most it can throw back. It goes when the trigger is let go.
            Weapon::Ward => (
                1.0,
                own.ward_least + own.ward_most,
                own.ward_impact + own.ward_most / 10,
                own.ward_reload,
                own.ward_speed,
                Fp::ZERO,
                own.ward_recoil,
            ),
            // Wound up all the way.
            Weapon::Coil => (
                (own.coil_burn.to_num::<f32>() * TICKS_PER_SECOND as f32 / f32::from(mech_sim::BITE)).ceil(),
                own.coil_damage,
                own.coil_impact,
                own.coil_wind + own.coil_fuse + own.coil_burn + own.coil_vent,
                Fp::ZERO,
                own.coil_wind,
                Fp::ZERO,
            ),
            // Drawn all the way, from right in front of whoever gets it.
            Weapon::Hammer => (
                1.0,
                own.hammer_damage,
                own.hammer_impact,
                own.hammer_draw + own.hammer_leap + own.hammer_reload,
                Fp::ZERO,
                own.hammer_draw,
                Fp::ZERO,
            ),
            // All of it, for one that stays there from first to last.
            Weapon::Sting => (
                (own.sting_time.to_num::<f32>() / own.sting_gap.to_num::<f32>()).round(),
                own.sting_damage,
                own.sting_impact,
                own.sting_windup + own.sting_time + own.sting_reload,
                Fp::ZERO,
                own.sting_windup,
                Fp::ZERO,
            ),
            // The last one is two at once.
            Weapon::Crescent => (
                whole(own.crescent_cuts) + 1.0,
                own.crescent_damage,
                own.crescent_impact,
                own.crescent_windup + own.crescent_gap * (own.crescent_cuts.to_num::<i32>() - 1) + own.crescent_reload,
                own.crescent_speed,
                own.crescent_windup,
                Fp::ZERO,
            ),
            // In and out again, for somebody who was hauled in all the way.
            Weapon::Harpoon => (
                1.0,
                own.harpoon_damage + own.harpoon_tear,
                own.harpoon_impact * 2,
                own.harpoon_reload,
                own.harpoon_speed,
                own.harpoon_windup,
                own.harpoon_recoil,
            ),
            // Right beside it as it bursts.
            Weapon::Lure => (1.0, own.lure_damage, own.lure_impact, own.lure_reload, Fp::ZERO, Fp::ZERO, Fp::ZERO),
            // Nobody carries it: every mech has it in it.
            Weapon::Spear => (
                whole(own.reprisal_spears),
                own.reprisal_damage,
                own.reprisal_impact,
                Fp::ZERO,
                own.reprisal_speed,
                own.reprisal_windup,
                Fp::ZERO,
            ),
            // Nobody carries it as a gun: it is in every mech.
            Weapon::Blade => (1.0, own.lunge_damage, own.lunge_impact, own.lunge_wait, Fp::ZERO, Fp::ZERO, Fp::ZERO),
            // All of it on one mech, and each bite counted as a shot. It is there at once.
            Weapon::Beam => (
                (own.beam_burn.to_num::<f32>() * TICKS_PER_SECOND as f32 / f32::from(mech_sim::BITE)).round(),
                own.beam_damage,
                own.beam_impact,
                own.beam_charge + own.beam_burn + own.beam_vent,
                Fp::ZERO,
                own.beam_charge,
                Fp::ZERO,
            ),
        };
        Self {
            shots,
            damage: damage.to_num(),
            impact: impact.to_num(),
            reload: reload.to_num(),
            speed: speed.to_num(),
            windup: windup.to_num(),
            recoil: recoil.to_num(),
        }
    }

    fn each_second(&self) -> f32 {
        self.shots * self.damage / self.reload.max(0.01)
    }
}

/// The mech with each of the items that fit in a slot.
fn alternatives(slot: Slot, loadout: &Loadout) -> impl Iterator<Item = Loadout> {
    slot.choices().map(move |item| {
        let mut other = *loadout;
        other.set(slot, item.id).expect("a choice for this slot");
        other
    })
}

/// The whole mech's numbers, as `now` and as `then`. For a slot, only those that something in it can change.
pub fn body(slot: Option<Slot>, now: &Loadout, then: &Loadout, game: &Tuning) -> Vec<Figure> {
    let made = |loadout: Loadout| (loadout.rig(game), loadout);
    let every = |slot: Slot| alternatives(slot, now).map(made).collect::<Vec<_>>();
    let here = slot.map(every);
    let others: Vec<_> = Slot::ALL.into_iter().flat_map(every).chain([made(*then)]).collect();
    let (now, then) = (made(*now), made(*then));
    let figure = |&((name, unit, digits, better), read): &(Kind, fn(&Rig, &Loadout) -> f32)| {
        let read = |(rig, loadout): &(Rig, Loadout)| read(rig, loadout);
        let top = others.iter().map(read).fold(read(&now), f32::max);
        let figure = Figure { name, unit, digits, better, now: read(&now), then: read(&then), top };
        let moves = |here: &Vec<_>| here.iter().map(read).any(|then| Figure { then, ..figure }.change().is_some());
        // Of a whole mech, nothing about what it doesn't have.
        let has = figure.now != 0.0 || figure.then != 0.0;
        here.as_ref().map_or(has, moves).then_some(figure)
    };
    BODY.iter().filter_map(figure).collect()
}

/// The numbers of the weapon in one slot, as `now` and as `then`.
pub fn weapon(slot: Slot, now: &Loadout, then: &Loadout, game: &Tuning) -> Vec<Figure> {
    let made = |loadout: &Loadout| Volley::of(&loadout.rig(game), loadout, slot);
    let others: Vec<_> = alternatives(slot, now).map(|other| made(&other)).collect();
    let (now, then) = (made(now), made(then));
    let figure = |&((name, unit, digits, better), read): &(Kind, fn(&Volley) -> f32)| {
        let top = others.iter().map(read).fold(read(&now), f32::max);
        Figure { name, unit, digits, better, now: read(&now), then: read(&then), top }
    };
    let beam = now.speed == 0.0 || then.speed == 0.0;
    WEAPON.iter().filter(|((name, ..), _)| !(beam && *name == SPEED)).map(figure).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use mech_sim::{Arena, Buttons, EventKind, Input, Vec3Fp, World, fp_int};

    fn with(changes: &[(Slot, &str)]) -> Loadout {
        let mut loadout = Loadout::default();
        for (slot, id) in changes {
            loadout.set(*slot, id).unwrap();
        }
        loadout
    }

    fn find<'a>(figures: &'a [Figure], name: &str) -> &'a Figure {
        figures.iter().find(|figure| figure.name == name).unwrap()
    }

    #[test]
    fn nothing_changes_without_a_change() {
        let (same, game) = (Loadout::default(), Tuning::default());
        let all = body(None, &same, &same, &game).into_iter().chain(weapon(Slot::LeftHand, &same, &same, &game));
        for figure in all {
            assert_eq!(figure.change(), None, "{}", figure.name);
            assert!(figure.now <= figure.top, "{}", figure.name);
        }
    }

    #[test]
    fn a_heavier_torso_is_tougher_and_slower() {
        let figures = body(None, &Loadout::default(), &with(&[(Slot::Torso, "rampart")]), &Tuning::default());
        let gain = |name| find(&figures, name).gain();
        assert_eq!((gain("Armor"), gain("Boost speed"), gain("Weight")), (Some(true), Some(false), None));
        assert_eq!(find(&figures, "Weight").change().unwrap(), "+14");
        assert_eq!(find(&figures, "Lock range").change(), None);
    }

    #[test]
    fn a_slot_only_shows_what_it_can_change() {
        let same = Loadout::default();
        let names =
            |slot| body(Some(slot), &same, &same, &Tuning::default()).iter().map(|figure| figure.name).collect::<Vec<_>>();
        assert!(names(Slot::Head).contains(&"Lock range") && !names(Slot::Head).contains(&"Armor"));
        assert!(names(Slot::RightHand).contains(&"Boost speed") && !names(Slot::RightHand).contains(&"Energy"));
    }

    /// Every part has to show up in at least one number, or the editor has nothing to say about it.
    #[test]
    fn every_part_changes_something_that_is_shown() {
        for slot in Slot::ALL {
            for item in slot.choices().filter(|item| item.id != Loadout::default().get(slot).id) {
                let then = with(&[(slot, item.id)]);
                let figures = body(Some(slot), &Loadout::default(), &then, &Tuning::default());
                let shown = figures.iter().filter(|figure| figure.name != "Weight" && figure.gain() == Some(true));
                let weapon = item.fires.map(|_| weapon(slot, &Loadout::default(), &then, &Tuning::default()));
                let better = weapon.iter().flatten().filter(|figure| figure.change().is_some() && figure.gain() == Some(true));
                assert!(shown.count() + better.count() > 0, "nothing gets better with {}", item.id);
            }
        }
    }

    /// What the editor promises is what the simulation fires.
    #[test]
    fn a_pull_of_the_trigger_fires_what_is_shown() {
        for slot in Slot::MOUNTS {
            for item in slot.choices() {
                let loadout = with(&[(slot, item.id)]);
                let figures = weapon(slot, &loadout, &loadout, &Tuning::default());
                // The other one stands in front of it.
                let far = if loadout.weapon(slot) == Weapon::Sting { 60 } else { 300 };
                let spawns = [(Vec3Fp::ZERO, 0), (Vec3Fp::ints(0, 0, -far), 0x8000)];
                let arena = Arena::new(fp_int(1_000), fp_int(1_000), Vec::new(), spawns);
                let mut world = World::with_loadouts(arena, Tuning::default(), &[loadout, Loadout::default()]);
                let button = [Buttons::RIGHT_HAND, Buttons::SHOULDERS, Buttons::LEFT_HAND][slot.mount()];
                let mut fired = 0;
                // Held for as long as it takes to start again.
                let ticks = (find(&figures, "Loads in").now * TICKS_PER_SECOND as f32).round() as u32;
                for _ in 0..ticks {
                    // A coil and a hammer only go off once they are let go.
                    let wound = loadout.weapon(slot) == Weapon::Coil && world.charge(0) == Some(Fp::ONE)
                        || world.mechs[0].drawn(&world.rig(0)) == Some(Fp::ONE);
                    let buttons = if wound { Buttons::default() } else { button };
                    world.step(&[Input { buttons, ..Default::default() }, Input::default()]);
                    // Each bite of a beam counts as one.
                    let shell = |kind| {
                        matches!(kind, EventKind::Launched { weapon: Weapon::Cluster | Weapon::Mortar | Weapon::Drone, .. })
                    };
                    // What was thrown up comes down later, a shell is counted by what is in it, and a pack by its drones.
                    let counts = |kind| {
                        !shell(kind)
                            && matches!(
                                kind,
                                EventKind::Launched { .. }
                                    | EventKind::Lobbed { .. }
                                    | EventKind::Hit { weapon: Weapon::Beam | Weapon::Coil, .. }
                                    | EventKind::Pierced { .. }
                                    | EventKind::Arced { .. }
                                    | EventKind::Released { .. }
                                    | EventKind::Hammered { .. }
                                    | EventKind::Stung { .. }
                                    | EventKind::LampSent { .. }
                            )
                    };
                    fired += world.events.iter().filter(|event| counts(event.kind)).count();
                    if loadout.weapon(slot) == Weapon::Fan {
                        fired = fired.max(world.beams.len());
                    }
                }
                assert_eq!(fired as f32, find(&figures, "Shots").now, "{} in {}", item.id, slot.id());
            }
        }
    }

    #[test]
    fn numbers_are_written_for_people() {
        assert_eq!((number(7564.4, 0), number(12_345.0, 0), number(0.25, 2)), ("7,564".into(), "12,345".into(), "0.25".into()));
    }
}
