//! What is on its way to a mech, for warning whoever is in it.

use crate::math::{Fp, Vec3Fp};
use crate::{Weapon, World, fp_int};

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

impl World {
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
