//! How steeply a mech can point its guns. It hunches over to shoot at somebody below and leans back for somebody above, but
//! only so far: never straight up, and nearly straight down only where there is no ground under its feet. In open space it
//! tips over altogether, so up is as good as down there.
//!
//! This binds whatever has to point at its target. What finds its own way there, or falls on it, doesn't care.

use crate::beam::AT_ONCE;
use crate::combat::{Weapon, degrees, lead};
use crate::loadout::{CHEST, Slot};
use crate::math::{Fp, Vec2Fp, Vec3Fp, cos_sin, fp_int};
use crate::mech::{forward, look};
use crate::tell::tell_of;
use crate::world::World;

/// Where somebody is whom a mech can't bend far enough to shoot at.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Steep {
    High,
    Low,
}

impl Weapon {
    /// Whether it has to point at what it is to hit.
    pub fn points(self) -> bool {
        match self {
            Self::Cannon
            | Self::Beam
            | Self::Coil
            | Self::Rail
            | Self::Arc
            | Self::Fan
            | Self::Plasma
            | Self::Ward
            | Self::Rotary
            | Self::Downpour
            | Self::Slug
            | Self::Shell
            | Self::Scatter
            | Self::Rocket
            | Self::Crescent
            | Self::Harpoon
            | Self::Twin
            | Self::Rifle
            | Self::Swell => true,
            Self::Missile
            | Self::Brace
            | Self::Mortar
            | Self::Cluster
            | Self::Bomblet
            | Self::Drone
            | Self::Lure
            | Self::Quill
            | Self::Spear
            | Self::Hammer
            | Self::Sting
            | Self::Greatsword
            | Self::Bare
            | Self::Guard
            | Self::Blade => false,
        }
    }
}

impl World {
    /// How many degrees up and down it can point as it stands now, if there is any end to that.
    fn bends(&self, index: usize) -> Option<(Fp, Fp)> {
        let tuning = &self.tuning;
        if tuning.aim_limits == 0 {
            return None;
        }
        Some(if self.arena.space.is_some() {
            (tuning.aim_down, tuning.aim_down)
        } else if self.mechs[index].grounded {
            (tuning.aim_up, tuning.aim_down_ground)
        } else {
            (tuning.aim_up, tuning.aim_down)
        })
    }

    /// As near to `way` as it can point. `way` is as long as 1.
    pub(crate) fn bent(&self, index: usize, way: Vec3Fp) -> Vec3Fp {
        let Some((up, down)) = self.bends(index) else { return way };
        let (level, rise) = cos_sin(degrees(if way.y > 0 { up } else { down }) as u16);
        if way.y.abs() <= rise {
            return way;
        }
        let flat = way.flat().normalized();
        let flat = if flat == Vec2Fp::ZERO { forward(self.mechs[index].body_yaw) } else { flat };
        Vec3Fp::up(if way.y > 0 { rise } else { -rise }).with_flat(flat.scaled(level))
    }

    /// Whether this is steeper than it can point.
    pub(crate) fn too_steep(&self, index: usize, way: Vec3Fp) -> Option<Steep> {
        let (up, down) = self.bends(index)?;
        let limit = if way.y > 0 { up } else { down };
        let (_, rise) = cos_sin(degrees(limit) as u16);
        (way.normalized().y.abs() > rise).then_some(if way.y > 0 { Steep::High } else { Steep::Low })
    }

    /// The same for a light mech, which stands as stiff as it is and only tips its hull. `way` is where it wants to shoot.
    pub(crate) fn too_steep_for_light_ones(&self, way: Vec3Fp) -> bool {
        let (_, rise) = cos_sin(degrees(self.tuning.aim_up) as u16);
        self.tuning.aim_limits > 0 && way.normalized().y.abs() > rise
    }

    /// Whether what this mech has locked is too steeply over or under it for its guns, or, with nothing locked, what it
    /// looks at.
    pub fn out_of_aim(&self, index: usize) -> Option<Steep> {
        let mech = &self.mechs[index];
        let way = match mech.lock_target.filter(|_| mech.locked) {
            Some(target) => self.seems(index, usize::from(target)).middle() - mech.middle(),
            None => look(mech.aim_yaw, mech.aim_pitch),
        };
        self.too_steep(index, way)
    }

    /// The place that the weapon at this mount points at now, for whoever draws the mech that holds it.
    pub fn points_at(&self, index: usize, mount: usize) -> Vec3Fp {
        let mech = &self.mechs[index];
        let hand = Slot::MOUNTS.into_iter().find(|slot| slot.mount() == mount);
        let weapon = hand.map_or(Weapon::Rotary, |slot| mech.loadout.weapon(slot));
        let from = match hand {
            Some(slot @ (Slot::RightHand | Slot::LeftHand)) => mech.muzzle(slot),
            _ => mech.middle(),
        };
        // A beam has a way of its own, which follows the target. What it was aimed at before that no longer counts.
        let two = mech.loadout.two_handed();
        let burns = mech.beam.filter(|_| two || matches!(weapon, Weapon::Beam | Weapon::Coil | Weapon::Rail));
        let own = &self.rig(index).weapons[mount];
        let tell = tell_of(weapon, own);
        let sights = mech.sights[mount];
        if tell.is_some() && sights != Vec3Fp::ZERO && burns.is_none() {
            return sights;
        }
        let target = mech.lock_target.filter(|_| mech.locked).map(|target| self.seems(index, usize::from(target)));
        let speed = match weapon {
            Weapon::Cluster => own.cluster_speed,
            Weapon::Crescent => own.crescent_speed,
            Weapon::Harpoon => own.harpoon_speed,
            Weapon::Ward => own.ward_speed,
            _ if mount == CHEST || weapon == Weapon::Rotary => own.rotary_speed,
            _ => tell.map_or(AT_ONCE, |tell| tell.speed),
        };
        let to = match &target {
            Some(target) if weapon == Weapon::Fan => target.position,
            Some(target) => lead(from, target, speed),
            None => self.looked_at(index),
        };
        let to = if weapon == Weapon::Cluster { to + Vec3Fp::up(own.cluster_height) } else { to };
        let gap = to - from;
        // So has a stream of rounds.
        let streams = Some(sights).filter(|way| *way != Vec3Fp::ZERO);
        // A comb of beams begins on one side, and its gun is there by then.
        let streams = streams.map(|way| if weapon == Weapon::Fan { self.combs(index, mount, way) } else { way });
        let way = burns.or(streams).unwrap_or_else(|| self.bent(index, self.swayed(index, gap.normalized())));
        from + way.scaled(gap.length().max(fp_int(20)))
    }
}
