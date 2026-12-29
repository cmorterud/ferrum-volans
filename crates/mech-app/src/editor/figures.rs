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
    pub felt: Felt,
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

    /// How far beyond the least that anybody would notice it goes: 1 is just that much. 0 if nobody would.
    pub fn weight(&self) -> f32 {
        /// Beyond this, more makes no difference.
        const MOST: f32 = 12.0;
        /// What counts for something that wasn't there at all before, or is gone.
        const APPEARS: f32 = 3.0;
        if self.felt.from == 0.0 || self.change().is_none() {
            return 0.0;
        }
        let [less, more] = [self.now.min(self.then), self.now.max(self.then)];
        if less <= 0.0 {
            return APPEARS;
        }
        // The same up as down again: a tenth more is as much as what takes that tenth off.
        let steps = (more / less).ln() / self.felt.from.ln_1p();
        // Rounding must not hide what is a tenth on paper.
        if steps < 0.97 { 0.0 } else { steps.min(MOST) }
    }

    /// How far it moves as a share of what it was: `+22%`, or `x2.4` once it is more than twice that.
    pub fn share(&self) -> String {
        if self.now <= 0.0 {
            let value = format!("{} {}", self.words(self.then), self.unit);
            return value.trim_end().into();
        }
        let times = self.then / self.now;
        if times >= 2.0 { format!("x{times:.1}") } else { format!("{:+.0}%", (times - 1.0) * 100.0) }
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

/// What a figure means to somebody who doesn't read numbers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Felt {
    /// What it is about. A few words about a part only touch on each of these once.
    pub about: &'static str,
    /// The share it has to change by for anybody to notice it in a fight. At 0 it is never pointed out.
    pub from: f32,
    /// What a part is that has more of it, and less.
    pub more: &'static str,
    pub less: &'static str,
}

const fn felt(about: &'static str, from: f32, more: &'static str, less: &'static str) -> Felt {
    Felt { about, from, more, less }
}

type Kind = (&'static str, &'static str, usize, Better);

const BODY: &[(Kind, Felt, fn(&Rig, &Loadout) -> f32)] = &[
    (("Weight", "t", 0, Better::Depends), felt("Size", 0.0, "heavy", "light"), |rig, _| rig.weight.to_num()),
    (("Armor", "AP", 0, Better::More), felt("Armor", 0.06, "heavy armor", "thin armor"), |rig, _| rig.body.armor_max.to_num()),
    (("Staggers after", "", 0, Better::More), felt("Stagger", 0.08, "hard to stagger", "easy to stagger"), |rig, _| {
        rig.body.stagger_limit.to_num()
    }),
    ((ALL_WEAPONS, "/s", 0, Better::More), felt("Fire", 0.08, "hits harder", "hits less"), |rig, loadout| {
        firepower(rig, loadout)[0]
    }),
    (
        ("Chest guns, all hits", "AP", 0, Better::More),
        felt("Chest", 0.08, "guns in the chest", "weak chest guns"),
        |rig, loadout| Volley::of_chest(rig, loadout).map_or(0.0, |volley| volley.shots * volley.damage),
    ),
    (("Boost speed", "m/s", 0, Better::More), felt("Speed", 0.045, "fast", "slow"), |rig, _| rig.body.boost_speed.to_num()),
    (("Boost push", "m/s2", 0, Better::More), felt("Push", 0.12, "quick off the mark", "slow to get going"), |rig, _| {
        rig.body.boost_accel.to_num()
    }),
    (("Dash, first burst", "m/s", 0, Better::More), felt("Dash", 0.06, "hard dashes", "soft dashes"), |rig, _| {
        rig.body.quick_speed.to_num()
    }),
    (("Dash again in", "s", 2, Better::Less), felt("Dash", 0.1, "dashes rarely", "dashes often"), |rig, _| {
        rig.body.quick_cooldown.to_num()
    }),
    (("Dash energy", "", 0, Better::Less), felt("Dash", 0.12, "costly dashes", "cheap dashes"), |rig, _| {
        rig.body.quick_cost.to_num()
    }),
    (("Dash held, speed", "m/s", 0, Better::More), felt("Dash", 0.06, "fast dashes", "slow dashes"), |rig, _| {
        rig.body.dash_speed.to_num()
    }),
    (("Dash held, turns", "deg/s", 0, Better::More), felt("Dash", 0.12, "dashes that turn", "stiff dashes"), |rig, _| {
        rig.body.dash_turn.to_num()
    }),
    (("Dash held, energy", "/s", 0, Better::Less), felt("Dash", 0.12, "costly dashes", "cheap dashes"), |rig, _| {
        rig.body.dash_drain.to_num()
    }),
    (("Afterburner speed", "m/s", 0, Better::More), felt("Burn", 0.08, "fast afterburner", "weak afterburner"), |rig, _| {
        rig.body.burn_speed.to_num()
    }),
    (("Afterburner lasts", "s", 2, Better::More), felt("Burn", 0.1, "long afterburner", "short afterburner"), |rig, _| {
        rig.body.burn_time.to_num()
    }),
    (("Afterburner charges in", "s", 2, Better::Less), felt("Burn", 0.12, "slow to charge", "quick to charge"), |rig, _| {
        rig.body.burn_charge_time.to_num()
    }),
    (("Walk speed", "m/s", 0, Better::More), felt("Feet", 0.15, "walks fast", "walks slowly"), |rig, _| {
        rig.body.walk_speed.to_num()
    }),
    (("Jump", "m/s", 0, Better::More), felt("Jump", 0.12, "jumps high", "jumps low"), |rig, _| rig.body.jump_speed.to_num()),
    (("Climb speed", "m/s", 0, Better::More), felt("Climb", 0.12, "climbs well", "climbs badly"), |rig, _| {
        rig.body.climb_speed.to_num()
    }),
    (("Turn", "deg/s", 0, Better::More), felt("Turn", 0.09, "turns fast", "turns slowly"), |rig, _| rig.body.turn_speed.to_num()),
    (("Energy", "", 0, Better::More), felt("Energy", 0.08, "big tank", "small tank"), |rig, _| rig.body.energy_max.to_num()),
    (("Energy back, standing", "/s", 0, Better::More), felt("Refill", 0.1, "refills fast", "refills slowly"), |rig, _| {
        rig.body.regen_ground.to_num()
    }),
    (
        ("Energy back, airborne", "/s", 0, Better::More),
        felt("Refill", 0.25, "refills in the air", "thirsty in the air"),
        |rig, _| rig.body.regen_air.to_num(),
    ),
    (
        ("Afterburner, turns", "deg/s", 0, Better::More),
        felt("Burn", 0.3, "steers in the afterburner", "a stiff afterburner"),
        |rig, _| rig.body.burn_turn.to_num(),
    ),
    (("Brakes", "m/s2", 0, Better::More), felt("Brakes", 0.3, "stops short", "long stops"), |rig, _| {
        rig.body.ground_brake.to_num::<f32>() * rig.body.stop_brake.to_num::<f32>() / 100.0
    }),
    // What parts that move add once they have.
    (("Boost speed, hot", "m/s", 0, Better::More), felt("Speed", 0.07, "fast when hot", "slow when hot"), |rig, _| {
        let more = rig.body.scale_speed + rig.body.ember_speed;
        rig.body.boost_speed.to_num::<f32>() * (1.0 + more.to_num::<f32>() / 100.0)
    }),
    (
        ("Damage taken, hot", "%", 0, Better::Less),
        felt("Scales", 0.08, "hits hurt when hot", "shrugs hits off when hot"),
        |rig, _| 100.0 + rig.body.scale_weak.to_num::<f32>(),
    ),
    (
        ("Damage from ahead, standing", "%", 0, Better::Less),
        felt("Shield", 0.1, "no shield", "a shield when it stands"),
        |rig, _| rig.body.shield_takes.to_num(),
    ),
    (("Lock range, aim held", "m", 0, Better::More), felt("Range", 0.2, "sees far when it aims", "short-sighted"), |rig, _| {
        rig.body.lock_range.to_num::<f32>() * rig.body.visor_range.to_num::<f32>() / 100.0
    }),
    (("Lock range", "m", 0, Better::More), felt("Range", 0.12, "sees far", "short-sighted"), |rig, _| {
        rig.body.lock_range.to_num()
    }),
    (("Locks in", "s", 2, Better::Less), felt("Lock", 0.12, "slow to lock", "quick to lock"), |rig, _| {
        rig.body.lock_time.to_num()
    }),
    (("Lock cone", "deg", 0, Better::More), felt("Cone", 0.2, "wide view", "narrow view"), |rig, _| rig.body.lock_cone.to_num()),
    (("Back up from a landing", "s", 2, Better::Less), felt("Landing", 0.5, "heavy landings", "light landings"), |rig, _| {
        rig.body.landing_time.to_num()
    }),
    (
        ("Missiles drawn off", "%", 0, Better::More),
        felt("Extra", 0.1, "draws missiles off", "draws off fewer missiles"),
        |rig, loadout| {
            if loadout.has_flares() { rig.body.flare_fools.to_num() } else { 0.0 }
        },
    ),
    (("Decoy lamp burns for", "s", 1, Better::More), felt("Extra", 0.1, "a decoy", "a short decoy"), |rig, loadout| {
        let lamp = Slot::MOUNTS.into_iter().find(|slot| loadout.weapon(*slot) == Weapon::Lure);
        lamp.map_or(0.0, |slot| rig.weapons[slot.mount()].lure_burn.to_num())
    }),
    (
        ("Core: full energy for", "s", 1, Better::More),
        felt("Extra", 0.1, "endless energy", "less endless energy"),
        |rig, loadout| core(loadout, CoreKind::Floodtide, rig.body.flood_time),
    ),
    (
        ("Core: every weapon at once for", "s", 2, Better::More),
        felt("Extra", 0.1, "every weapon at once", "fewer weapons at once"),
        |rig, loadout| core(loadout, CoreKind::Broadside, rig.body.broadside_time),
    ),
    (
        ("Core: blast of armor", "AP", 0, Better::More),
        felt("Extra", 0.1, "a blast of armor", "a weaker blast"),
        |rig, loadout| core(loadout, CoreKind::Molt, rig.body.molt_damage),
    ),
    (
        ("Core: weight thrown off", "t", 0, Better::More),
        felt("Extra2", 0.1, "throws weight off", "keeps its weight"),
        |rig, loadout| core(loadout, CoreKind::Molt, rig.body.molt_weight),
    ),
];

/// A number that only means something with one of the cores.
fn core(loadout: &Loadout, kind: CoreKind, value: Fp) -> f32 {
    if loadout.core() == Some(kind) { value.to_num() } else { 0.0 }
}

const WEAPON: &[(Kind, Felt, fn(&Volley) -> f32)] = &[
    (("Damage, all hits", "AP", 0, Better::More), felt("Hit", 0.12, "big hits", "small hits"), |volley| {
        volley.shots * volley.damage
    }),
    (("Shots", "", 0, Better::Depends), felt("Shots", 0.0, "more shots", "fewer shots"), |volley| volley.shots),
    (("Damage over time", "/s", 0, Better::More), felt("Fire", 0.1, "hits harder", "hits less"), Volley::each_second),
    (("Toward a stagger", "", 0, Better::More), felt("Stagger", 0.2, "staggers", "hardly staggers"), |volley| {
        volley.shots * volley.impact
    }),
    (("Loads in", "s", 2, Better::Less), felt("Load", 0.12, "slow to load", "quick to load"), |volley| volley.reload),
    ((SPEED, "m/s", 0, Better::More), felt("Shot", 0.25, "fast shots", "slow shots"), |volley| volley.speed),
    (("Fires after", "s", 2, Better::Less), felt("Windup", 0.2, "fires late", "fires at once"), |volley| volley.windup),
    (("Kick", "m/s", 1, Better::Less), felt("Kick", 0.35, "kicks", "no kick"), |volley| volley.recoil),
];

const ALL_WEAPONS: &str = "Firepower, all weapons";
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
        Self::from(&rig.weapons[slot.mount()], loadout.weapon(slot), slot == Slot::LeftHand)
    }

    /// Of the guns in the torso, if it has any.
    fn of_chest(rig: &Rig, loadout: &Loadout) -> Option<Self> {
        loadout.has_chest_guns().then(|| Self::from(&rig.weapons[CHEST], Weapon::Rotary, false))
    }

    /// What a weapon with these numbers does. `few` is for the left trigger of one that has two ways to fire.
    fn from(own: &Tuning, weapon: Weapon, few: bool) -> Self {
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
                1.0,
                own.plasma_damage,
                own.plasma_impact,
                own.plasma_reload,
                own.plasma_speed,
                own.plasma_windup,
                own.plasma_recoil,
            ),
            Weapon::Rotary | Weapon::Downpour => (
                whole(own.rotary_rounds),
                own.rotary_damage,
                own.rotary_impact,
                own.rotary_reload,
                own.rotary_speed,
                own.rotary_windup,
                own.rotary_recoil,
            ),
            Weapon::Shell | Weapon::Slug => (
                whole(own.shell_count),
                own.shell_damage,
                own.shell_impact,
                own.shell_reload,
                own.shell_speed,
                own.shell_windup,
                own.shell_recoil,
            ),
            Weapon::Scatter => (
                whole(own.scatter_slugs),
                own.scatter_damage,
                own.scatter_impact,
                own.scatter_reload,
                own.scatter_speed,
                own.scatter_windup,
                own.scatter_recoil,
            ),
            Weapon::Rocket => (
                whole(own.volley_count),
                own.volley_damage,
                own.volley_impact,
                own.volley_reload,
                own.volley_speed,
                own.volley_windup,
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
                whole(own.rail_rounds),
                own.rail_damage,
                own.rail_impact,
                (own.rail_charge + own.rail_next) * own.rail_rounds.to_num::<i32>() - own.rail_next + own.rail_reload,
                Fp::ZERO,
                own.rail_charge,
                own.rail_recoil,
            ),
            // Just the first it leaps to.
            Weapon::Arc => (1.0, own.arc_damage, own.arc_impact, own.arc_reload, Fp::ZERO, own.arc_windup, Fp::ZERO),
            // Each of its beams bites about once as it goes by.
            Weapon::Fan => {
                (whole(own.fan_beams), own.fan_damage, own.fan_impact, own.fan_reload, Fp::ZERO, own.fan_windup, Fp::ZERO)
            }
            // What one drone does if it lives as long as it can and never misses.
            Weapon::Drone => {
                let damage = own.drone_life / own.drone_fire;
                (
                    whole(own.drone_count),
                    own.drone_damage * damage,
                    own.drone_impact * damage,
                    own.drone_reload,
                    own.drone_bolt,
                    own.drone_row,
                    Fp::ZERO,
                )
            }
            // The most it can throw back. It goes when the trigger is let go.
            Weapon::Rifle => (
                1.0,
                own.rifle_damage,
                own.rifle_impact,
                own.rifle_windup + own.rifle_reload,
                Fp::ZERO,
                own.rifle_windup,
                own.rifle_recoil,
            ),
            // Charged all the way, by a mech that doesn't brace.
            Weapon::Swell => (
                (own.swell_burn.to_num::<f32>() * TICKS_PER_SECOND as f32 / f32::from(mech_sim::BITE)).round(),
                own.swell_damage,
                own.swell_impact,
                own.swell_charge + own.swell_fuse + own.swell_burn + own.swell_reload,
                Fp::ZERO,
                own.swell_charge,
                Fp::ZERO,
            ),
            Weapon::Bare | Weapon::Guard | Weapon::Brace => (0.0, Fp::ZERO, Fp::ZERO, Fp::ZERO, Fp::ZERO, Fp::ZERO, Fp::ZERO),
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
            // The left trigger is the blow from overhead, without the split that runs on from there.
            Weapon::Greatsword => {
                // Both knives at once take longer to raise, and so does a lance for a charge, which then is on its way for a while.
                let (windup, runs) = match own.sword_kind.to_num::<i32>() {
                    1 if few => (own.sword_windup * 5 / 4, Fp::ZERO),
                    2 if few => (own.sword_windup * 3 / 2, own.sword_lunge * 5 / 2),
                    _ => (own.sword_windup, Fp::ZERO),
                };
                (
                    1.0,
                    if few { own.sword_cleave } else { own.sword_damage },
                    own.sword_impact,
                    windup + runs + own.sword_reload,
                    Fp::ZERO,
                    windup,
                    Fp::ZERO,
                )
            }
            // The left trigger sends only a few, and sooner.
            Weapon::Quill if few => (
                whole(own.quill_few),
                own.quill_damage,
                own.quill_impact,
                own.quill_few_reload,
                own.quill_speed,
                (own.quill_windup + own.quill_out + own.quill_hang) * own.quill_hurry / 100,
                Fp::ZERO,
            ),
            // All of them, on somebody who stands still for it.
            Weapon::Quill => (
                whole(own.quill_count),
                own.quill_damage,
                own.quill_impact,
                own.quill_reload,
                own.quill_speed,
                own.quill_windup + own.quill_out + own.quill_hang,
                Fp::ZERO,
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
            // One gun by itself.
            Weapon::Twin => (
                (own.twin_burn.to_num::<f32>() * TICKS_PER_SECOND as f32 / f32::from(mech_sim::BITE)).ceil(),
                own.twin_damage,
                own.twin_impact,
                own.twin_reload,
                Fp::ZERO,
                own.twin_windup,
                Fp::ZERO,
            ),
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

/// All the damage that a mech's weapons do in a second if every shot hits, and all that one pull of each trigger does.
pub fn firepower(rig: &Rig, loadout: &Loadout) -> [f32; 2] {
    let held = Slot::MOUNTS.iter().map(|slot| Volley::of(rig, loadout, *slot));
    held.chain(Volley::of_chest(rig, loadout)).fold([0.0, 0.0], |[each_second, at_once], volley| {
        [each_second + volley.each_second(), at_once + volley.shots * volley.damage]
    })
}

/// The mech with each of the items that fit in a slot.
fn alternatives(slot: Slot, loadout: &Loadout) -> impl Iterator<Item = Loadout> {
    slot.choices().map(move |item| {
        let mut other = *loadout;
        other.set(slot, item.id).expect("a choice for this slot");
        other
    })
}

/// What there is to say about these two. The tons of a ready-made mech say nothing: [`super::sums::build`] has what it is.
fn told(now: &Loadout, then: &Loadout) -> impl Iterator<Item = &'static (Kind, Felt, fn(&Rig, &Loadout) -> f32)> {
    let ready_made = now.is_ready_made() || then.is_ready_made();
    BODY.iter().filter(move |((name, ..), ..)| !(ready_made && *name == "Weight"))
}

/// The whole mech's numbers, as `now` and as `then`. For a slot, only those that something in it can change.
pub fn body(slot: Option<Slot>, now: &Loadout, then: &Loadout, game: &Tuning) -> Vec<Figure> {
    let made = |loadout: Loadout| (loadout.rig(game), loadout);
    let every = |slot: Slot| alternatives(slot, now).map(made).collect::<Vec<_>>();
    let here = slot.map(every);
    let others: Vec<_> = Slot::ALL.into_iter().flat_map(every).chain([made(*then)]).collect();
    let told = told(now, then);
    let (now, then) = (made(*now), made(*then));
    let figure = |&((name, unit, digits, better), felt, read): &(Kind, Felt, fn(&Rig, &Loadout) -> f32)| {
        let read = |(rig, loadout): &(Rig, Loadout)| read(rig, loadout);
        let top = others.iter().map(read).fold(read(&now), f32::max);
        let figure = Figure { name, unit, digits, better, felt, now: read(&now), then: read(&then), top };
        let moves = |here: &Vec<_>| here.iter().map(read).any(|then| Figure { then, ..figure }.change().is_some());
        // Of a whole mech, nothing about what it doesn't have.
        let has = figure.now != 0.0 || figure.then != 0.0;
        here.as_ref().map_or(has, moves).then_some(figure)
    };
    told.filter_map(figure).collect()
}

/// All there is to say about the change from one mech to another, and the weapon in one slot of theirs, without the bars.
pub fn between(slot: Option<Slot>, now: &Loadout, then: &Loadout, game: &Tuning) -> Vec<Figure> {
    let told = told(now, then);
    let [now, then] = [now, then].map(|loadout| (loadout.rig(game), loadout));
    let body = told.map(|&((name, unit, digits, better), felt, read)| {
        let [now, then] = [&now, &then].map(|(rig, loadout)| read(rig, loadout));
        Figure { name, unit, digits, better, felt, now, then, top: 0.0 }
    });
    let Some(slot) = slot.filter(|slot| Slot::MOUNTS.contains(slot)) else { return body.collect() };
    let [now, then] = [&now, &then].map(|(rig, loadout)| Volley::of(rig, loadout, slot));
    let beam = now.speed == 0.0 || then.speed == 0.0;
    let weapon = WEAPON.iter().filter(|((name, ..), ..)| !(beam && *name == SPEED));
    let weapon = weapon.map(|&((name, unit, digits, better), felt, read)| Figure {
        name,
        unit,
        digits,
        better,
        felt,
        now: read(&now),
        then: read(&then),
        top: 0.0,
    });
    // What all weapons do together says the same as this one's own.
    weapon.chain(body.filter(|figure| figure.name != ALL_WEAPONS)).collect()
}

/// The numbers of the weapon in one slot, as `now` and as `then`.
pub fn weapon(slot: Slot, now: &Loadout, then: &Loadout, game: &Tuning) -> Vec<Figure> {
    let made = |loadout: &Loadout| Volley::of(&loadout.rig(game), loadout, slot);
    let others: Vec<_> = alternatives(slot, now).map(|other| made(&other)).collect();
    let (now, then) = (made(now), made(then));
    let figure = |&((name, unit, digits, better), felt, read): &(Kind, Felt, fn(&Volley) -> f32)| {
        let top = others.iter().map(read).fold(read(&now), f32::max);
        Figure { name, unit, digits, better, felt, now: read(&now), then: read(&then), top }
    };
    let beam = now.speed == 0.0 || then.speed == 0.0;
    WEAPON.iter().filter(|((name, ..), ..)| !(beam && *name == SPEED)).map(figure).collect()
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
                        || world.mechs[0].drawn(&world.rig(0)) == Some(Fp::ONE)
                        || world.mechs[0].swelling(&world.rig(0)) == Some(Fp::ONE);
                    let buttons = if wound { Buttons::default() } else { button };
                    world.step(&[Input { buttons, ..Default::default() }, Input::default()]);
                    // Each bite of a beam counts as one.
                    let shell = |kind| {
                        matches!(kind, EventKind::Launched { weapon: Weapon::Cluster | Weapon::Mortar | Weapon::Drone, .. })
                    };
                    // The split in the ground belongs to the blow.
                    let split = |kind| matches!(kind, EventKind::Launched { weapon: Weapon::Greatsword, .. });
                    // What was thrown up comes down later, a shell is counted by what is in it, and a pack by its drones.
                    let counts = |kind| {
                        !shell(kind)
                            && !split(kind)
                            && matches!(
                                kind,
                                EventKind::Launched { .. }
                                    | EventKind::Lobbed { .. }
                                    | EventKind::Hit { weapon: Weapon::Beam | Weapon::Coil | Weapon::Twin | Weapon::Swell, .. }
                                    | EventKind::Pierced { .. }
                                    | EventKind::Needled { .. }
                                    | EventKind::Arced { .. }
                                    | EventKind::Released { .. }
                                    | EventKind::Hammered { .. }
                                    | EventKind::Reaped { .. }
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
