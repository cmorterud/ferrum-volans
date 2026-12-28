//! A place that falls: how high it still is, what breaks off it on the way, and the fire of the engines that drive
//! it down. In the end only its head falls on, with the heart in it.
//!
//! The main engines burn by turns. While one does, its armor is shut and its fire reaches far behind it. Then it has to
//! draw breath, and stands open for a moment. That is when it can be broken, with one or two good hits. Once both are,
//! fire rolls through the ship from the stern on, and all that holds it together goes round whoever flies ahead of that.
//!
//! The place stands still in the arena and the planet comes nearer, so everything here that moves does so
//! against the ship.

use crate::arena::Place;
use crate::fixtures::{Fixture, FixtureKind};
use crate::math::{Fp, Vec2Fp, Vec3Fp, cos_sin, fp_int, mul, per_tick, ticks, wide_mul};
use crate::mech;
use crate::mission::{Mission, MissionKind, Outcome};
use crate::places::gravamen::{self, ACROSS, Breaks, LAST_LEG, Section, THROUGH};
use crate::props::PropKind;
use crate::units::Size;
use crate::world::{Checksum, EventKind, World};

/// How far down a place is on its way, and how long it still takes.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Fall {
    /// The height it is on its way from and to, in kilometres. At the lower one the mission is lost.
    pub from: Fp,
    pub to: Fp,
    /// Ticks until it is there, and how many there were from the start.
    pub left: u32,
    pub total: u32,
    /// How far along the ship the fire is that rolls through it, once that has begun.
    front: Option<Fp>,
    /// The ticks that the pieces set out in that go across the way through the ship. 0 is not yet.
    crossed: [u32; ACROSS.len()],
    /// How often the light mechs have been called: for the engines, and for the great cannon.
    called: u8,
}

impl Fall {
    pub(crate) fn new(from: Fp, to: i32, seconds: i32) -> Self {
        let total = seconds as u32 * 60;
        Self { from, to: fp_int(to), left: total, total, front: None, crossed: [0; ACROSS.len()], called: 0 }
    }

    /// Falls on from here toward another height, for as long as that takes.
    pub(crate) fn go_on(&mut self, to: i32, seconds: i32) {
        let Self { from, to, left, total, .. } = Self::new(self.height(), to, seconds);
        *self = Self { from, to, left, total, ..*self };
    }

    /// Kilometres over the ground. It falls fast at first, and slower the thicker the air gets.
    pub fn height(&self) -> Fp {
        let left = Fp::from_num(self.left) / Fp::from_num(self.total.max(1));
        self.to + mul(self.from - self.to, mul(left, left))
    }

    /// The same way takes longer from here on.
    pub(crate) fn slow_down(&mut self, ticks: u32) {
        *self = Self { from: self.height(), left: self.left + ticks, total: self.left + ticks, ..*self };
    }

    pub(crate) fn add_to(&self, sum: &mut Checksum) {
        let Self { from, to, left, total, front, crossed, called } = self;
        sum.fp(*from);
        sum.fp(*to);
        sum.add(i64::from(*left) << 32 | i64::from(*total));
        if let Some(front) = front {
            sum.fp(*front);
        }
        crossed.iter().for_each(|tick| sum.add(i64::from(*tick)));
        sum.add(i64::from(*called));
    }
}

/// A burning piece of the ship that falls beside its head.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Chunk {
    /// The same for one piece all the time that it is about, and less than there are of them.
    pub id: usize,
    pub at: Vec3Fp,
    /// Half its size.
    pub radius: Fp,
}

/// How many there are.
const CHUNKS: u32 = 44;
/// Ticks that the fall takes longer for every drive that goes.
pub(crate) const SLOWER: u32 = 10 * 60;

/// Ticks that a piece takes across the ship's nave, and how far ahead of somebody it sets out.
const CROSSES: u32 = 250;
const SETS_OUT: i32 = 980;

/// The fire that rolls through the ship: where it begins, after so many ticks, and how far behind somebody who is still
/// at the stern by then. How fast it is, and how fast when it has
/// fallen this far behind, in metres a tick. How far it falls back when it has caught somebody.
const ROLLS: (Fp, u32, Fp) = (fp_int(5_350), 210, fp_int(270));
const ROLLING: (Fp, Fp, Fp) = (Fp::lit("3.3"), Fp::lit("6.4"), fp_int(700));
const FALLS_BACK: Fp = fp_int(430);

/// How a main engine is doing.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Breath {
    /// Its fire is lit, and its armor shut.
    Burns,
    /// It stands open.
    Open,
    /// It is about to burn again, this near to it from 0 to 1. It is still open.
    Kindles(Fp),
}

/// Ticks from the heart's end until the front of its blast is on its way out of the ship, how far out it begins,
/// how far it gets in a tick, and how far in all.
const FRONT: (u32, Fp, Fp, Fp) = (100, fp_int(1_200), fp_int(50), fp_int(10_500));

impl World {
    /// The blast that the last great shot sets off: its middle, the ticks since then, and how far out the wall of
    /// fire at its front is.
    pub fn last_blast(&self) -> Option<(Vec3Fp, u32, Fp)> {
        let mission = self.mission.as_ref().filter(|mission| mission.outcome == Some(Outcome::Won))?;
        let heart = mission.fixtures.iter().find(|fixture| fixture.kind == FixtureKind::Heart)?;
        let ticks = self.tick.saturating_sub(mission.ended);
        let (begins, least, step, most) = FRONT;
        let out = ticks.checked_sub(begins).map_or(Fp::ZERO, |ticks| least + step * ticks.min(200) as i32);
        Some((heart.muzzle(), ticks, out.min(most)))
    }

    /// The front of the last blast takes the player along as it goes by. It does no harm: the fight is over.
    fn sweep_along(&mut self) {
        /// How fast it throws a mech.
        const THROWN: Fp = fp_int(330);
        /// It lets go of it once it is this far ahead, which takes a second.
        const LETS_GO: Fp = fp_int(1_600);
        let Some((heart, _, out)) = self.last_blast().filter(|(_, _, out)| *out > 0) else { return };
        let mech = &mut self.mechs[0];
        let off = mech.middle() - heart;
        let far = off.length();
        if !mech.alive() || far > out || far <= out - LETS_GO {
            return;
        }
        let first = far > out - FRONT.2;
        mech.velocity = off.normalized().scaled(THROWN);
        (mech.burn_ticks, mech.dash_ticks, mech.coasting) = (0, 0, true);
        if first {
            self.tell(0, EventKind::Engulfed);
        }
    }

    /// The sections of the place, if it has any. Their blocks are the first of the arena's props, in this order.
    pub fn sections(&self) -> &'static [Section] {
        self.arena.place.sections()
    }

    /// The fire that rolls through the ship from the stern: how far along it is, toward -z.
    pub fn fire_front(&self) -> Option<Fp> {
        let mission = self.mission.as_ref().filter(|mission| mission.goal == THROUGH && mission.outcome.is_none())?;
        mission.fall?.front
    }

    /// How one of the main engines is doing, by its place among the drives. They burn by turns, and both while somebody
    /// is still on the way there.
    pub fn breath(&self, drive: usize) -> Option<Breath> {
        let mission = self.mission.as_ref().filter(|mission| mission.kind == MissionKind::Perigee)?;
        mission.fixtures.iter().filter(|fixture| fixture.kind == FixtureKind::Drive).nth(drive).filter(|it| it.standing())?;
        /// Ticks after somebody is there until the first of them opens, and in which it says that it will burn again.
        const FIRST: u32 = 70;
        const KINDLES: u32 = 36;
        let since = self.tick.saturating_sub(mission.since);
        if mission.goal == 0 || since < FIRST {
            return Some(Breath::Burns);
        }
        let (burns, open) = (u32::from(ticks(self.tuning.drive_burns)), u32::from(ticks(self.tuning.drive_opens)));
        let round = (burns + open).max(1);
        // The first begins with being open, and the second is half a round behind it.
        let at = (since - FIRST + burns + drive as u32 * round / 2) % round;
        Some(if at < burns {
            Breath::Burns
        } else if round - at <= KINDLES {
            Breath::Kindles(Fp::ONE - Fp::from_num(round - at) / KINDLES as i32)
        } else {
            Breath::Open
        })
    }

    /// What a hit on one of the fixtures comes to, by its place in their list. An engine that burns is shut.
    pub(crate) fn through_the_shutters(&self, index: usize, damage: Fp) -> Fp {
        const SHUT: Fp = Fp::lit("0.08");
        let drives = self.fixtures().iter().enumerate().filter(|(_, fixture)| fixture.kind == FixtureKind::Drive);
        let shut = drives.map(|(index, _)| index).position(|drive| drive == index).and_then(|drive| self.breath(drive));
        if shut == Some(Breath::Burns) { mul(damage, SHUT) } else { damage }
    }

    /// Whether the fight is with one rival at the ship's bow.
    pub(crate) fn meets_at_the_bow(&self) -> bool {
        let here = self.mission.as_ref().filter(|it| it.kind == MissionKind::Perigee && it.goal + 1 == LAST_LEG);
        here.is_some_and(|mission| self.tick.saturating_sub(mission.since) > u32::from(gravamen::RIVAL_COMES) + 2)
    }

    /// Every section, whether it still holds, and which of the arena's props is its first block.
    pub fn standing_sections(&self) -> impl Iterator<Item = (usize, &'static Section, bool)> {
        self.sections().iter().scan(0, |first, section| {
            let block = *first;
            *first += section.count();
            Some((block, section, !self.props[block].broken))
        })
    }

    /// The next opening on the way through the ship, for whoever still has to get through it.
    pub fn next_opening(&self) -> Option<Vec3Fp> {
        let mission = self.mission.as_ref().filter(|it| it.kind == MissionKind::Perigee && [0, THROUGH].contains(&it.goal))?;
        if mission.goal == 0 {
            return mission.outcome.is_none().then_some(Vec3Fp { z: fp_int(gravamen::BETWEEN - 250), ..gravamen::WAY[0] });
        }
        mission.outcome.is_none().then(|| gravamen::WAY.into_iter().find(|at| at.z < self.mechs[0].position.z))?
    }

    /// The burning pieces that are about now. First they go across the way through the ship. Later they fly out of it as
    /// it breaks up, and then fall with it.
    pub fn chunks(&self) -> impl Iterator<Item = Chunk> + use<> {
        let mission = self.mission.as_ref();
        let since = mission.filter(|mission| mission.goal().is_some_and(|goal| goal.breaks_up));
        let since = since.map(|mission| self.tick.saturating_sub(mission.since));
        let crossed = mission.filter(|mission| mission.goal == THROUGH).and_then(|mission| mission.fall).map(|fall| fall.crossed);
        let tick = self.tick;
        let across = crossed.into_iter().flat_map(move |crossed| {
            let gone = crossed.into_iter().enumerate().filter(|(_, from)| *from > 0);
            gone.filter_map(move |(index, from)| across(index, tick.saturating_sub(from)))
        });
        across.chain(since.into_iter().flat_map(|ticks| (0..CHUNKS).map(move |index| chunk(index, ticks))))
    }

    /// Lets everything fall a tick further.
    pub(crate) fn fall(&mut self) {
        let Some(mut mission) = self.mission.take() else { return };
        // It waits while the player can only watch.
        if mission.outcome.is_none()
            && !self.spared
            && let Some(fall) = &mut mission.fall
        {
            fall.left = fall.left.saturating_sub(1);
        }
        if mission.kind == MissionKind::Perigee {
            self.roll_through(&mut mission);
            self.come_apart(&mut mission);
            self.call_the_light_ones(&mut mission);
            self.mission = Some(mission);
            self.keep_to_themselves();
            self.burn_in_the_plumes();
            self.meet_the_chunks();
            self.sweep_along();
            return;
        }
        self.mission = Some(mission);
    }

    /// Sends the fire through the ship after the player, and pieces of the hull across their way.
    fn roll_through(&mut self, mission: &mut Mission) {
        /// What it does to whoever it catches: it throws them ahead of it, this fast.
        const THROWN: Vec3Fp = Vec3Fp::ints(0, 0, -290);
        let since = self.tick.saturating_sub(mission.since);
        let Some(fall) = mission.fall.as_mut().filter(|_| mission.goal == THROUGH && mission.outcome.is_none()) else { return };
        if self.spared || !self.mechs[0].alive() {
            return;
        }
        let at = self.mechs[0].position.z;
        let (begins, waits, behind) = ROLLS;
        let front = match fall.front {
            None if since < waits => None,
            None => Some(begins.max(at + behind)),
            Some(front) => Some(front - if front - at > ROLLING.2 { ROLLING.1 } else { ROLLING.0 }),
        };
        fall.front = front;
        for (from, (z, ..)) in fall.crossed.iter_mut().zip(ACROSS) {
            if *from == 0 && at < z + SETS_OUT {
                *from = self.tick.max(1);
            }
        }
        if front.is_some_and(|front| at > front) {
            fall.front = Some(at + FALLS_BACK);
            let mech = &mut self.mechs[0];
            mech.velocity = THROWN;
            (mech.burn_ticks, mech.dash_ticks, mech.coasting) = (0, 0, true);
            let damage = self.tuning.chunk_damage;
            self.tell(0, EventKind::Engulfed);
            self.tell(0, EventKind::Burned { damage });
            self.scorch(0, damage);
        }
    }

    /// As the ship begins to break up, all who fight at its stern go with that.
    pub(crate) fn clear_the_ship(&mut self) {
        if self.mission.as_ref().is_some_and(|mission| mission.goal == THROUGH) {
            self.clear_the_light_ones();
        }
    }

    fn clear_the_light_ones(&mut self) {
        for unit in self.mechs.len()..self.first_fixture() {
            if self.unit(unit).alive {
                self.hurt(unit, unit, fp_int(30_000), Fp::ZERO, Vec2Fp::ZERO);
            }
        }
    }

    /// Nobody else is in the ship while it breaks up, or gets in between the player and the rival at its bow. The rival
    /// has seen enough when half of their armor is gone, or goes with the ship if they are nobody that is known.
    fn keep_to_themselves(&mut self) {
        /// Ticks until they would be back, which is again and again put off.
        const AWAY: u16 = 600;
        /// Less than it ever is for somebody who has just been shot down.
        const SOON: u16 = 100;
        let Some(goal) = self.mission.as_ref().map(|mission| mission.goal).filter(|goal| *goal >= THROUGH) else { return };
        if let Some(battle) = &mut self.battle {
            // Those who are about to come for the cannon do come.
            let away = battle.troops.iter_mut().filter(|troop| !troop.alive() && !(goal == LAST_LEG && troop.down_ticks < SOON));
            away.for_each(|troop| troop.down_ticks = AWAY);
        }
        if self.meets_at_the_bow() && self.duel_with().is_some_and(|(_, left)| left * 100 <= fp_int(gravamen::RIVAL_LEAVES)) {
            self.withdraw(1);
        }
        if goal >= LAST_LEG && !self.mechs[1].alive() {
            self.mechs[1].down_ticks = AWAY;
        }
    }

    /// Calls the light mechs. Both sides are on their way to the engines while the player still is. Once the player is
    /// past the head, those of the other side come for the cannon as well, out of the dark ahead of it. That is all of
    /// them that there are.
    fn call_the_light_ones(&mut self, mission: &mut Mission) {
        /// How far back the player is by the first time, and how far from the cannon by the second.
        const NEAR: (Fp, Fp) = (fp_int(8_300), fp_int(2_900));
        /// From one of them to the next, in ticks.
        const APART: u16 = 9;
        let (at, goal) = (self.mechs[0].position, mission.goal);
        let Some(fall) = &mut mission.fall else { return };
        let (call, sides) = match fall.called {
            0 => (goal == 0 && at.z < NEAR.0 || goal > 0, 0..2),
            1 => (goal == LAST_LEG && (at - gravamen::CANNON).length() < NEAR.1, 1..2),
            _ => return,
        };
        if !call {
            return;
        }
        fall.called += 1;
        let Some(battle) = &mut self.battle else { return };
        for (index, troop) in battle.troops.iter_mut().enumerate().filter(|(_, troop)| sides.contains(&troop.side)) {
            troop.down_ticks = 1 + (index % 8) as u16 * APART;
        }
    }

    /// Whether light mechs have any business here now, if this is a mission that says so itself.
    pub(crate) fn light_ones_are_called(&self) -> Option<bool> {
        let mission = self.mission.as_ref().filter(|mission| mission.kind == MissionKind::Perigee)?;
        Some(match mission.fall?.called {
            0 => false,
            1 => mission.goal < THROUGH,
            _ => mission.goal == LAST_LEG,
        })
    }

    /// Where the light mechs of a side come to, and which way they face, if that isn't where the place has them: the other
    /// side's between the fires of the engines, and later right before the cannon.
    pub(crate) fn posts_of_the_light_ones(&self, side: usize) -> Option<(Vec3Fp, u16)> {
        let fall = self.mission.as_ref().filter(|mission| side == 1 && mission.kind == MissionKind::Perigee)?.fall?;
        Some((if fall.called > 1 { gravamen::BEFORE_THE_CANNON } else { gravamen::BETWEEN_THE_FIRES }, 0x8000))
    }

    /// The great cannon wakes in the hands of whoever takes it, and the first of its light is more than those around it
    /// can take.
    pub(crate) fn clear_the_cannon(&mut self) {
        if self.has_great_shot() {
            self.clear_the_light_ones();
        }
    }

    /// Breaks the sections off whose time has come, and all that stands on them.
    fn come_apart(&mut self, mission: &mut Mission) {
        let drives: Vec<bool> =
            mission.fixtures.iter().filter(|fixture| fixture.kind == FixtureKind::Drive).map(Fixture::standing).collect();
        let (tick, goal, since) = (self.tick, mission.goal, mission.since);
        let front = mission.fall.and_then(|fall| fall.front);
        let won = (mission.outcome == Some(Outcome::Won)).then(|| tick.saturating_sub(mission.ended));
        let goes = |section: &Section| match section.breaks {
            Breaks::Never => false,
            Breaks::Drive(drive) => !drives[drive],
            Breaks::Goal(with, wait) => goal > with || goal == with && tick.saturating_sub(since) >= wait,
            Breaks::Fire(wait) => {
                let reached = goal == THROUGH && front.is_some_and(|front| section.at.z > front);
                reached || goal > THROUGH + 1 || goal == THROUGH + 1 && tick.saturating_sub(since) >= wait
            }
            Breaks::Won(wait) => won.is_some_and(|ago| ago >= wait),
        };
        let mut first = 0;
        for (index, section) in gravamen::SECTIONS.iter().enumerate() {
            let blocks = first..first + section.count();
            first = blocks.end;
            if self.props[blocks.start].broken || !goes(section) {
                continue;
            }
            for block in blocks {
                self.props[block].broken = true;
                let solid = self.arena.props()[block].solid;
                let on_it = |at: Vec3Fp| at.y == solid.max.y && solid.under(at.flat(), Fp::ONE);
                for (prop, state) in self.arena.props().iter().zip(&mut self.props) {
                    let foot = Vec3Fp { y: prop.solid.min.y, ..prop.solid.middle() };
                    state.broken |= prop.kind != PropKind::Section && on_it(foot);
                }
                for gun in mission.fixtures.iter_mut().filter(|gun| gun.standing() && gun.kind.is_gun() && on_it(gun.position)) {
                    gun.armor = Fp::ZERO;
                }
            }
            self.tell(0, EventKind::BrokeAway { section: index });
        }
    }

    /// The fire of every engine: where it begins, how far it goes toward +z and to every side, and how much of it there
    /// is, from 0 to 1. Always all of them, in the same order.
    pub fn fires(&self) -> impl Iterator<Item = (Vec3Fp, Fp, Fp, Fp)> {
        let there = self.arena.place == Place::Gravamen;
        let whole: Vec<bool> = self.standing_sections().filter(|_| there).map(|(_, _, whole)| whole).collect();
        gravamen::fires().filter(move |_| there).enumerate().map(move |(index, fire)| {
            let strong = match self.breath(index) {
                _ if !whole[fire.section] => Fp::ZERO,
                Some(Breath::Open) => Fp::ZERO,
                Some(Breath::Kindles(near)) => near / 5,
                // All but the main engines always burn.
                Some(Breath::Burns) | None => Fp::ONE,
            };
            (fire.from, fp_int(fire.long), fp_int(fire.radius), strong)
        })
    }

    /// Those that burn now.
    pub fn plumes(&self) -> impl Iterator<Item = (Vec3Fp, Fp, Fp)> {
        self.fires().filter(|(.., strong)| *strong == Fp::ONE).map(|(from, long, radius, _)| (from, long, radius))
    }

    fn burn_in_the_plumes(&mut self) {
        /// Ticks from one bite of it to the next.
        const BITE: u32 = 6;
        if !self.tick.is_multiple_of(BITE) {
            return;
        }
        let plumes: Vec<_> = self.plumes().collect();
        let damage = per_tick(self.tuning.plume_damage * BITE as i32);
        for index in 0..self.first_fixture() {
            let unit = self.unit(index);
            let at = unit.middle();
            let inside = |(from, long, radius): &(Vec3Fp, Fp, Fp)| {
                let off = at - *from;
                let near = off.x.abs().max(off.y.abs()) < *radius && (Fp::ZERO..*long).contains(&off.z);
                near && Vec2Fp::new(off.x, off.y).length_squared() < wide_mul(*radius, *radius)
            };
            if !unit.alive || !plumes.iter().any(inside) {
                continue;
            }
            if self.is_mech(index) {
                self.tell(index, EventKind::Burned { damage });
                self.scorch(index, damage);
            } else {
                self.hurt(index, index, damage, Fp::ZERO, Vec2Fp::ZERO);
            }
        }
    }

    /// Whoever flies into a burning piece is hurt by it and thrown off.
    fn meet_the_chunks(&mut self) {
        /// It is thrown off this fast.
        const THROWN: Fp = fp_int(120);
        let Some(mission) = &self.mission else { return };
        // On their way out of the ship they do no harm: nobody could see them coming.
        let harmful = mission.goal == THROUGH || self.tick.saturating_sub(mission.since) > 150;
        let all: Vec<Chunk> = self.chunks().filter(|_| harmful).collect();
        let me = &self.mechs[0];
        if !me.alive() {
            return;
        }
        let at = me.middle();
        for chunk in all {
            let reach = chunk.radius + mech::RADIUS + fp_int(2);
            let off = at - chunk.at;
            if off.x.abs().max(off.y.abs()).max(off.z.abs()) >= reach || off.length_squared() >= wide_mul(reach, reach) {
                continue;
            }
            let out = off.normalized();
            let mech = &mut self.mechs[0];
            mech.position = mech.position + out.scaled(reach - off.length());
            mech.burn_ticks = 0;
            mech.velocity = out.scaled(THROWN);
            let (damage, impact) = (self.tuning.chunk_damage, self.tuning.gun_impact * 2);
            self.tell(0, EventKind::Blasted { damage, by: 0 });
            self.tell(0, EventKind::HitWall { speed: THROWN });
            self.hurt(0, 0, damage, impact, Vec2Fp::ZERO);
            return;
        }
    }
}

/// Where a piece is that goes across the nave, so many ticks after it set out. It ends in the wall on the other side.
fn across(index: usize, ticks: u32) -> Option<Chunk> {
    let (z, from, to) = ACROSS[index];
    let share = Fp::from_num(ticks) / CROSSES as i32;
    let at = |from: i32, to: i32| fp_int(from) + share * (to - from);
    let middle = Vec3Fp::new(at(from[0], to[0]), at(from[1], to[1]) + fp_int(gravamen::LEVEL), fp_int(z));
    (ticks <= CROSSES).then_some(Chunk { id: index, at: middle, radius: fp_int(34) })
}

/// Where one of the pieces is, so many ticks after the ship broke up. They are thrown out of the yoke and go
/// down on both sides of the head, a little ahead of whoever wants to get past it.
fn chunk(index: u32, ticks: u32) -> Chunk {
    // Somewhere from `least` on, as wide as `room`.
    let spread = |by: u32, room: u32, least: i32| fp_int((index.wrapping_mul(by).wrapping_add(by / 3) % room) as i32 + least);
    // By then they are where they go.
    let ticks = ticks.min(20_000);
    let share = Fp::from_num(ticks) / Fp::from_num(ticks + 90);
    let side = if index.is_multiple_of(2) { Fp::ONE } else { Fp::NEG_ONE };
    let out = |out: Fp| mul(out, side);
    let from = Vec3Fp::new(out(spread(211, 900, 300)), spread(97, 500, 900), fp_int(-700));
    let z = fp_int(-1_500 - 150 * index as i32);
    let to = Vec3Fp::new(out(spread(277, 620, gravamen::HEAD.0 + 70)), spread(173, 1_100, 560), z);
    // They sway, so that a gap between two of them is not there for ever.
    let (cos, sin) = cos_sin((ticks * 90 + index * 9_000) as u16);
    let sway = Vec3Fp::new(cos, sin, Fp::ZERO).scaled(mul(share, fp_int(30)));
    Chunk { id: index as usize, at: from + (to - from).scaled(share) + sway, radius: fp_int(26 + (index * 7 % 6) as i32 * 11) }
}

/// Whether a piece is in the way of a line, for whoever looks where they go.
pub(crate) fn in_the_way(world: &World, from: Vec3Fp, way: Vec3Fp, room: Fp) -> bool {
    world.chunks().any(|chunk| {
        let size = Size { radius: chunk.radius + room, height: (chunk.radius + room) * 2, middle: Fp::ZERO };
        crate::combat::touch(from - chunk.at + Vec3Fp::up(chunk.radius + room), way, size, Fp::ZERO).is_some()
    })
}
