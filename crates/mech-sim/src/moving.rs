//! Parts that move with what the mech is doing: a shield in two halves that shuts when it stands, a visor that
//! drops when it aims, air brakes, and scales that lift off hot engines. What each does is in the numbers that
//! [`crate::parts`] gives them. Without such a part all of this stays as it is, and changes nothing.

use crate::math::{Fp, Vec2Fp, approach, fp_int, mul, per_tick, ticks};
use crate::mech::{Mech, forward};
use crate::tuning::{Tuning, param};
use crate::world::{EventKind, World};

/// The cosine of how far round to each side of its body a shut shield reaches.
const COVERS: Fp = Fp::lit("0.34");
/// What it has to lose in one stop to land in its springs, in m/s.
const HARD_STOP: Fp = fp_int(30);
/// Slower than this it has stopped.
const STOPPED: Fp = fp_int(2);
/// Ticks that a visor stays down for with nobody in its view.
const LINGERS: u16 = 24;

/// How the moving parts of a mech stand. Part of the game's state.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct Moving {
    /// How far the two halves of its shield have come together, from 0 to 1.
    pub shut: Fp,
    /// Whether they are on their way together or apart.
    pub shuts: bool,
    /// Ticks that it has held its aim on somebody, up to a little more than its visor takes to drop.
    pub aimed: u16,
    /// What its air brakes have taken off its speed in this stop. More than 0, they are open.
    pub shed: Fp,
    /// Ticks for which a jump still gets the spring of a hard stop.
    pub spring: u16,
}

impl Tuning {
    pub fn has_shield(&self) -> bool {
        self.shield_takes < 100
    }

    pub fn has_visor(&self) -> bool {
        self.visor_range > 100
    }

    pub fn has_air_brakes(&self) -> bool {
        self.stop_brake > 100
    }
}

impl Mech {
    /// What its visor and its scales make of its numbers at the moment.
    pub(crate) fn bend(&self, body: &mut Tuning, weapons: &mut [Tuning]) {
        if self.visor_down(body) {
            body.lock_range = mul(body.lock_range, body.visor_range / 100);
            for weapon in weapons.iter_mut() {
                for spread in [&param::rotary_spread, &param::scatter_spread, &param::volley_spread] {
                    spread.set(weapon, mul(spread.get(weapon), body.visor_spread / 100));
                }
            }
        }
        let kindled = self.kindled(body);
        if kindled > 0 {
            let more = |percent: Fp| Fp::ONE + mul(percent / 100, kindled);
            let (faster, sooner) = (more(body.ember_speed), more(body.ember_sooner));
            for value in [&mut body.boost_speed, &mut body.boost_accel, &mut body.air_accel, &mut body.walk_speed] {
                *value = mul(*value, faster);
            }
            for value in [&mut body.regen_ground, &mut body.regen_boost, &mut body.regen_air] {
                *value = mul(*value, sooner);
            }
            weapons.iter_mut().for_each(|weapon| weapon.sword_reload /= sooner);
        }
        if self.heat > 0 && body.scale_speed > 0 {
            let more = |percent: Fp| Fp::ONE + mul(percent / 100, self.heat);
            let (faster, sooner) = (more(body.scale_speed), more(body.scale_refill));
            for value in [&mut body.boost_speed, &mut body.boost_accel, &mut body.air_accel, &mut body.climb_speed] {
                *value = mul(*value, faster);
            }
            for value in [&mut body.regen_ground, &mut body.regen_boost, &mut body.regen_air] {
                *value = mul(*value, sooner);
            }
        }
    }

    /// How far a furnace has caught that burns the brighter the less is left round it, from 0 to 1. `tuning` is its own.
    pub fn kindled(&self, tuning: &Tuning) -> Fp {
        if tuning.ember_speed == 0 && tuning.ember_sooner == 0 {
            return Fp::ZERO;
        }
        (Fp::ONE - self.armor / tuning.armor_max.max(Fp::ONE)).clamp(Fp::ZERO, Fp::ONE)
    }

    /// Whether it has held its aim for long enough. `tuning` is its own.
    pub fn visor_down(&self, tuning: &Tuning) -> bool {
        tuning.has_visor() && self.moving.aimed >= ticks(tuning.visor_time).max(1)
    }

    /// What is left of a hit that pushes this way, once its shield and its open scales have had their say.
    pub(crate) fn softened(&self, damage: Fp, push: Vec2Fp, tuning: &Tuning) -> Fp {
        // What is meant to end it does, whatever it wears.
        if damage > crate::combat::ENDS {
            return damage;
        }
        let mut damage = damage;
        if tuning.scale_weak > 0 && self.heat > 0 {
            damage = mul(damage, Fp::ONE + mul(tuning.scale_weak / 100, self.heat));
        }
        if self.moving.shut > 0 && -push.normalized().dot(forward(self.body_yaw)) > COVERS {
            damage = mul(damage, Fp::ONE - mul(self.moving.shut, Fp::ONE - tuning.shield_takes / 100));
        }
        damage
    }

    /// The shield comes together once it stands and nobody pushes the stick, and apart as soon as it goes anywhere.
    /// A stagger throws it open.
    pub(crate) fn move_parts(&mut self, pushed: bool, tuning: &Tuning, event: &mut impl FnMut(EventKind)) {
        let burns = self.dashing() || self.burn_ticks > 0;
        if pushed || burns || self.gliding {
            self.moving.shed = Fp::ZERO;
        }
        if !tuning.has_shield() {
            return;
        }
        let speed = self.velocity.length();
        let goes = pushed || burns || self.stagger_ticks > 0;
        let shuts = !goes && speed < if self.moving.shuts { tuning.shield_until } else { tuning.shield_from };
        if shuts != self.moving.shuts {
            self.moving.shuts = shuts;
            event(EventKind::Shield { shut: shuts });
        }
        let step = Fp::ONE / i32::from(ticks(tuning.shield_time).max(1));
        self.moving.shut = approach(self.moving.shut, if shuts { Fp::ONE } else { Fp::ZERO }, step);
    }

    /// How hard it brakes now, out of `rate`: with the stick let go, its calves are open.
    pub(crate) fn air_brakes(&mut self, rate: Fp, let_go: bool, speed: Fp, tuning: &Tuning) -> Fp {
        if !tuning.has_air_brakes() || self.stagger_ticks > 0 {
            return rate;
        }
        if !let_go || self.braced() || speed < STOPPED {
            self.moving.shed = Fp::ZERO;
            return rate;
        }
        let rate = mul(rate, tuning.stop_brake / 100);
        self.moving.shed = (self.moving.shed + per_tick(rate).min(speed)).min(fp_int(1_000));
        if self.moving.shed >= HARD_STOP {
            self.moving.spring = ticks(tuning.stop_spring);
        }
        rate
    }

    /// How fast it leaves the ground. A jump straight out of a hard stop takes the spring of it along.
    pub(crate) fn jump_speed(&mut self, tuning: &Tuning) -> Fp {
        let sprung = std::mem::take(&mut self.moving.spring) > 0;
        self.moving.shed = Fp::ZERO;
        if sprung { mul(tuning.jump_speed, tuning.stop_jump / 100) } else { tuning.jump_speed }
    }
}

impl World {
    /// Counts for how long this one has held its aim on somebody.
    pub(crate) fn work_visor(&mut self, index: usize) {
        let own = self.rigs[index].body;
        if !own.has_visor() {
            return;
        }
        let mech = &self.mechs[index];
        let needs = ticks(own.visor_time).max(1);
        let thrown = mech.dashing() || mech.burn_ticks > 0 || mech.stagger_ticks > 0;
        let was_down = mech.visor_down(&own);
        // As far as it sees with the visor down, whether it is or not.
        let range = if was_down { own.lock_range } else { mul(own.lock_range, own.visor_range / 100) };
        let sees = |target: usize| self.sees_to(index, target, own.lock_cone, range).is_some();
        let holds = !thrown && (mech.lock_target.is_some_and(|target| sees(usize::from(target))) || (0..self.crowd()).any(sees));
        let aimed = match (thrown, holds) {
            (true, _) => 0,
            (_, true) if was_down => needs + LINGERS,
            (_, true) => mech.moving.aimed + 1,
            _ => mech.moving.aimed.saturating_sub(1),
        };
        self.mechs[index].moving.aimed = aimed;
        let down = aimed >= needs;
        if down != was_down {
            self.tell(index, EventKind::Visor { down });
        }
    }
}
