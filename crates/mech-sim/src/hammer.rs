//! The hammers: a spring over each fist. Held, the springs are drawn back, and stay so for as long as their mech
//! likes. Let go, it leaps at its target, and at the end of that, or as soon as it is near enough, both
//! hammers go off. They hit so hard that the air in front of them bursts too: whoever stands in it is thrown
//! back, and shots are swept out of it.

use crate::beam::LET_GO;
use crate::combat::{Weapon, degrees, lead};
use crate::loadout::{Rig, Slot};
use crate::math::{Fp, Vec3Fp, cos_sin, fp_int, mul, radians_per_tick, ticks};
use crate::mech::{Mech, forward, look};
use crate::units::Unit;
use crate::world::{EventKind, World};

/// Let go with less than this in the springs, nothing happens.
const LEAST: Fp = Fp::lit("0.25");
/// This near, from the outside of the body, the hammers themselves reach it.
const ARMS: Fp = fp_int(9);
/// What is left of the harm at the far end of the burst.
const FAR_END: Fp = Fp::lit("0.35");

impl Mech {
    /// How far its springs are drawn, from 0 to 1, if it has any and they are.
    pub fn drawn(&self, rig: &Rig) -> Option<Fp> {
        let (mount, own) = (&self.weapons[Slot::RightHand.mount()], &rig.weapons[Slot::RightHand.mount()]);
        if self.loadout.weapon(Slot::RightHand) != Weapon::Hammer || mount.windup == 0 {
            return None;
        }
        let share = Fp::ONE - Fp::from_num(mount.windup - 1) / i32::from(ticks(own.hammer_draw).max(1));
        Some(share.clamp(Fp::ZERO, Fp::ONE))
    }

    /// Whether it is on its way at somebody, hammers first.
    pub fn leaps(&self) -> bool {
        self.loadout.weapon(Slot::RightHand) == Weapon::Hammer && self.weapons[Slot::RightHand.mount()].left > 0
    }
}

impl World {
    /// While they are drawn, `windup` counts down to 1 and stays there. Let go, `left` is what remains of the leap.
    pub(crate) fn swing_hammers(&mut self, index: usize, slot: Slot, pulled: bool) {
        let tuning = self.rigs[index].weapons[slot.mount()];
        let drawn = self.mechs[index].drawn(&self.rigs[index]);
        let mech = &mut self.mechs[index];
        let mount = &mut mech.weapons[slot.mount()];
        // The afterburner needs both arms at its sides.
        if mech.charging || mech.burn_ticks > 0 {
            (mount.windup, mount.left) = (0, 0);
            return;
        }
        let Some(drawn) = drawn else {
            if pulled && mount.wait == 0 {
                mount.windup = ticks(tuning.hammer_draw).max(1) + 1;
                self.tell(index, EventKind::Primed { mount: slot.mount() as u8 });
            }
            return;
        };
        if mount.left == 0 {
            if pulled {
                mount.windup = (mount.windup - 1).max(1);
                return;
            }
            if drawn < LEAST {
                (mount.windup, mount.wait) = (0, LET_GO / 2);
                return;
            }
            mount.left = ticks(tuning.hammer_leap).max(1);
            mount.wait = mount.left + ticks(tuning.hammer_reload).max(1);
            let way = self.leap_toward(index);
            let mech = &mut self.mechs[index];
            mech.velocity = way.scaled(mul(tuning.hammer_speed, (Fp::ONE + drawn) / 2));
            (mech.quick_ticks, mech.dash_ticks) = (0, 0);
            self.tell(index, EventKind::Leapt { direction: way });
            return;
        }
        mount.left -= 1;
        let last = mount.left == 0;
        let want = self.leap_toward(index);
        let mech = &mut self.mechs[index];
        let way = mech.velocity.normalized().turned_toward(want, radians_per_tick(tuning.hammer_turn));
        mech.velocity = way.scaled(mul(tuning.hammer_speed, (Fp::ONE + drawn) / 2));
        if last || self.within_arms(index) {
            self.hammer_down(index, slot, drawn);
        }
    }

    /// Where the leap goes: to where its target will be, or else the way it looks.
    fn leap_toward(&self, index: usize) -> Vec3Fp {
        let tuning = &self.rigs[index].weapons[Slot::RightHand.mount()];
        let mech = &self.mechs[index];
        let middle = mech.middle();
        let near = |unit: &Unit| unit.alive && (unit.middle() - middle).length() < tuning.hammer_seeks;
        let prey = mech.lock_target.map(|target| self.unit(usize::from(target))).filter(near);
        let way = match prey {
            Some(unit) => (lead(middle, &unit, tuning.hammer_speed) - middle).normalized(),
            None => look(mech.aim_yaw, mech.aim_pitch),
        };
        // From the ground it goes over what lies about, and never into it.
        let least = if mech.grounded { Fp::lit("0.04") } else { way.y };
        if way == Vec3Fp::ZERO {
            Vec3Fp::ZERO.with_flat(forward(mech.body_yaw))
        } else {
            Vec3Fp { y: way.y.max(least), ..way }.normalized()
        }
    }

    fn within_arms(&self, index: usize) -> bool {
        let (middle, side) = (self.mechs[index].middle(), self.side(index));
        self.units().any(|(_, unit)| unit.alive && unit.side != side && reach_of(&unit, middle) < ARMS)
    }

    /// Both hammers go off, and the air in front of them.
    fn hammer_down(&mut self, index: usize, slot: Slot, drawn: Fp) {
        let tuning = self.rigs[index].weapons[slot.mount()];
        let reach = mul(tuning.hammer_reach, drawn);
        let mech = &mut self.mechs[index];
        let mount = &mut mech.weapons[slot.mount()];
        (mount.windup, mount.left) = (0, 0);
        let way = mech.velocity.normalized();
        mech.velocity = mech.velocity.scaled(Fp::lit("0.25"));
        let (middle, side) = (mech.middle(), self.side(index));
        self.tell(index, EventKind::Hammered { at: middle + way.scaled(fp_int(7)), direction: way, reach });
        let (edge, _) = cos_sin(degrees(tuning.hammer_arc / 2) as u16);
        let ahead = |to: Vec3Fp| to.normalized().dot(way) >= edge;
        for victim in 0..self.crowd() {
            let unit = self.unit(victim);
            let gap = reach_of(&unit, middle);
            let to = unit.middle() - middle;
            if !unit.alive
                || unit.side == side
                || gap >= reach.max(ARMS)
                || !(gap < ARMS || ahead(to))
                || !self.in_sight(middle, unit.middle())
            {
                continue;
            }
            // All of it from the hammers, and less and less from the air.
            let far = ((gap - ARMS) / (reach - ARMS).max(Fp::ONE)).clamp(Fp::ZERO, Fp::ONE);
            let share = mul(drawn, Fp::ONE - mul(far, Fp::ONE - FAR_END));
            let flat = if to.flat() == crate::math::Vec2Fp::ZERO { way.flat() } else { to.flat() }.normalized();
            let at = unit.middle() - Vec3Fp::ZERO.with_flat(flat.scaled(unit.size.radius));
            self.sear(
                victim,
                index,
                Weapon::Hammer,
                at,
                mul(tuning.hammer_damage, share),
                mul(tuning.hammer_impact, share),
                flat.scaled(mul(tuning.hammer_push, share)),
            );
        }
        // What stands about in front of it breaks.
        self.blast_props(
            middle + way.scaled(reach / 2),
            reach / 2 + fp_int(4),
            mul(tuning.hammer_damage, drawn) * 2,
            index,
            None,
        );
        self.strike_landmarks(index, way.flat().normalized(), reach, false);
        self.sweep_away(middle, reach.max(ARMS), side, ahead);
    }

    /// Blows metal out of the air.
    pub(crate) fn sweep_away(&mut self, middle: Vec3Fp, reach: Fp, side: u8, ahead: impl Fn(Vec3Fp) -> bool) {
        let mut swept = Vec::new();
        for (place, shot) in self.projectiles.iter().enumerate() {
            let to = shot.position - middle;
            if shot.weapon.is_metal() && self.side(usize::from(shot.owner)) != side && to.length() < reach && ahead(to) {
                swept.push(place);
            }
        }
        for place in swept.into_iter().rev() {
            let shot = self.projectiles.remove(place);
            self.tell(usize::from(shot.owner), EventKind::Burst { id: shot.id, weapon: shot.weapon, at: shot.position });
        }
    }
}

/// From there to the outside of a body.
fn reach_of(unit: &Unit, from: Vec3Fp) -> Fp {
    let to = unit.middle() - from;
    let height = (to.y.abs() - unit.size.height / 2).max(Fp::ZERO);
    let flat = (to.flat().length() - unit.size.radius).max(Fp::ZERO);
    crate::math::Vec2Fp::new(flat, height).length()
}
