//! Flies the mission through the dead fleet the way a person might: from one shadow to the next, down the barrel of the
//! cannon right after it has fired, and then across the ships with its beam.

use crate::gnomon::{Gnomon, Phase, SHIPS};
use crate::math::{Fp, Vec3Fp, angle_of, fp_int, mul, ticks, turn_per_tick, turn_toward, yaw_of};
use crate::mech::{Buttons, Input};
use crate::mission::Objective;
use crate::pilot::Pilot;
use crate::places::umbra::{BREECH, LEVEL, MOUTH, MUZZLE, SEAT};
use crate::space::steer;
use crate::world::World;

impl Gnomon {
    /// Ticks until it burns next, if it does.
    fn fires_in(&self, world: &World) -> u16 {
        match self.phase {
            Phase::Rests => self.left + ticks(world.tuning.gnomon_gathers),
            Phase::Gathers => self.left,
            Phase::Burns => 0,
            Phase::Spent => u16::MAX,
        }
    }
}

impl Pilot {
    /// Everything about this mission but the duel in it.
    pub(crate) fn prowl(&mut self, world: &World, goal: Objective) -> Input {
        let gnomon = world.gnomon().expect("only this mission has these goals");
        let mech = &world.mechs[0];
        let at = mech.middle();
        match goal {
            Objective::Bore => {
                let begins = MOUTH + Vec3Fp::ints(0, 0, 500);
                let end = Vec3Fp::ints(0, LEVEL, BREECH - 150);
                let aside = (at - begins).x.abs().max((at - begins).y.abs());
                let lined_up = aside < 40 || at.z < MUZZLE;
                let far = (begins - at).length() + (end - begins).length();
                let time = far / 390 + Fp::lit("1.8");
                // Or there is no more to wait for: it has only just fired.
                let now = gnomon.phase == Phase::Rests && gnomon.left + 40 > gnomon.whole && at.z < 200;
                let waits = gnomon.fires_in(world) < ticks(time) && !now;
                if at.z > MUZZLE && mech.burn_ticks == 0 && mech.charge == 0 && waits && !self.stubborn {
                    return self.hide(world, gnomon);
                }
                // Its feet are what it steers.
                let to = if lined_up || at.z < begins.z + fp_int(160) && aside < 90 { end } else { begins };
                self.burn_to(world, to - Vec3Fp::up(fp_int(8)), at.z > MUZZLE + 200)
            }
            Objective::Seat => {
                let hole = Vec3Fp::ints(0, LEVEL, BREECH - 156);
                let off = at - hole;
                let to = if at.y > LEVEL + 268 {
                    SEAT + Vec3Fp::up(fp_int(10))
                } else if off.x.abs().max(off.z.abs()) < 20 {
                    hole + Vec3Fp::up(fp_int(330))
                } else {
                    Vec3Fp { y: at.y, ..hole }
                };
                let gap = to - at;
                let way = if gap.length() > 40 { gap.normalized() } else { gap.scaled(Fp::ONE / 40) };
                steer(self.facing(0x8000, 0), way)
            }
            Objective::Fire => self.shoot_the_ships(world, gnomon),
            _ => self.hide(world, gnomon),
        }
    }

    fn facing(&mut self, yaw: u16, pitch: i16) -> Input {
        let most = turn_per_tick(fp_int(150));
        self.yaw = turn_toward(self.yaw, yaw, most);
        self.pitch = (i32::from(self.pitch) + (i32::from(pitch) - i32::from(self.pitch)).clamp(-most, most)) as i16;
        Input { yaw: self.yaw, pitch: self.pitch, ..Input::default() }
    }

    /// From shelter to shelter, as far ahead as there is time for.
    fn hide(&mut self, world: &World, gnomon: &Gnomon) -> Input {
        /// How far a mech gets in a second of a dash and of plain flight, less what it takes to get going.
        const DASHES: Fp = fp_int(135);
        const FLIES: Fp = fp_int(62);
        let mech = &world.mechs[0];
        let at = mech.middle();
        let look = yaw_of((MOUTH - at).flat());
        let still = self.facing(look, 0);
        let safe = world.in_its_light(at) == Some(false);
        self.looks_in = self.looks_in.saturating_sub(1);
        if gnomon.phase == Phase::Burns || gnomon.shots == 0 {
            if safe || gnomon.shots == 0 {
                return still;
            }
            self.looks_in = 0;
        }
        if self.looks_in == 0 || self.to.is_none() {
            self.looks_in = 12;
            let left = Fp::from_num(gnomon.fires_in(world)) / 60;
            // How long the tank lasts for a dash.
            let dashes = (mech.energy / 60).min(left);
            let reach = mul(DASHES, dashes) + mul(FLIES, left - dashes);
            let far = |to: &Vec3Fp| (*to - at).length();
            let ahead = gnomon.shelters().map(|(_, to)| to).filter(|to| !self.stubborn && far(to) < reach);
            let ahead = ahead.min_by_key(|to| to.z).filter(|to| to.z < at.z + fp_int(30));
            self.to = if self.stubborn {
                Some(MOUTH)
            } else {
                ahead.or_else(|| gnomon.shelters().map(|(_, to)| to).filter(|_| !safe).min_by_key(far)).or(self.to)
            };
        }
        let Some(to) = self.to else { return still };
        let gap = to - at;
        if gap.length() < 14 {
            return still;
        }
        let next = world.arena.way_round(at, to);
        let way = world.arena.feel_ahead(&world.props, at, next, fp_int(60), 0);
        let way = if gap.length() > 50 { way } else { way.scaled(gap.length() / 50) };
        let input = steer(still, way);
        let whole = world.tuning_of(0).energy_max;
        self.climbs = if self.climbs { mech.energy > whole / 12 } else { mech.energy > whole / 3 };
        if gap.length() > 110 && self.climbs {
            Input { buttons: input.buttons.with(Buttons::QUICK_BOOST), ..input }
        } else {
            input
        }
    }

    /// Fills the cannon, lets go on the flagship, and drags the beam across the others for as long as it burns.
    fn shoot_the_ships(&mut self, world: &World, gnomon: &Gnomon) -> Input {
        let seat = gnomon.seat.as_ref().expect("it sits there");
        let ways = (0..SHIPS.len()).filter(|ship| seat.cut[*ship].is_none()).filter_map(|ship| gnomon.ship_at(ship, world.tick));
        let ways: Vec<Vec3Fp> = ways.map(|at| (at - MOUTH).normalized()).collect();
        let nearest = ways.iter().min_by_key(|way| (**way - seat.way).length());
        let way = if seat.cut[0].is_none() { ways.first() } else { nearest };
        let Some(&way) = way else { return self.facing(0x8000, 0) };
        let on_it = (way - seat.way).length() < Fp::lit("0.02");
        let input = self.facing(yaw_of(way.flat()), angle_of(way.flat().length(), way.y) as i16);
        let holds = seat.burning == 0 && !(seat.charge == Fp::ONE && on_it);
        if holds { Input { buttons: input.buttons.with(Buttons::RIGHT_HAND), ..input } } else { input }
    }
}
