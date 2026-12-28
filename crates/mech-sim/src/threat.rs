//! What is on its way to a mech, for warning whoever is in it.

use crate::combat::touch;
use crate::math::{Fp, Vec3Fp};
use crate::units::Size;
use crate::{Projectile, Slot, Weapon, World, fp_int};

/// A bolt is no reason to tell anybody to dash before it is this near, in seconds.
const SOON: Fp = Fp::lit("0.6");

/// A quick boost shakes off missiles that have committed and are this near, in seconds.
const DODGE: Fp = Fp::lit("0.42");

/// A missile that is after a mech.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Threat {
    /// From the middle of the mech to the missile.
    pub way: Vec3Fp,
    /// Seconds until it is there.
    pub seconds: Fp,
    /// It turns no more than a little from here on.
    pub committed: bool,
}

impl Threat {
    /// Whether now is the moment to dodge it.
    pub fn dodge_now(&self) -> bool {
        self.committed && self.seconds < DODGE
    }
}

/// Whether a word on the display tells of this weapon. A laser or a scatter gun goes off so often that the word would never
/// go away, and nobody would read it any more: their own glow and flash have to do.
pub(crate) fn loud(weapon: Weapon) -> bool {
    matches!(
        weapon,
        Weapon::Plasma | Weapon::Shell | Weapon::Rocket | Weapon::Fan | Weapon::Drone | Weapon::Greatsword | Weapon::Swell
    )
}

/// Something heavy that is about to come for a mech, or is on its way to it.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Alarm {
    pub weapon: Weapon,
    /// It has let go, or its aim stands still: a dash gets out of the way of it now. Before that it would still follow.
    pub now: bool,
}

impl World {
    /// What a mech has to be warned of besides missiles: guns that glow for it, drones that fall into a row, needles that
    /// open round it, a sweep of beams and a sword that is raised, and then the moment to dodge them. A [`Weapon::Fan`] is
    /// one to jump over, and how to get out of a sword's way is in [`World::reaped_at`].
    pub fn alarm(&self, mech: usize) -> Option<Alarm> {
        let me = &self.mechs[mech];
        if !me.alive() {
            return None;
        }
        let (side, target) = (self.side(mech), Some(mech as u8));
        let needles = self.needles_at(mech).map(|now| Alarm { weapon: Weapon::Quill, now });
        if needles.is_some_and(|needles| needles.now) {
            return needles;
        }
        let coming = |shot: &&Projectile| loud(shot.weapon) && self.on_course(shot, mech).is_some_and(|left| left < SOON);
        if let Some(shot) = self.projectiles.iter().find(coming) {
            return Some(Alarm { weapon: shot.weapon, now: true });
        }
        if self.about_to_be_swept(mech) {
            return Some(Alarm { weapon: Weapon::Fan, now: true });
        }
        let blow = self.reaped_at(mech).map(|(_, now)| Alarm { weapon: Weapon::Greatsword, now });
        if blow.is_some_and(|blow| blow.now) {
            return blow;
        }
        if let Some(weapon) = self.about_to_be_shot(mech).filter(|weapon| loud(*weapon)) {
            return Some(Alarm { weapon, now: true });
        }
        let pack = self.drones.iter().filter(|drone| drone.target == target && self.side(usize::from(drone.owner)) != side);
        let volley = pack.filter_map(|drone| self.volley(drone)).max_by_key(|volley| *volley == crate::Volley::Flash);
        if volley == Some(crate::Volley::Flash) {
            return Some(Alarm { weapon: Weapon::Drone, now: true });
        }
        // How far a blow goes is up to the sword.
        if let Some(weapon) = self.glows_for(mech, |weapon| loud(weapon) && weapon != Weapon::Greatsword) {
            return Some(Alarm { weapon, now: false });
        }
        blow.or(volley.map(|_| Alarm { weapon: Weapon::Drone, now: false })).or(needles)
    }
}

impl crate::Mech {
    /// Whether one of its weapons glows that will hurt a lot in a moment.
    fn winds_up_heavy(&self) -> bool {
        Slot::MOUNTS.into_iter().any(|slot| match self.loadout.weapon(slot) {
            Weapon::Cannon | Weapon::Plasma | Weapon::Shell | Weapon::Scatter => self.weapons[slot.mount()].windup > 0,
            Weapon::Rocket | Weapon::Beam | Weapon::Rail | Weapon::Fan | Weapon::Twin | Weapon::Rifle | Weapon::Swell => {
                self.weapons[slot.mount()].windup > 0
            }
            // It may stay wound for as long as it likes, and only what comes after that counts.
            Weapon::Coil => self.beam.is_some() && !self.winds() && self.weapons[slot.mount()].windup > 0,
            _ => false,
        })
    }
}

/// A heavy shot that is about to be fired at a mech, or is on its way to it.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Heavy {
    /// Whose it is, by [`World::unit`].
    pub by: usize,
    /// From the middle of the mech to where it comes from: the shot, or whoever is winding up.
    pub way: Vec3Fp,
    /// It is in the air, and will hit if nobody changes course.
    pub flies: bool,
}

impl World {
    /// Seconds until this shot strikes this mech if neither changes course, and nothing if it won't in the next
    /// second and a half. What homes on the mech counts for as long as it does. Walls in between don't.
    pub fn on_course(&self, shot: &Projectile, mech: usize) -> Option<Fp> {
        const SOON: Fp = Fp::lit("1.5");
        /// A little more than it takes to touch, because nobody can tell a graze from a hit.
        const ROOM: Fp = Fp::ONE;
        let me = &self.mechs[mech];
        if !me.alive() || self.side(usize::from(shot.owner)) == self.side(mech) {
            return None;
        }
        if shot.target.is_some() {
            let way = shot.position - me.middle();
            let closing = (me.velocity - shot.velocity).dot(way.normalized());
            let seconds = way.length() / closing.max(fp_int(30));
            return (shot.target == Some(mech as u8) && shot.decoy.is_none() && seconds < SOON).then_some(seconds);
        }
        let going = (shot.velocity - me.velocity).scaled(SOON);
        let share = touch(shot.position - me.position, going, Size::MECH, shot.weapon.radius() + ROOM)?;
        Some(crate::math::mul(share, SOON))
    }

    /// Every heavy shot that means this mech, one for each who fires, the nearest first. Missiles have
    /// [`World::threats`].
    pub fn heavy_at(&self, mech: usize) -> Vec<Heavy> {
        /// Damage that makes it one.
        const HEAVY: Fp = fp_int(100);
        let me = &self.mechs[mech];
        if !me.alive() {
            return Vec::new();
        }
        let middle = me.middle();
        let single = |shot: &&Projectile| shot.target.is_none() && self.blow_of(shot).damage >= HEAVY;
        let flying = self.projectiles.iter().filter(single).filter(|shot| self.on_course(shot, mech).is_some());
        let flying = flying.map(|shot| Heavy { by: shot.owner.into(), way: shot.position - middle, flies: true });
        let after_me = |foe: &usize| {
            let other = &self.mechs[*foe];
            other.alive() && other.locked && other.lock_target == Some(mech as u8) && self.side(*foe) != self.side(mech)
        };
        let full = (0..self.mechs.len()).filter(after_me).filter(|foe| self.mechs[*foe].winds_up_heavy());
        let first = self.mechs.len();
        let light = self.battle.iter().flat_map(|battle| battle.troops.iter().enumerate());
        let light = light.filter(|(_, troop)| troop.aims_lance_at(mech)).map(|(index, _)| first + index);
        let winding = full.chain(light).filter(|by| self.side(*by) != self.side(mech));
        let winding = winding.map(|by| Heavy { by, way: self.unit(by).middle() - middle, flies: false });
        let mut all: Vec<Heavy> = flying.chain(winding).collect();
        // Of one who winds up again, what is in the air comes first.
        all.sort_by_key(|heavy| (heavy.by, !heavy.flies, heavy.way.length()));
        all.dedup_by_key(|heavy| heavy.by);
        all.sort_by_key(|heavy| (heavy.way.length(), heavy.by));
        all
    }

    /// Every missile after this mech, the soonest first. None for one that is destroyed.
    pub fn threats(&self, mech: usize) -> Vec<Threat> {
        let me = &self.mechs[mech];
        let after_me = |shot: &&crate::Projectile| shot.weapon == Weapon::Missile && shot.target == Some(mech as u8);
        let mut threats: Vec<_> = (self.projectiles.iter().filter(after_me))
            .filter(|_| me.alive())
            .map(|shot| {
                let way = shot.position - me.middle();
                let closing = (me.velocity - shot.velocity).dot(way.normalized());
                Threat { way, seconds: way.length() / closing.max(fp_int(30)), committed: shot.committed }
            })
            .collect();
        threats.sort_by_key(|threat| threat.seconds);
        threats
    }
}
