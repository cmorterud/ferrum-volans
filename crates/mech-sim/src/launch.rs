//! A rocket that has to get into space: what its hull can still take, where it is on its way up, and what comes
//! for it.
//!
//! On its pad it stands in an arena like any other. When it lifts off, the ground is taken out of that arena and only
//! the rocket is left, with everybody who is on it: the world goes by, and they stay where they are. Its thrust
//! holds them on its decks as weight does, until the engines go out. Then everybody floats.
//!
//! All three arenas are made when the mission is, so that going from one to the next takes no time at all.

use crate::arena::Arena;
use crate::fixtures::{Fixture, FixtureKind};
use crate::math::{Fp, Vec2Fp, Vec3Fp, cos_sin, fp_int, mul, per_tick, ticks, yaw_of};
use crate::mech::{self, Mech};
use crate::mission::{Mission, Objective, Outcome};
use crate::places::spaceport::{self, ABOARD, DECKS, GUNSHIPS, Of, Stage, TRACKS};
use crate::props::PropKind;
use crate::tuning::Tuning;
use crate::world::{Checksum, EventKind, World};
use std::sync::Arc;

/// What a goal of such a mission begins with.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Step {
    /// The engines light, and the clamps hold it until somebody is aboard.
    Ignites,
    /// It goes, and burns whatever is left on the ground.
    LiftsOff,
    /// Its boosters are spent and fall away.
    DropsBoosters,
    /// The first stage goes as well, and with its engines out nothing has any weight. The ship is right ahead.
    Floats,
}

/// How a launch is going.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Launch {
    /// What the rocket still takes, and what it took at first.
    pub hull: Fp,
    pub whole: Fp,
    /// The ticks that all of this happened in.
    pub ignited: Option<u32>,
    pub lifted: Option<u32>,
    pub staged: Option<u32>,
    pub floats: Option<u32>,
    pub(crate) stage: Stage,
    /// The place on the ground, on the way and in space. They never change.
    arenas: [Arc<Arena>; 3],
}

/// How many of the fixtures stand for the rocket. They are the first.
const PARTS: usize = 3;
const FIRST_GUNSHIP: usize = PARTS + TRACKS.len();
/// The first of those that are on the ship.
const FIRST_ABOARD: usize = FIRST_GUNSHIP + GUNSHIPS;
/// Ticks from one siege gun's start to the next.
const APART: u32 = 11 * 60;
/// How fast they crawl.
const CRAWLS: Fp = fp_int(44);
/// How far from the rocket's middle gunships stay, and how fast they get there.
const OFF: Fp = fp_int(265);
const GUNSHIP_SPEED: Fp = fp_int(170);
/// Feet this low, and the exhaust has whoever that is: under the lowest deck, and then under the next.
const CAUGHT: [i32; 2] = [70, 400];

impl Launch {
    pub(crate) fn new(tuning: &Tuning) -> Self {
        Self {
            hull: tuning.rocket_armor,
            whole: tuning.rocket_armor,
            ignited: None,
            lifted: None,
            staged: None,
            floats: None,
            stage: Stage::Ground,
            arenas: [Stage::Ground, Stage::Climb, Stage::Orbit].map(|stage| Arc::new(spaceport::arena(stage))),
        }
    }

    /// Kilometres from the ground, so many ticks after it lifted off. Slowly at first, and faster and faster.
    pub fn height(&self, tick: u32) -> Fp {
        /// It never gets higher than this.
        const TOP: Fp = fp_int(230);
        let Some(lifted) = self.lifted else { return Fp::ZERO };
        let seconds = Fp::from_num(tick.saturating_sub(lifted).min(170 * 60)) / 60;
        let way = mul(seconds * seconds / 2_500, seconds);
        way / (Fp::ONE + way / TOP)
    }

    /// Whether everybody flies: in space, and beside the rocket on its way.
    pub(crate) fn flies(&self) -> bool {
        self.stage != Stage::Ground
    }

    /// The lowest deck that is still there.
    fn lowest(&self) -> i32 {
        DECKS[usize::from(self.staged.is_some())]
    }

    /// Whether a place is on the rocket, at this height or higher.
    pub fn aboard(&self, at: Vec3Fp, height: i32) -> bool {
        at.x.abs().max(at.z.abs()) < ABOARD && at.y > height - 3
    }

    /// Adds everything that can change a later step. Taken apart by name, so that a new field does not
    /// compile until it is added here.
    pub(crate) fn add_to(&self, sum: &mut Checksum) {
        let Self { hull, whole, ignited, lifted, staged, floats, stage, arenas: _ } = self;
        sum.fp(*hull);
        sum.fp(*whole);
        sum.add(*stage as i64);
        for tick in [ignited, lifted, staged, floats] {
            sum.add(tick.map_or(-1, i64::from));
        }
    }
}

impl World {
    /// How the launch is going, if the mission is one.
    pub fn rocket(&self) -> Option<&Launch> {
        self.mission.as_ref()?.launch.as_ref()
    }

    /// Whether light mechs fly here instead of walking.
    pub(crate) fn light_ones_fly(&self) -> bool {
        self.arena.space.is_some() || self.rocket().is_some_and(Launch::flies)
    }

    /// The units that light mechs may go for: everybody but what stands fixed, and the rocket, which is the first of that.
    pub(crate) fn sought(&self) -> usize {
        self.first_fixture() + if self.rocket().is_some() { PARTS } else { 0 }
    }

    /// Where the light mechs of a side come from, and which way they face.
    pub(crate) fn comes_from(&self, side: usize) -> (Vec3Fp, u16) {
        let (from, yaw) = self.arena.spawns[side];
        if self.rocket().is_none_or(|launch| launch.stage != Stage::Climb) || side == 0 {
            return (from, yaw);
        }
        // Another side of the rocket for every wave, a little lower than whoever defends it.
        let (cos, sin) = cos_sin((self.tick / 480).wrapping_mul(0x5A00) as u16);
        let out = Vec2Fp::new(sin, -cos);
        let low = fp_int(self.rocket().map_or(0, Launch::lowest));
        (Vec3Fp::up(self.mechs[0].position.y.max(low) - fp_int(30)).with_flat(out.scaled(fp_int(330))), yaw_of(-out))
    }

    /// Where whoever is to be at `to` comes from, if a launch has a place for that: up from below along with the
    /// rocket, and later out of the gate under the ship.
    pub(crate) fn door(&self, to: Vec3Fp) -> Option<Vec3Fp> {
        match self.rocket()?.stage {
            Stage::Ground => None,
            Stage::Climb => Some(to + Vec3Fp::up(fp_int(-820)).with_flat(to.flat().normalized().scaled(fp_int(260)))),
            Stage::Orbit => Some(spaceport::GATE),
        }
    }

    /// Whether a launch is over, one way or the other: nobody is hurt any more, as the fire has them all.
    pub(crate) fn flight_is_over(&self) -> bool {
        self.mission.as_ref().is_some_and(|mission| mission.launch.is_some() && mission.outcome.is_some())
    }

    /// Takes something off the rocket's hull.
    pub(crate) fn hurt_rocket(&mut self, damage: Fp) {
        if let Some(mission) = &mut self.mission
            && mission.outcome.is_none()
            && let Some(launch) = &mut mission.launch
        {
            launch.hull = (launch.hull - damage).max(Fp::ZERO);
        }
    }

    /// Whether this prop is a piece of the rocket or of what holds it.
    pub(crate) fn is_rocket(&self, prop: usize) -> bool {
        self.rocket().is_some()
            && self
                .standing_sections()
                .take_while(|(first, ..)| *first <= prop)
                .last()
                .is_some_and(|(first, section, _)| prop < first + section.count() && Of::section(section) != Of::Ship)
    }

    /// What comes with a goal that has just begun.
    pub(crate) fn take_step(&mut self, step: Step) {
        let tick = self.tick;
        if step == Step::LiftsOff {
            self.leave_the_ground();
        }
        let Some(mut mission) = self.mission.take() else { return };
        let Some(launch) = &mut mission.launch else {
            self.mission = Some(mission);
            return;
        };
        launch.hull = (launch.hull + self.tuning.rocket_repair).min(launch.whole);
        match step {
            Step::Ignites => launch.ignited = Some(tick),
            Step::LiftsOff => (launch.lifted, launch.stage) = (Some(tick), Stage::Climb),
            Step::DropsBoosters => launch.staged = Some(tick),
            Step::Floats => (launch.floats, launch.stage) = (Some(tick), Stage::Orbit),
        }
        let stage = launch.stage;
        self.arena = launch.arenas[stage as usize].clone();
        for (index, fixture) in mission.fixtures.iter_mut().enumerate() {
            fixture.shut = !is_open(index, stage) && index != 0;
        }
        self.mission = Some(mission);
        match step {
            Step::Ignites => {}
            Step::LiftsOff => self.break_off(Of::Tower),
            Step::DropsBoosters => self.break_off(Of::Boosters),
            Step::Floats => {
                self.break_off(Of::Core);
                self.put_up_the_ship();
            }
        }
    }

    /// The fire takes everybody who is still down there, and nothing of that comes along.
    fn leave_the_ground(&mut self) {
        for (prop, state) in self.arena.props().iter().zip(&mut self.props) {
            state.broken |= prop.kind != PropKind::Section;
        }
        for unit in self.mechs.len()..self.first_fixture() + FIRST_GUNSHIP {
            let there = self.unit(unit);
            if there.alive && there.side == 1 {
                self.hurt(unit, unit, Fp::MAX, Fp::ZERO, Vec2Fp::ZERO);
            }
        }
        self.projectiles.clear();
        self.marked.clear();
    }

    fn break_off(&mut self, of: Of) {
        let gone: Vec<_> = self
            .standing_sections()
            .enumerate()
            .filter(|(_, (_, section, whole))| *whole && Of::section(section) == of)
            .map(|(index, (first, section, _))| (index, first..first + section.count()))
            .collect();
        for (section, blocks) in gone {
            self.props[blocks].iter_mut().for_each(|block| block.broken = true);
            self.tell(0, EventKind::BrokeAway { section });
        }
    }

    /// The ship isn't there until everybody else is.
    fn put_up_the_ship(&mut self) {
        self.set_ship(false);
        // Those that came up beside the rocket stay behind with its fire. More of them come from the ship.
        if let Some(battle) = &mut self.battle {
            for (index, troop) in battle.troops.iter_mut().enumerate().filter(|(_, troop)| troop.side == 1) {
                troop.down_ticks = 90 + (index % 15) as u16 * 24;
            }
        }
        // What was just standing on a deck now floats off it a little.
        for mech in &mut self.mechs {
            mech.velocity.y = mech.velocity.y.max(fp_int(9));
            mech.grounded = false;
        }
    }

    pub(crate) fn set_ship(&mut self, broken: bool) {
        let ship: Vec<_> = self
            .standing_sections()
            .filter(|(_, section, _)| Of::section(section) == Of::Ship)
            .map(|(first, section, _)| first..first + section.count())
            .collect();
        for blocks in ship {
            self.props[blocks].iter_mut().for_each(|block| block.broken = broken);
        }
    }

    /// One tick of all that a launch has and other missions haven't.
    pub(crate) fn go_up(&mut self) {
        let Some(mut mission) = self.mission.take() else { return };
        let Some(launch) = mission.launch.clone() else {
            self.mission = Some(mission);
            return;
        };
        let burnt = self.burnt_on_the_rocket(&mission);
        if mission.outcome.is_none() {
            self.bring_up_siege_guns(&mut mission, &launch);
            self.bring_up_gunships(&mut mission, &launch);
        }
        // On the way from one deck to the next nobody new comes.
        let breather = matches!(mission.goal().map(|goal| goal.objective), Some(Objective::Climb(_)));
        self.mission = Some(mission);
        self.hurt_rocket(burnt);
        if breather && let Some(battle) = &mut self.battle {
            let down = battle.troops.iter_mut().filter(|troop| troop.side == 1 && troop.down_ticks > 0);
            down.for_each(|troop| troop.down_ticks = troop.down_ticks.max(90));
        }
        self.keep_off_the_guns();
        if launch.flies() {
            // Whoever fights for the player stayed behind.
            if let Some(battle) = &mut self.battle {
                battle.troops.iter_mut().filter(|troop| troop.side == 0).for_each(|troop| troop.down_ticks = 600);
            }
        }
        if launch.stage == Stage::Climb {
            self.throw_back_up(&launch);
        }
        if launch.hull == 0 {
            self.lose_the_rocket();
        }
    }

    /// What the beams that burned in the last step take off its hull.
    fn burnt_on_the_rocket(&self, mission: &Mission) -> Fp {
        let first = self.first_fixture();
        let burns = mission.rays.iter().filter(|ray| ray.warning.is_none() && ray.lands);
        burns.fold(Fp::ZERO, |sum, ray| {
            let on_it = ray.to.x.abs().max(ray.to.z.abs()) < ABOARD;
            let bite = match mission.fixtures[ray.gun - first].kind {
                FixtureKind::Breaker => self.tuning.breaker_bite / i32::from(FixtureKind::BREAKER_BURNS),
                FixtureKind::Gunship => self.tuning.gunship_bite / i32::from(FixtureKind::GUNSHIP_BURNS),
                _ => Fp::ZERO,
            };
            if on_it { sum + bite } else { sum }
        })
    }

    /// Each crawls in along its track, one after the other, and begins to shoot at the rocket once it is there.
    fn bring_up_siege_guns(&self, mission: &mut Mission, launch: &Launch) {
        /// Where on the rocket each of them aims.
        const MARKS: [i32; 3] = [250, 330, 200];
        if launch.stage == Stage::Climb {
            return;
        }
        let on_ground = launch.stage == Stage::Ground;
        for (index, gun) in mission.fixtures.iter_mut().enumerate().filter(|(_, gun)| gun.kind == FixtureKind::Breaker) {
            if !gun.standing() || gun.shut {
                continue;
            }
            let mark = if index >= FIRST_ABOARD {
                // The one on the ship gives everybody a while to look round.
                if launch.floats.is_none_or(|since| self.tick - since < 10 * 60) {
                    continue;
                }
                800
            } else if on_ground {
                let track = index - PARTS;
                let (_, to) = TRACKS[track];
                let way = to - gun.position;
                let left = way.length();
                let goes = self.tick >= track as u32 * APART && left > 1;
                gun.velocity = if goes { way.normalized().scaled(CRAWLS) } else { Vec3Fp::ZERO };
                gun.position = if goes && left <= per_tick(CRAWLS) { to } else { gun.position + per_tick_of(gun.velocity) };
                gun.yaw = yaw_of(-gun.position.flat());
                if left > 1 {
                    continue;
                }
                MARKS[track]
            } else {
                continue;
            };
            gun.shoot_at(Vec3Fp::up(fp_int(mark)), &self.tuning);
        }
    }

    /// They come up from below, spread out round the side of the rocket that the player is on, and rise and sink
    /// there. A destroyed one falls behind.
    fn bring_up_gunships(&self, mission: &mut Mission, launch: &Launch) {
        let me = self.mechs[0].position;
        let Some(since) = launch.staged.filter(|_| launch.stage == Stage::Climb) else { return };
        let level = me.y.clamp(fp_int(DECKS[1]), fp_int(DECKS[2] + 40));
        let middle = i32::from(yaw_of(if me.flat().length() < 4 { Vec2Fp::new(Fp::ZERO, Fp::NEG_ONE) } else { me.flat() }));
        for (index, ship) in mission.fixtures[FIRST_GUNSHIP..FIRST_ABOARD].iter_mut().enumerate() {
            if !ship.standing() {
                ship.velocity.y = (ship.velocity.y - per_tick(fp_int(90))).max(fp_int(-420));
                ship.position = ship.position + per_tick_of(ship.velocity);
                continue;
            }
            let index = index as i32;
            // From left to right, no two at the same height, and never quite still.
            let sway = cos_sin(((self.tick * 70) as i32 + index * 17_000) as u16);
            let round = middle + (index * 2 - 3) * 0x1700 + (sway.0 * 1_400).to_num::<i32>();
            let out = mech::forward(round as u16);
            let post = Vec3Fp::up(level + fp_int([18, 74, 48, 6][index as usize % 4]) + sway.1 * 16).with_flat(out.scaled(OFF));
            if self.tick - since < 2 {
                ship.position = Vec3Fp::up(level - fp_int(620)).with_flat(out.scaled(OFF + fp_int(60)));
            }
            let way = post - ship.position;
            let far = way.length();
            let fast = (far * 3 / 2).min(GUNSHIP_SPEED);
            ship.velocity = way.normalized().scaled(fast);
            ship.position = ship.position + per_tick_of(ship.velocity);
            ship.yaw = yaw_of((me - ship.position).flat());
            // They take turns.
            if far < 60 && (self.tick + index as u32 * 95).is_multiple_of(380) {
                ship.sweep_at(&self.unit(0), index % 2 == 0, &self.tuning);
            }
        }
    }

    /// Nobody walks through a gun as large as a house, or an engine.
    pub(crate) fn keep_off_the_guns(&mut self) {
        let guns: Vec<_> =
            self.fixtures().iter().filter(|gun| gun.standing() && !gun.shut && is_large(gun.kind)).map(Fixture::unit).collect();
        for mech in self.mechs.iter_mut().filter(|mech| mech.alive()) {
            for gun in &guns {
                let off = mech.position - gun.position;
                let reach = gun.size.radius + mech::RADIUS;
                let level = off.y < gun.size.height && -off.y < mech::HEIGHT;
                if !level || off.x.abs().max(off.z.abs()) >= reach || off.flat().length() >= reach {
                    continue;
                }
                let out = if off.flat() == Vec2Fp::ZERO { Vec2Fp::new(Fp::ONE, Fp::ZERO) } else { off.flat().normalized() };
                mech.position = mech.position.with_flat(gun.position.flat() + out.scaled(reach));
                let inward = mech.velocity.flat().dot(out).min(Fp::ZERO);
                mech.velocity = mech.velocity.with_flat(mech.velocity.flat() - out.scaled(inward));
            }
        }
    }

    /// Whoever falls behind gets into the exhaust, which burns them and blows them back up to the lowest deck.
    fn throw_back_up(&mut self, launch: &Launch) {
        let low = fp_int(CAUGHT[usize::from(launch.staged.is_some())]);
        let deck = fp_int(launch.lowest());
        for index in 0..self.mechs.len() {
            if self.arrives(index) {
                continue;
            }
            let gravity = self.rigs[index].body.gravity;
            let mech = &mut self.mechs[index];
            if !mech.alive() {
                continue;
            }
            if mech.position.y > low {
                draw_in(mech, deck);
                continue;
            }
            // Out from under the deck, or it would only be thrown against that.
            let out = mech.position.flat();
            let out = if out.length() < 1 { Vec2Fp::new(Fp::ONE, Fp::ZERO) } else { out.normalized() };
            let far = mech.position.flat().length().clamp(fp_int(ABOARD + 14), fp_int(300));
            mech.position = Vec3Fp::up(low).with_flat(out.scaled(far));
            let speed = (gravity * 2 / 100 * (deck + fp_int(70) - low)).sqrt() * 10;
            // Back over the deck by the time it is up there.
            let in_time = speed / gravity;
            let inward = ((far - fp_int(100)) / in_time).min(fp_int(90));
            mech.velocity = Vec3Fp::up(speed).with_flat(out.scaled(-inward));
            (mech.grounded, mech.burn_ticks, mech.charging) = (false, 0, false);
            mech.energy = self.rigs[index].body.energy_max;
            let damage = self.tuning.backwash_damage;
            self.tell(index, EventKind::Backwash { damage });
            self.hurt(index, index, damage, Fp::ZERO, Vec2Fp::ZERO);
        }
        for unit in self.mechs.len()..self.first_fixture() {
            let there = self.unit(unit);
            if there.alive && there.position.y < low && !self.arrives(unit) {
                self.hurt(unit, unit, Fp::MAX, Fp::ZERO, Vec2Fp::ZERO);
            }
        }
    }
}

/// The air that streams past the rocket takes whoever sinks beside a deck back in over it.
fn draw_in(mech: &mut Mech, deck: Fp) {
    /// How fast that is, and how much faster it gets in a tick.
    const FAST: Fp = fp_int(34);
    const GAINS: Fp = Fp::lit("1.9");
    let flat = mech.position.flat();
    let beside = flat.length() > 122 && flat.length() < 320 && !mech.grounded;
    if !beside || mech.velocity.y > 0 || mech.position.y < deck + fp_int(2) || mech.position.y > deck + fp_int(130) {
        return;
    }
    let inward = -flat.normalized();
    let more = (FAST - mech.velocity.flat().dot(inward)).clamp(Fp::ZERO, GAINS);
    mech.velocity = mech.velocity + Vec3Fp::ZERO.with_flat(inward.scaled(more));
}

/// Whether something can be shot at, and shoots, at this stage. Gunships have a goal of their own.
fn is_open(index: usize, stage: Stage) -> bool {
    match stage {
        Stage::Ground => index == 0 || (PARTS..FIRST_GUNSHIP).contains(&index),
        Stage::Climb => index == 1 || index == 2,
        Stage::Orbit => index == 2 || index >= FIRST_ABOARD,
    }
}

/// Shuts all that has no part in how it begins.
pub(crate) fn shut_the_rest(fixtures: &mut [Fixture]) {
    fixtures.iter_mut().enumerate().for_each(|(index, fixture)| fixture.shut = !is_open(index, Stage::Ground));
}

fn is_large(kind: FixtureKind) -> bool {
    matches!(kind, FixtureKind::Breaker | FixtureKind::Gunship | FixtureKind::Lifter)
}

fn per_tick_of(velocity: Vec3Fp) -> Vec3Fp {
    Vec3Fp::new(per_tick(velocity.x), per_tick(velocity.y), per_tick(velocity.z))
}

/// Whether a mission's goal that ends by itself has lasted long enough.
pub(crate) fn over(mission: &Mission, tick: u32, tuning: &Tuning) -> bool {
    let lasts = mission.goal().and_then(|goal| goal.lasts);
    lasts.is_none_or(|lasts| tick.saturating_sub(mission.since) >= u32::from(ticks(lasts(tuning))))
}

impl World {
    fn lose_the_rocket(&mut self) {
        if self.mission.as_ref().is_some_and(|mission| mission.outcome.is_none()) {
            self.decide(Outcome::Lost);
        }
    }
}
