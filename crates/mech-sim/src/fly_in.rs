//! How a mech comes into a fight that it flew to: down on its afterburner, and to a halt where it would have stood.
//! Only whoever shows the flight there asks for it. A fight without one starts with everybody on their feet.

use crate::math::{Fp, Vec3Fp, fp_int, mul};
use crate::mech::{Input, forward, look};
use crate::world::World;

/// How long it still burns, in ticks.
const BURNS: u16 = 26;
/// How steeply it comes down, and from how high: first long and low, then steeper.
const WAYS: [(i16, i32); 3] = [(-3_600, 34), (-5_200, 52), (-7_600, 76)];
/// How far from its place it may come to a halt, and how long that may take.
const NEAR: Fp = fp_int(26);
const TAKES: usize = 170;

impl World {
    /// Lets the mechs that stand at their starts come down there in flight, all of them in the same way. If there is no
    /// clear way for the first, they fall from above, like an ace. In space, and where the fight itself begins in the
    /// air, nothing is changed.
    pub fn fly_in(&mut self, mechs: &[usize]) {
        let Some(first) = mechs.first() else { return };
        if self.tick > 0 || self.arena.space.is_some() || !self.stands(*first) {
            return;
        }
        let found = WAYS.into_iter().find_map(|way| self.clear_way(*first, way));
        for mech in mechs {
            match found {
                Some((from, way)) if self.may_come(*mech, from) => self.put_in_flight(*mech, from, way),
                _ => self.drop_in(*mech),
            }
        }
    }

    /// Whether it stands still, with something under its feet.
    fn stands(&self, mech: usize) -> bool {
        let mech = &self.mechs[mech];
        let below = || self.first_touch(mech.position + Vec3Fp::up(Fp::ONE), Vec3Fp::up(-Fp::ONE * 2)).is_some();
        mech.velocity == Vec3Fp::ZERO && mech.tanks.is_none() && (mech.grounded || below())
    }

    /// Where a mech has to come from, seen from its start, to come to a halt there, if nothing is in its way.
    fn clear_way(&self, mech: usize, way: (i16, i32)) -> Option<(Vec3Fp, i16)> {
        let ahead = Vec3Fp::ZERO.with_flat(forward(self.mechs[mech].aim_yaw));
        let mut back = fp_int(210);
        for _ in 0..3 {
            let from = Vec3Fp::up(fp_int(way.1)) - ahead.scaled(back);
            if !self.may_come(mech, from) {
                return None;
            }
            let past = self.tried(mech, from, way.0)?;
            let far = past.dot(ahead);
            if far.abs() < NEAR {
                return Some((from, way.0));
            }
            back += far;
        }
        None
    }

    /// Whether nothing stands between there and its start.
    fn may_come(&self, mech: usize, from: Vec3Fp) -> bool {
        let chest = self.mechs[mech].position + Vec3Fp::up(fp_int(9));
        let half = self.arena.half - fp_int(12);
        let at = chest + from;
        let clear = |from: Vec3Fp, to: Vec3Fp| self.first_touch(from, to - from).is_none();
        at.x.abs() < half && at.z.abs() < half && at.y < self.arena.ceiling && clear(at, chest)
    }

    /// Flies it in a copy of this world, with nobody doing anything. Says how far past its start it stops, and nothing
    /// if it runs into something or is hurt.
    fn tried(&self, mech: usize, from: Vec3Fp, way: i16) -> Option<Vec3Fp> {
        let mut world = self.clone();
        // Nobody else matters for this.
        world.battle = None;
        world.put_in_flight(mech, from, way);
        let start = self.mechs[mech].position;
        let still: Vec<Input> =
            self.mechs.iter().map(|mech| Input { yaw: mech.aim_yaw, pitch: mech.aim_pitch, ..Input::default() }).collect();
        for tick in 0..TAKES {
            world.step(&still);
            let now = &world.mechs[mech];
            let hit = world.events.iter().any(|event| {
                event.mech == mech && matches!(event.kind, crate::EventKind::HitWall { .. } | crate::EventKind::Hit { .. })
            });
            // Nor may it touch down while it still burns.
            let early = now.grounded && tick < usize::from(BURNS);
            if hit || early || !now.alive() || now.armor < self.mechs[mech].armor {
                return None;
            }
            if now.grounded && now.velocity.length() < Fp::ONE {
                let off = now.position - start;
                // On a roof or in a hole it isn't where it should be.
                return (off.y.abs() < fp_int(3)).then_some(off);
            }
        }
        None
    }

    fn put_in_flight(&mut self, mech: usize, from: Vec3Fp, way: i16) {
        let speed = mul(self.tuning_of(mech).burn_speed, self.tuning_of(mech).burn_weakest / 100);
        let mech = &mut self.mechs[mech];
        mech.position = mech.position + from;
        mech.velocity = look(mech.aim_yaw, way).scaled(speed);
        (mech.grounded, mech.coasting, mech.boosting) = (false, true, true);
        (mech.burn_ticks, mech.charge, mech.burn_yaw, mech.burn_pitch) = (BURNS, Fp::ZERO, mech.aim_yaw, way);
    }
}
