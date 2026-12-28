//! Cores: one great thing that a mech can do once or twice in a fight. Every point of damage it deals or
//! takes fills its core, and a press spends it all.

use crate::blade::unshackle;
use crate::combat::{Projectile, Weapon};
use crate::loadout::{Loadout, Rig, Slot};
use crate::math::{Fp, mul, ticks};
use crate::mech::{Buttons, Mech};
use crate::tuning::Tuning;
use crate::world::{EventKind, World};

/// What a mech can have in its core.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum CoreKind {
    /// Its energy doesn't run dry for a while, its engines push harder than they are made for,
    /// and its weapons load sooner.
    Floodtide,
    /// Every weapon is loaded at once, and they all fire.
    Broadside,
    /// It throws off its outer armor, and what was in the way of that is gone. It is lighter and faster from
    /// then on, and easier to destroy.
    Molt,
}

impl CoreKind {
    pub(crate) const ALL: [(Self, &'static str); 3] =
        [(Self::Floodtide, "floodtide"), (Self::Broadside, "broadside"), (Self::Molt, "molt")];
}

/// How a mech's core is doing.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct Core {
    /// 1 is full.
    pub charge: Fp,
    /// Ticks that what it does still lasts.
    pub left: u16,
    /// Whether the outer armor is gone, for the rest of this mech's life.
    pub molted: bool,
}

impl Loadout {
    pub fn core(&self) -> Option<CoreKind> {
        let id = self.get(Slot::Core).id;
        CoreKind::ALL.iter().find(|(_, known)| *known == id).map(|(kind, _)| *kind)
    }
}

impl Mech {
    /// Whether this is in its core, and doing its work.
    pub fn runs(&self, kind: CoreKind) -> bool {
        self.core.left > 0 && self.loadout.core() == Some(kind)
    }

    /// Whether a press would do something.
    pub fn core_ready(&self) -> bool {
        self.core.charge == Fp::ONE && self.core.left == 0 && self.loadout.core().is_some()
    }

    /// Its own numbers, as it is now: without the armor it has thrown off.
    pub(crate) fn rig(&self, game: &Tuning) -> Rig {
        let molted = if self.core.molted { game.molt_weight.to_num() } else { 0 };
        let mut rig = self.loadout.rig_without(game, molted + self.weighs_less());
        if self.runs(CoreKind::Floodtide) {
            let (body, more) = (&mut rig.body, game.flood_speed / 100);
            let faster = [
                &mut body.boost_speed,
                &mut body.boost_accel,
                &mut body.climb_speed,
                &mut body.quick_speed,
                &mut body.dash_speed,
                &mut body.dash_turn,
                &mut body.turn_speed,
            ];
            faster.into_iter().for_each(|value| *value = mul(*value, more));
            body.quick_cooldown = mul(body.quick_cooldown, game.flood_quick / 100);
        }
        if self.blade.lit() {
            unshackle(&mut rig.body, game);
        }
        self.bend(&mut rig.body, &mut rig.weapons);
        self.settle_down(&mut rig.body, &rig.weapons);
        rig
    }
}

impl World {
    /// Spends the core on a press, and does what it does for as long as it lasts.
    pub(crate) fn run_core(&mut self, index: usize, pressed: bool) {
        // One of them throws armor about like shot, so none does anything where there is nothing but blades.
        let Some(kind) = self.mechs[index].loadout.core().filter(|_| !self.sabers) else { return };
        let tuning = self.rigs[index].body;
        let lasts = match kind {
            CoreKind::Floodtide => tuning.flood_time,
            CoreKind::Broadside => tuning.broadside_time,
            CoreKind::Molt => tuning.molt_time,
        };
        let whole = ticks(lasts).max(1);
        let pressed = pressed && !self.core_needs_guns(index, kind);
        let mech = &mut self.mechs[index];
        if pressed && mech.core_ready() && mech.stagger_ticks == 0 {
            (mech.core.charge, mech.core.left) = (Fp::ZERO, whole);
            match kind {
                CoreKind::Floodtide => {}
                CoreKind::Broadside => {
                    // What is firing goes on, and all the others are loaded.
                    let idle = |mount: &&mut crate::mech::Mount| mount.left == 0 && mount.windup == 0;
                    mech.weapons.iter_mut().chain([&mut mech.chest]).filter(idle).for_each(|mount| mount.wait = 0);
                }
                CoreKind::Molt => mech.core.molted = true,
            }
            self.tell(index, EventKind::Core { kind });
        } else if mech.core.left > 0 {
            // A beam is left to burn out.
            if !(kind == CoreKind::Broadside && mech.core.left == 1 && mech.beam.is_some()) {
                mech.core.left -= 1;
            }
            if mech.core.left == 0 {
                self.tell(index, EventKind::CoreSpent);
            }
        }
        let mech = &mut self.mechs[index];
        if mech.core.left == 0 {
            return;
        }
        match kind {
            CoreKind::Floodtide => {
                (mech.energy, mech.burnout, mech.regen_wait) = (tuning.energy_max, false, 0);
                mech.heat = Fp::ZERO;
                // In some ticks the weapons load twice, spread evenly.
                let sooner = tuning.flood_load.to_num::<u32>();
                if (self.tick * sooner) % 100 < sooner {
                    let mounts = mech.weapons.iter_mut().chain([&mut mech.chest]);
                    mounts.for_each(|mount| mount.wait = mount.wait.saturating_sub(1));
                }
            }
            CoreKind::Broadside => {}
            CoreKind::Molt => self.throw_off(index, whole),
        }
    }

    /// The buttons that a broadside holds down for its mech.
    pub(crate) fn all_triggers(&self, index: usize) -> Buttons {
        let mech = &self.mechs[index];
        if mech.runs(CoreKind::Broadside) {
            Buttons::RIGHT_HAND.with(Buttons::SHOULDERS).with(Buttons::LEFT_HAND)
        } else {
            Buttons::default()
        }
    }

    /// The plates fly out in all directions. Shots they meet go off, and enemies near by are struck.
    fn throw_off(&mut self, index: usize, whole: u16) {
        let tuning = self.rigs[index].body;
        let mech = &self.mechs[index];
        let (middle, left) = (mech.middle(), mech.core.left);
        let reach = |left: u16| mul(tuning.molt_reach, Fp::from_num(whole - left) / i32::from(whole));
        let (before, now) = (reach(left), reach(left - 1));
        let side = self.side(index);
        let mut stopped = Vec::new();
        let owners: Vec<u8> = self.units().map(|(_, unit)| unit.side).collect();
        self.projectiles.retain(|shot: &Projectile| {
            let theirs = owners[usize::from(shot.owner)] != side;
            let near = (shot.position - middle).length() < now;
            if theirs && near {
                stopped.push((usize::from(shot.owner), shot.id, shot.weapon, shot.position));
            }
            !(theirs && near)
        });
        for place in 0..self.drones.len() {
            let drone = &self.drones[place];
            if self.side(usize::from(drone.owner)) != side && (drone.position - middle).length() < now {
                self.hurt_drone(place, tuning.molt_damage);
            }
        }
        for (owner, id, weapon, at) in stopped {
            self.tell(owner, EventKind::Burst { id, weapon, at });
        }
        for victim in 0..self.crowd() {
            let unit = self.unit(victim);
            let gap = unit.middle() - middle;
            let far = gap.length();
            let passes = far >= before && far < now;
            if unit.side == side || !unit.alive || !passes || !self.in_sight(middle, unit.middle()) {
                continue;
            }
            let push = gap.flat().normalized().scaled(tuning.molt_push);
            self.sear(victim, index, Weapon::Scatter, unit.middle(), tuning.molt_damage, tuning.molt_impact, push);
        }
    }

    /// Damage that a mech dealt or took goes into its core, if that isn't at work.
    pub(crate) fn feed_core(&mut self, index: usize, damage: Fp) {
        let need = self.tuning.core_need.max(Fp::ONE);
        let Some(mech) = self.mechs.get_mut(index) else { return };
        // There is only so much armor to throw off.
        if mech.loadout.core().is_none() || mech.core.left > 0 || mech.core.molted || mech.core.charge == Fp::ONE {
            return;
        }
        mech.core.charge = (mech.core.charge + damage / need).min(Fp::ONE);
        if mech.core.charge == Fp::ONE {
            self.tell(index, EventKind::CoreReady);
        }
    }
}
