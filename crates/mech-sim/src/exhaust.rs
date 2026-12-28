//! What comes out of the engines is dangerous, too: a launch throws back whoever stands behind it, a dash shoves them, and the
//! flame of the afterburner or of a held dash burns and pushes whoever is in it.

use crate::math::{Fp, Vec3Fp, fp_int, mul};
use crate::mech::Mech;
use crate::tuning::Tuning;
use crate::world::{Event, EventKind, World};

/// Ticks from one touch of a flame to the next.
pub(crate) const TOUCH: u32 = 6;
/// How wide it is where it starts, and how much wider with every metre.
const MOUTH: Fp = fp_int(4);
const WIDENS: Fp = Fp::lit("0.35");

/// The cone behind a mech's engines.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Exhaust {
    pub from: Vec3Fp,
    /// Where it blows, of length 1.
    pub way: Vec3Fp,
    pub reach: Fp,
    /// How strong it is, as a share of the afterburner's.
    pub power: Fp,
}

impl Exhaust {
    /// How much of it reaches a body, from 1 at the engines to a third at its end, and 0 outside.
    fn share(&self, middle: Vec3Fp, radius: Fp) -> Fp {
        let gap = middle - self.from;
        let along = gap.dot(self.way);
        if along <= 0 || self.reach <= 0 || along - radius >= self.reach {
            return Fp::ZERO;
        }
        let aside = (gap - self.way.scaled(along)).length() - radius;
        if aside > MOUTH + mul(along, WIDENS) {
            return Fp::ZERO;
        }
        Fp::ONE - (along / self.reach).min(Fp::ONE) * 2 / 3
    }
}

impl Mech {
    /// What its engines throw out behind it, if they burn hard enough to hurt.
    pub fn exhaust(&self, tuning: &Tuning) -> Option<Exhaust> {
        let (way, reach, power) = if self.burn_ticks > 0 {
            (-self.velocity.normalized(), tuning.blast_reach, Fp::ONE)
        } else if self.dashing() {
            (-self.dash_way(), tuning.blast_reach / 2, tuning.blast_dash / 100)
        } else {
            return None;
        };
        // Hot engines throw out more.
        let power = if self.runs_hot(tuning) { mul(power, Fp::ONE + tuning.blast_hot / 100) } else { power };
        let on = tuning.dash_holds > 0 && self.alive() && way != Vec3Fp::ZERO && power > 0;
        on.then_some(Exhaust { from: self.middle(), way, reach, power })
    }
}

impl World {
    pub(crate) fn blow_back(&mut self) {
        if self.tuning.dash_holds == 0 {
            return;
        }
        for index in 0..self.mechs.len() {
            if self.is_harmless(index) {
                continue;
            }
            let tuning = self.rigs[index].body;
            let Some(exhaust) = self.mechs[index].exhaust(&tuning) else { continue };
            // The kick that a launch or a dash begins with.
            let mine = |event: &&Event| event.mech == index;
            let launch = self.events.iter().filter(mine).find_map(|event| match event.kind {
                EventKind::Afterburner { charge } => Some(charge),
                _ => None,
            });
            let dashes = self.events.iter().filter(mine).any(|event| matches!(event.kind, EventKind::QuickBoost { .. }));
            if let Some(charge) = launch {
                // It looks where it launches, whatever it was doing before.
                let mech = &self.mechs[index];
                let way = -crate::mech::look(mech.burn_yaw, mech.burn_pitch);
                let kick = Exhaust { way, power: mul(exhaust.power, charge.max(tuning.burn_weakest / 100)), ..exhaust };
                self.blow(index, kick, (tuning.blast_damage, tuning.blast_impact, tuning.blast_push), true);
            } else if dashes {
                // More of a shove than a blow.
                self.blow(index, exhaust, (tuning.blast_damage / 4, tuning.blast_impact / 2, tuning.blast_push), true);
            } else if (self.tick + index as u32).is_multiple_of(TOUCH) {
                self.blow(index, exhaust, (tuning.blast_burn / 10, Fp::ZERO, tuning.blast_shove / 10), false);
            }
        }
    }

    /// Everybody of the other side in it is hurt and pushed the way it blows. `at_once` is a kick.
    fn blow(&mut self, by: usize, exhaust: Exhaust, (damage, impact, push): (Fp, Fp, Fp), at_once: bool) {
        let side = self.side(by);
        for victim in 0..self.crowd() {
            let unit = self.unit(victim);
            if !unit.alive || unit.side == side {
                continue;
            }
            let share = mul(exhaust.share(unit.middle(), unit.size.radius), exhaust.power);
            if share == 0 || !self.in_sight(exhaust.from, unit.middle()) {
                continue;
            }
            let hit = (mul(damage, share), mul(impact, share));
            let Some((damage, impact)) = self.past_the_shields(victim, 0, exhaust.from, hit) else { continue };
            self.tell(victim, if at_once { EventKind::Blasted { damage, by } } else { EventKind::Singed { damage, by } });
            self.hurt(victim, by, damage, impact, exhaust.way.flat().scaled(mul(push, share)));
        }
    }
}
