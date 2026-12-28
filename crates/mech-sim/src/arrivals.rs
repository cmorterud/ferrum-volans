//! How whoever joins a mission late gets there. Nobody appears where the player can see it happen: they come flying in
//! on their engines, from so far off that only those can be seen, or from behind something.
//!
//! While they are on their way nothing they pass is in it, and they do nothing but fly. They can be shot down.

use crate::arena::Place;
use crate::math::{Fp, FpWide, Vec2Fp, Vec3Fp, fp_int, wide_mul};
use crate::mech::{Input, Mech, forward};
use crate::places::umbra;
use crate::world::{Checksum, World};

/// Somebody on the way in, by [`World::unit`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Arrival {
    pub unit: usize,
    from: Vec3Fp,
    to: Vec3Fp,
    /// What it still has of its speed when it is there.
    speed: Vec3Fp,
    pub began: u32,
    pub takes: u16,
    /// It comes with its feet down and not lying in the flame of its afterburner.
    pub upright: bool,
}

/// What a way in is like, besides where it ends.
pub(crate) struct Path {
    /// Where it may begin: see [`WAYS`].
    pub ways: &'static [[i32; 3]],
    /// Ticks that it takes at least.
    pub shortest: i32,
    /// How fast it is, on average.
    pub fast: Fp,
    pub upright: bool,
}

impl Default for Path {
    fn default() -> Self {
        Self { ways: &WAYS, shortest: SHORTEST, fast: FAST, upright: false }
    }
}

/// This far from the player nobody sees more of a mech than the light of its engines.
pub const FAR: Fp = fp_int(700);
/// Where they come from, from where they are going: how far behind that, to the right of it, and up. The first that
/// nothing is in the way of.
pub(crate) const WAYS: [[i32; 3]; 8] =
    [[900, 0, 420], [820, 480, 360], [820, -480, 360], [500, 0, 850], [0, 850, 500], [0, -850, 500], [900, 0, 60], [0, 0, 1_000]];
/// How fast they go on the way, on average. They are fastest at first, and brake all the way.
const FAST: Fp = fp_int(370);
/// And at least so many ticks, however near that is.
const SHORTEST: i32 = 50;

impl Arrival {
    /// Where it is so many ticks after it set out, and how fast.
    fn at(&self, ticks: u32) -> (Vec3Fp, Vec3Fp) {
        let left = Fp::ONE - Fp::from_num(ticks.min(u32::from(self.takes))) / i32::from(self.takes);
        let (way, seconds) = (self.from - self.to, Fp::from_num(self.takes) / 60);
        let place = self.to + way.scaled(left * left) - self.speed.scaled(seconds * left * (Fp::ONE - left));
        let speed = way.scaled(-left * 2 / seconds) + self.speed.scaled(Fp::ONE - left * 2);
        (place, if left == 0 { self.speed } else { speed })
    }

    /// The same for whoever draws it.
    pub fn place(&self, ticks: u32) -> Vec3Fp {
        self.at(ticks).0
    }

    pub(crate) fn add_to(&self, sum: &mut Checksum) {
        let Self { unit, from, to, speed, began, takes, upright } = self;
        sum.add((*unit as i64) << 48 | i64::from(*began) << 16 | i64::from(*takes));
        [from, to, speed].into_iter().for_each(|value| sum.vec3(*value));
        if *upright {
            sum.add(1);
        }
    }
}

impl World {
    /// Everybody who is on the way in.
    pub fn arrivals(&self) -> &[Arrival] {
        &self.arrivals
    }

    /// Whether this one is.
    pub fn arrives(&self, unit: usize) -> bool {
        self.arrivals.iter().any(|arrival| arrival.unit == unit)
    }

    /// Sends somebody who has just been put down at `to` out again, to come from far off and still have this `speed`
    /// when they are there. `yaw` is the way they face. Says where they begin. Only a mission does this.
    pub(crate) fn come_flying(&mut self, unit: usize, to: Vec3Fp, yaw: u16, speed: Vec3Fp) -> Option<Vec3Fp> {
        self.mission.as_ref()?;
        let from = if self.gnomon().is_some() { umbra::door(to) } else { self.door(to) };
        let from = from.or_else(|| self.through_the_hole(to)).or_else(|| self.way_here(to, yaw, &WAYS))?;
        self.set_out(unit, from, to, speed, &Path::default());
        Some(from)
    }

    /// Has somebody begin a way in, and says how many ticks it takes.
    pub(crate) fn set_out(&mut self, unit: usize, from: Vec3Fp, to: Vec3Fp, speed: Vec3Fp, path: &Path) -> u16 {
        let takes = ((from - to).length() / path.fast * 60).to_num::<i32>().max(path.shortest) as u16;
        self.arrivals.retain(|arrival| arrival.unit != unit);
        self.arrivals.push(Arrival { unit, from, to, speed, began: self.tick, takes, upright: path.upright });
        takes
    }

    /// Has somebody fly on from where they are to where they are to stand, about so fast.
    pub(crate) fn set_down(&mut self, unit: usize, to: Vec3Fp, fast: Fp) {
        let from = self.unit(unit).position;
        let takes = ((from - to).length() / fast * 60).to_num::<i32>().max(SHORTEST) as u16;
        self.arrivals.retain(|arrival| arrival.unit != unit);
        self.arrivals.push(Arrival { unit, from, to, speed: Vec3Fp::ZERO, began: self.tick, takes, upright: false });
    }

    /// Has a full mech that was just put at its start in the middle of a mission come there from far off.
    pub(crate) fn arrive(&mut self, mech: usize, yaw: u16) {
        /// What it keeps of its speed in open space.
        const KEEPS: Fp = fp_int(60);
        // A rival with a way of their own is on it already.
        if self.mission.is_none() || mech == 0 || self.arrives(mech) {
            return;
        }
        // It falls the last of the way, as an ace does everywhere.
        if self.mechs[mech].grounded {
            self.drop_in(mech);
        }
        let Mech { position, velocity, .. } = self.mechs[mech];
        let speed = if self.arena.space.is_some() { Vec3Fp::ZERO.with_flat(forward(yaw).scaled(KEEPS)) } else { velocity };
        let Some(from) = self.come_flying(mech, position, yaw, speed) else { return };
        (self.mechs[mech].position, self.mechs[mech].grounded) = (from, false);
        // An ace holds their fire until they are there.
        let takes = self.arrivals.last().map_or(0, |arrival| arrival.takes);
        self.rivals.iter_mut().filter(|rival| rival.mech == mech).for_each(|rival| rival.arrives += takes);
    }

    /// Where whoever is to be at `to` can come from without being seen before.
    pub(crate) fn way_here(&self, to: Vec3Fp, yaw: u16, ways: &[[i32; 3]]) -> Option<Vec3Fp> {
        /// Out of the ground, for whoever stands on it.
        const OFF: Fp = fp_int(10);
        let me = self.mechs[0].middle();
        let ahead = forward(yaw);
        let right = Vec2Fp::new(-ahead.z, ahead.x);
        // Inside a colony or a ship there is no sky to come from.
        let shut_in = matches!(self.arena.place, Place::Bulkhead | Place::Candlemas);
        let clear = |from: &Vec3Fp| {
            let off = Vec3Fp::up(OFF);
            let inside = from.x.abs().max(from.z.abs()) < self.arena.half && from.y < self.arena.ceiling;
            (inside || !shut_in) && self.first_touch(to + off, *from - to).is_none()
        };
        let ways = |share: i32| {
            ways.iter().map(move |[back, side, up]| {
                let (back, side, up) = (*back, *side, *up);
                let flat = ahead.scaled(fp_int(-back)) + right.scaled(fp_int(side));
                to + Vec3Fp::up(fp_int(up) * share / 4).with_flat(flat.scaled(Fp::from_num(share) / 4))
            })
        };
        let open: Vec<Vec3Fp> = [4, 5, 3, 2].into_iter().flat_map(ways).filter(clear).collect();
        let far = |from: &Vec3Fp| (*from - me).length_squared();
        let unseen = |from: &&Vec3Fp| far(from) > wide_mul(FAR, FAR) || !self.in_sight(me, **from + Vec3Fp::up(OFF));
        // Or at least from as far as it can be.
        open.iter()
            .find(unseen)
            .or_else(|| open.iter().max_by_key(|from| far(from)))
            .copied()
            .filter(|from| far(from) > FpWide::ZERO)
    }

    /// Moves everybody who is on the way in on to where they are now. Whoever was shot down on it isn't any more.
    pub(crate) fn fly_them_in(&mut self, inputs: &[Input]) {
        if self.arrivals.is_empty() {
            return;
        }
        let mut arrivals = std::mem::take(&mut self.arrivals);
        let (tick, first) = (self.tick, self.mechs.len());
        arrivals.retain(|arrival| {
            let since = (tick + 1).saturating_sub(arrival.began);
            let (place, speed) = arrival.at(since);
            let there = since >= u32::from(arrival.takes);
            if let Some(mech) = self.mechs.get_mut(arrival.unit) {
                if !mech.alive() {
                    return false;
                }
                (mech.position, mech.velocity, mech.grounded) = (place, speed, false);
                // On its afterburner all the way.
                (mech.burn_yaw, mech.burn_pitch) = (inputs[arrival.unit].yaw, 0);
                mech.burn_ticks = if there || arrival.upright { 0 } else { 3 };
            } else if let Some(troop) = self.battle.as_mut().and_then(|battle| battle.troops.get_mut(arrival.unit - first)) {
                if !troop.alive() {
                    return false;
                }
                (troop.position, troop.velocity, troop.grounded) = (place, speed, false);
            }
            !there
        });
        self.arrivals = arrivals;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Bot, EventKind, Loadout, MissionKind, Pilot, Tuning};

    #[test]
    fn it_begins_far_off_and_ends_where_it_should_as_fast_as_it_should() {
        let (from, to, speed) = (Vec3Fp::ints(200, 900, -1_400), Vec3Fp::ints(20, 120, -600), Vec3Fp::ints(0, -75, 0));
        let arrival = Arrival { unit: 3, from, to, speed, began: 0, takes: 160, upright: false };
        let near = |a: Vec3Fp, b: Vec3Fp, room: i32| (a - b).length() < room;
        assert!(near(arrival.at(0).0, from, 1) && near(arrival.at(160).0, to, 1));
        assert_eq!(arrival.at(160).1, speed);
        for tick in 0..160 {
            let ((a, fast), (b, _)) = (arrival.at(tick), arrival.at(tick + 1));
            let step = (b - a).length() * 60;
            assert!((step - fast.length()).abs() < 12, "{tick}: {step} at {fast:?}");
        }
    }

    /// Flies missions with these seeds, and says how many came late in all of them. Nobody may be seen to appear nearer
    /// than `least`.
    fn everybody_flies_in(kind: MissionKind, seeds: std::ops::Range<u32>, least: i32) -> usize {
        let mut came = 0;
        for seed in seeds {
            let mut world = World::for_mission(kind, Tuning::default(), Loadout::default(), Loadout::default());
            let mut pilot = Pilot::new(seed);
            let mut bots: Vec<Bot> = (1..world.mechs.len() as u32).map(|mech| Bot::new(seed + 50 * mech, 0x8000)).collect();
            let mut before: Vec<Option<Vec3Fp>> = Vec::new();
            while world.mission.as_ref().unwrap().outcome.is_none() && world.tick < 240 * 60 {
                let mut inputs = vec![pilot.think(&world)];
                inputs.extend(bots.iter_mut().enumerate().map(|(index, bot)| bot.think(&world, index + 1)));
                world.step(&inputs);
                let me = world.mechs[0].middle();
                let new = |unit: usize| world.events.iter().any(|event| (event.mech, event.kind) == (unit, EventKind::Respawned));
                let now: Vec<Option<Vec3Fp>> = (1..world.first_fixture())
                    .map(|unit| Some(world.unit(unit)).filter(|unit| unit.alive).map(|unit| unit.position))
                    .collect();
                for (index, at) in now.iter().enumerate() {
                    let (unit, was) = (index + 1, before.get(index).copied().flatten());
                    let Some(at) = *at else { continue };
                    let far = (at - me).length();
                    match was.filter(|_| !new(unit)) {
                        // Never further in one tick than an afterburner gets anybody.
                        Some(was) => assert!(
                            (at - was).length() < 32,
                            "{kind:?} {seed}: {unit} jumps from {was:?} to {at:?} in tick {}",
                            world.tick
                        ),
                        None if world.tick > 1 => {
                            came += 1;
                            assert!(world.arrives(unit), "{kind:?} {seed}: {unit} just stands at {at:?} in tick {}", world.tick);
                            assert!(
                                far > least || !world.in_sight(me, at + Vec3Fp::up(fp_int(10))),
                                "{kind:?} {seed}: {unit} appears {far} away at {at:?}, seen from {me:?} in tick {}",
                                world.tick
                            );
                        }
                        None => {}
                    }
                }
                before = now;
            }
        }
        came
    }

    #[test]
    fn nobody_appears_out_of_thin_air_on_the_way_to_the_rocket_and_up_on_it() {
        assert!(everybody_flies_in(MissionKind::Liftoff, 0..3, 700) > 90);
    }

    #[test]
    fn nor_in_the_fortress_on_the_coast() {
        assert!(everybody_flies_in(MissionKind::Landfall, 0..4, 700) > 60);
    }

    #[test]
    fn nor_in_the_fortress_that_falls() {
        assert!(everybody_flies_in(MissionKind::Perigee, 0..4, 700) > 60);
    }

    #[test]
    fn nor_under_the_cable() {
        assert!(everybody_flies_in(MissionKind::Rearguard, 0..3, 700) > 60);
    }

    #[test]
    fn nor_in_the_colony() {
        assert!(everybody_flies_in(MissionKind::Blowout, 0..4, 550) > 30);
    }
}
