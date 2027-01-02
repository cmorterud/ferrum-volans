//! Battles: two sides, each with a few full mechs and many light ones.
//!
//! A light mech walks, or flies in open space, has one weapon and can't dash. Nobody drives it: what it does is worked out here from
//! nothing but the [`World`], so that machines playing together would only have to agree on what the full
//! mechs are told. Full mechs do nothing by themselves, and what bots remember is not in here.
//!
//! Light mechs come in squads. A squad picks somebody to fight and spreads out in an arc round them, and
//! everyone who wants to shoot at the same target has to take turns: that is what keeps a crowd from
//! being a wall of fire. Only [`Troop::walk`] knows that they walk on the ground. In open space it is
//! [`Troop::fly`] that moves them, and they spread out up and down as well.
//!
//! Each side begins with some strength, and every loss costs it some. What is destroyed comes back in waves,
//! from above or in space from behind, until one side has no strength left and has lost.
//!
//! What sets the kinds of light mechs apart, and the moment in which each is easy to beat, is in kinds.rs.

mod kinds;
mod sent;

use crate::arena::{Arena, Solid};
use crate::body;
use crate::combat::{degrees, lead};
use crate::cover::{somebody_near, wide_of};
use crate::gale;
use crate::lanes::Ride;
use crate::loadout::Loadout;
use crate::math::{
    Fp, Vec2Fp, Vec3Fp, approach, cos_sin, fp_int, mul, per_tick, ticks, turn_per_tick, turn_toward, wide_mul, yaw_of,
};
use crate::mech::{Mech, Mount, forward};
use crate::mirror::turn;
use crate::props::{Ground, PropState};
use crate::space;
use crate::tuning::Tuning;
use crate::units::Unit;
use crate::world::{Checksum, Event, EventKind, World};
pub use kinds::Army;
use kinds::{Knack, Wrecked};

/// What a light mech is, by the one weapon it has. New ones go last.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum TroopKind {
    /// A lance: a long glow, and then a slow, heavy bolt. It fights from nearer.
    Lancer,
    /// A few rockets that home, from further back.
    Rocketeer,
    /// A machine gun with a drum on its back: a long stream that swings slowly after its target, and then a rest.
    /// The drum blows up with it.
    Drummer,
    /// Two large beam guns on its shoulders. It stands still while they glow, and one hit then blows it up.
    Stoker,
    /// A machine gun that is always in the air: it circles, and then comes down in a straight line to shoot.
    /// Its wreck goes on down and bursts.
    Skate,
    /// A beam gun, for open space. It darts from side to side, and only stands still to aim.
    Garfish,
    /// A beam gun that is much stronger, for open space. It is slow, turns slowly, and has its tanks on its back.
    Grouper,
}

/// A light mech.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Troop {
    pub side: u8,
    pub kind: TroopKind,
    /// The middle of its feet.
    pub position: Vec3Fp,
    pub velocity: Vec3Fp,
    /// The way it faces, gun and all.
    pub yaw: u16,
    pub grounded: bool,
    pub armor: Fp,
    /// Destroyed, with this many ticks until it comes back. 0 is alive.
    pub down_ticks: u16,
    /// Parked, with this many ticks until it is on its feet. Only a mission has any like that.
    asleep: u16,
    /// It fights from where it stands, whatever its squad is up to. Only a mission has any like that.
    pub(crate) stays: bool,
    /// Its squad was sent somewhere, so it goes after nobody whom it can't see: see [`World::stake_out`].
    sent: bool,
    pub gun: Mount,
    /// Whom it is after, by [`World::unit`].
    pub target: Option<u8>,
    /// Whether the shot it is about to fire is to miss: see [`World::cover`].
    pub misses: bool,
    /// Where it wants to stand.
    post: Vec3Fp,
    /// The way it goes to get there, round what is in between. Zero is standing still, and on the ground
    /// it is level.
    heading: Vec3Fp,
    /// What only some kinds need.
    knack: Knack,
}

/// Light mechs that act together.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Squad {
    /// Whom it is after, by [`World::unit`].
    target: Option<u8>,
    /// How far round its target the squad has shifted, in steps, and which way it is going.
    shift: i8,
    way: i8,
}

/// What a battle has that a duel hasn't.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Battle {
    pub troops: Vec<Troop>,
    /// What each side has left to lose.
    pub strength: [u16; 2],
    /// What each side began with.
    pub full_strength: [u16; 2],
    /// The side that won. The fight goes on, but nobody comes back.
    pub winner: Option<u8>,
    /// How many of the full mechs are the first side's. They come first.
    pub(crate) first_side: usize,
    /// Where each full mech comes back.
    pub(crate) starts: Vec<(Vec3Fp, u16)>,
    /// The game's numbers with those of the light mechs' weapons in place of the full mechs', for each of
    /// [`TroopKind::ALL`]. Worked out again at the start of every step.
    arms: Vec<Tuning>,
    /// Every [`SQUAD`] light mechs in a row are one.
    squads: Vec<Squad>,
    /// Ticks until the next light mech may open fire on each unit.
    hush: Vec<u16>,
    dice: u32,
}

/// Light mechs in a squad.
const SQUAD: usize = 5;
/// What losing a full mech costs a side. A light one costs 1.
const MECH_WORTH: u16 = 4;
/// Ticks from one plan of a squad to its next, and from one look round of a light mech to its next.
const PLAN: u32 = 30;
const LOOK: u32 = 10;
/// Destroyed light mechs come back together, at every so many ticks.
const WAVE: u32 = 480;
/// And from this high up, at this speed until they are near the ground.
const DROP: Fp = fp_int(220);
const DROP_SPEED: Fp = fp_int(75);
/// How far over or under its start or its post one of a row is, in open space.
const FLOORS: [i32; 5] = [0, 30, -26, 52, -48];
/// And how high over the ground the middle one of those is, for what flies over it.
const OVER_GROUND: Fp = fp_int(70);
/// How fast a wave comes flying in there.
const COMES_IN: Fp = fp_int(110);
/// How much further off they stand from a rocket than from a mech.
const ROCKET: Fp = fp_int(170);
/// How far ahead a light mech looks for something in its way.
const FEELER: Fp = fp_int(28);

/// Parked, and nobody has woken it yet.
const SLEEPS: u16 = u16::MAX;

impl Troop {
    pub fn alive(&self) -> bool {
        self.down_ticks == 0
    }

    /// Parks it there until it is woken.
    pub(crate) fn park(&mut self, at: Vec3Fp, yaw: u16) {
        (self.position, self.post, self.yaw, self.asleep) = (at, at, yaw, SLEEPS);
    }

    /// Puts it there as good as new and wide awake, whatever has become of it, on the way with this speed.
    pub(crate) fn jump_in(&mut self, at: Vec3Fp, velocity: Vec3Fp, yaw: u16, armor: Fp) {
        (self.position, self.post, self.velocity, self.yaw) = (at, at, velocity, yaw);
        (self.armor, self.down_ticks, self.asleep, self.grounded) = (armor, 0, 0, false);
        (self.heading, self.knack, self.gun) = (Vec3Fp::ZERO, Knack::default(), Mount::default());
    }

    /// Whether it is parked and nobody has woken it.
    pub fn sleeps(&self) -> bool {
        self.asleep == SLEEPS
    }

    /// How many ticks it still takes to get up. 0 is on its feet.
    pub fn rises_in(&self) -> u16 {
        self.asleep
    }

    pub(crate) fn wake(&mut self, takes: u16) {
        self.asleep = self.asleep.min(takes);
    }

    pub(crate) fn unit(&self) -> Unit {
        Unit { position: self.position, velocity: self.velocity, side: self.side, size: self.kind.size(), alive: self.alive() }
    }

    /// Whether its gun glows for this unit, and isn't meant to miss.
    pub(crate) fn aims_bolt_at(&self, unit: usize) -> bool {
        let glows = self.alive() && self.kind.fires_bolts() && self.gun.windup > 0;
        glows && !self.misses && self.target.map(usize::from) == Some(unit)
    }

    /// Where its next shot leaves it: the end of its gun, or the rack on its back.
    pub fn muzzle(&self) -> Vec3Fp {
        let ahead = forward(self.yaw);
        let right = Vec2Fp::new(-ahead.z, ahead.x);
        let (side, up, front) = match self.kind {
            TroopKind::Lancer => (Fp::lit("2.4"), Fp::lit("6.4"), fp_int(6)),
            TroopKind::Rocketeer => (Fp::ZERO, Fp::lit("11.5"), Fp::NEG_ONE),
            TroopKind::Drummer => (Fp::lit("1.5"), fp_int(7), fp_int(6)),
            // First the right one and then the left.
            TroopKind::Stoker => (if self.gun.left == 1 { fp_int(-3) } else { fp_int(3) }, Fp::lit("12.8"), fp_int(6)),
            TroopKind::Skate => (Fp::lit("0.5"), fp_int(6), fp_int(6)),
            TroopKind::Garfish => (Fp::lit("1.8"), Fp::lit("8.6"), fp_int(11)),
            TroopKind::Grouper => (Fp::lit("1.1"), Fp::lit("8.4"), fp_int(10)),
        };
        self.position + Vec3Fp::up(up).with_flat(right.scaled(side) + ahead.scaled(front))
    }

    /// Goes one tick along its heading, and falls if there is nothing under it. Down in a crevasse its thrusters
    /// lift it out, unless its target is down there too: `follows` is that.
    /// `floor` is what it would land on.
    fn walk(&mut self, tuning: &Tuning, ground: &mut Ground, follows: bool, floor: Fp) -> Option<Fp> {
        /// How fast it rises, and how high over the edge.
        const RISE: Fp = fp_int(26);
        const OVER: Fp = fp_int(8);
        let sunk = self.position.y < 0 || self.velocity.y > 0 && self.position.y < OVER;
        let rises = ground.arena.floor < 0 && sunk && !follows;
        self.grounded &= !rises;
        let flat =
            self.velocity.flat().approach(self.heading.flat().scaled(self.kind.speed(tuning)), per_tick(tuning.troop_accel));
        self.velocity = self.velocity.with_flat(flat);
        if rises {
            self.velocity.y = approach(self.velocity.y, RISE, per_tick(tuning.gravity));
        } else if !self.grounded {
            // It brakes on its thrusters for the last of the way down.
            let most = if self.position.y > floor + fp_int(45) { DROP_SPEED } else { DROP_SPEED / 3 };
            self.velocity.y = approach(self.velocity.y, -most, per_tick(tuning.gravity * 3 / 2));
        }
        let contact = body::advance(ground, &mut self.position, &mut self.velocity, self.grounded, tuning.step_height);
        self.grounded = contact.grounded;
        contact.landed
    }

    /// Goes one tick along its heading through the air or open space. It never stands on anything there.
    fn fly(&mut self, tuning: &Tuning, ground: &mut Ground) {
        let wants = self.heading.scaled(self.flying_speed(tuning));
        self.velocity = space::toward(self.velocity, wants, per_tick(self.kind.flying_accel(tuning)));
        body::advance(ground, &mut self.position, &mut self.velocity, false, tuning.step_height);
        ground.arena.keep_clear(ground.size, &mut self.position, &mut self.velocity);
        self.grounded = false;
    }
}

/// A number from 0 to 65,535 that looks like chance and isn't.
pub(crate) fn roll(dice: &mut u32) -> u16 {
    *dice = dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    (*dice >> 16) as u16
}

/// `way` turned to the left.
fn turned(way: Vec2Fp, angle: u16) -> Vec2Fp {
    let (cos, sin) = cos_sin(angle);
    Vec2Fp::new(mul(way.x, cos) + mul(way.z, sin), mul(way.z, cos) - mul(way.x, sin))
}

/// Places in ranks round a side's start, light mechs in front and full ones at the back, on ground where
/// nothing stands. The first full mech has the start itself.
fn muster(arena: &Arena, side: usize, full: usize, light: usize) -> [Vec<Vec3Fp>; 2] {
    let (start, yaw) = arena.spawns[side];
    let whole = vec![PropState::default(); arena.props().len()];
    let ahead = forward(yaw);
    let right = Vec2Fp::new(-ahead.z, ahead.x);
    // By rank, and in each from the middle outward.
    let ranks = |first: i32, step: i32, apart: i32, count: usize| {
        let places = (0..24).flat_map(move |rank| {
            (0..13).map(move |file: i32| (first + rank * step, (file + 1) / 2 * if file % 2 == 0 { -1 } else { 1 }))
        });
        let places =
            places.map(move |(front, file)| start.flat() + ahead.scaled(fp_int(front)) + right.scaled(fp_int(file * apart)));
        if arena.space.is_some() {
            // The light ones at several heights. The first full one is at the start's own.
            let level = |(index, at): (usize, Vec2Fp)| {
                let up = if apart < 40 { FLOORS[index % FLOORS.len()] } else { 0 };
                start.with_flat(at) + Vec3Fp::up(fp_int(up))
            };
            let mut found: Vec<Vec3Fp> = places
                .enumerate()
                .map(level)
                .filter(|at| arena.is_open(*at + Vec3Fp::up(fp_int(8)), fp_int(16)))
                .take(count)
                .collect();
            found.resize(count, start);
            return found;
        }
        let clear = |at: &Vec2Fp| {
            let room = fp_int(6);
            let inside = at.x.abs().max(at.z.abs()) < arena.half - room;
            // The ground may be made of blocks too, with holes between them. Thin ice is no place to wait.
            let taken =
                |(solid, prop): (&Solid, Option<usize>)| (prop.is_some() || solid.max.y > start.y) && solid.under(*at, room);
            let firm = if arena.storm.is_some() { arena.holds(*at, start.y, room) } else { arena.ground_at(*at) == 0 };
            inside && firm && !arena.standing(&whole).any(taken)
        };
        let mut found: Vec<Vec3Fp> = places.filter(clear).take(count).map(|at| start.with_flat(at)).collect();
        // No arena is this full, but nobody may be left without a place.
        found.resize(count, start);
        found
    };
    let mut mechs = ranks(0, -34, 40, full);
    if let Some(first) = mechs.first_mut() {
        *first = start;
    }
    [mechs, ranks(36, 26, 24, light)]
}

impl World {
    /// Two sides, each with a full mech for each of its loadouts and this many light ones. The first
    /// side's full mechs come first in [`World::mechs`].
    pub fn for_battle(arena: Arena, tuning: Tuning, sides: [&[Loadout]; 2], light: usize) -> Self {
        let arena_is_solid = arena.space.is_none();
        let mut world = Self::with_loadouts(arena, tuning, &[]);
        let (mut starts, mut troops) = (Vec::new(), Vec::new());
        for (side, loadouts) in sides.iter().enumerate() {
            let yaw = world.arena.spawns[side].1;
            let [full, places] = muster(&world.arena, side, loadouts.len(), light);
            for (at, &loadout) in full.into_iter().zip(loadouts.iter()) {
                starts.push((at, yaw));
                world.mechs.push(Mech::with_loadout(at, yaw, &tuning, loadout));
            }
            troops.extend(places.into_iter().enumerate().map(|(index, at)| Troop {
                side: side as u8,
                // The last squad of three brings rockets.
                kind: if index / SQUAD % 3 == 2 { TroopKind::Rocketeer } else { TroopKind::Lancer },
                position: at,
                velocity: Vec3Fp::ZERO,
                yaw,
                grounded: arena_is_solid,
                armor: tuning.troop_armor,
                down_ticks: 0,
                asleep: 0,
                stays: false,
                sent: false,
                gun: Mount::default(),
                target: None,
                misses: false,
                post: at,
                heading: Vec3Fp::ZERO,
                knack: Knack::default(),
            }));
        }
        let crowd = world.mechs.len() + troops.len();
        assert!(crowd <= usize::from(u8::MAX), "a unit's number has to fit in a byte");
        let full_strength = tuning.battle_strength.to_num();
        world.battle = Some(Battle {
            strength: [full_strength; 2],
            full_strength: [full_strength; 2],
            winner: None,
            first_side: sides[0].len(),
            starts,
            arms: TroopKind::ALL.map(|kind| kind.arms(&tuning)).into(),
            squads: (0..light.div_ceil(SQUAD) * 2)
                .map(|index| Squad { way: if index % 2 == 0 { 1 } else { -1 }, ..Squad::default() })
                .collect(),
            hush: vec![0; crowd],
            dice: 77,
            troops,
        });
        world
    }

    /// Moves every light mech by itself and lets it shoot.
    pub(crate) fn march(&mut self) {
        self.trample();
        // They leave what stands fixed to the full mechs.
        let units: Vec<Unit> = self.units().take(self.sought()).map(|(_, unit)| unit).collect();
        let Some(mut battle) = self.battle.take() else {
            return;
        };
        battle.arms.clear();
        battle.arms.extend(TroopKind::ALL.map(|kind| kind.arms(&self.tuning)));
        battle.hush.iter_mut().for_each(|wait| *wait = wait.saturating_sub(1));
        let first = self.mechs.len();
        let plans = (0..battle.squads.len()).filter(|squad| (self.tick + *squad as u32 * 7).is_multiple_of(PLAN));
        let (flies, drill) = (self.light_ones_fly(), self.drill());
        let knows = [0, 1].map(|side| self.knows_the_tide(side));
        let fixed = first + battle.troops.len();
        for squad in plans {
            if !self.contest.as_ref().is_some_and(|contest| battle.carry_out(squad, contest, first, &units, &self.tuning, flies))
            {
                // The cells of a siege gun are for those who are sent there.
                let units = if self.contest.is_some() { &units[..fixed] } else { &units };
                battle.plan(squad, first, units, &drill, flies, fixed);
            }
        }
        let (mut smashed, mut wrecked) = (Vec::new(), Vec::new());
        for index in 0..battle.troops.len() {
            let me = first + index;
            if !battle.troops[index].alive() {
                wrecked.extend(battle.troops[index].wreck(self, &units, me));
                battle.come_back(index, self);
                continue;
            }
            if battle.troops[index].asleep > 0 {
                let troop = &mut battle.troops[index];
                troop.asleep -= u16::from(!troop.sleeps());
                continue;
            }
            if self.arrives(me) {
                continue;
            }
            battle.make_way(index, first, &units);
            let flies = flies || battle.troops[index].kind.flies();
            if !battle.goes_its_own_way(index, self, &units) && (self.tick + index as u32).is_multiple_of(LOOK) {
                battle.look_ahead(index, self);
            }
            let troop = &mut battle.troops[index];
            let (at, velocity, grounded) = (troop.position, &mut troop.velocity, &mut troop.grounded);
            self.arena.vents.iter().for_each(|vent| vent.lift(self.tick, at, velocity, grounded));
            if let Some(surge) = self.arena.surge.filter(|_| knows[usize::from(troop.side)]) {
                surge.hop(self.tick, at, velocity, grounded);
            }
            let ride = Ride::begin(&self.arena.lanes, troop.position, &mut troop.velocity);
            let mut ground = Ground::new(&self.arena, &mut self.props, &self.tuning, troop.kind.size());
            if let Some(breach) = &self.arena.breach {
                let (at, velocity) = (&mut troop.position, &mut troop.velocity);
                breach.drag(self.tick, at, velocity, troop.grounded, &mut ground, self.tuning.step_height);
            }
            if let Some(gale) = self.mission.as_mut().and_then(|mission| mission.gale.as_mut()) {
                let share = gale::share(&self.tuning, troop.grounded, Fp::ONE);
                let step = self.tuning.step_height;
                gale.carry(me, &mut troop.position, share, &mut ground, step, &self.tuning);
            }
            if flies {
                troop.fly(&self.tuning, &mut ground);
                smashed.extend(ground.smashed.into_iter().map(|(prop, way)| (prop, way, me)));
                battle.shoot(index, self, &units);
                continue;
            }
            let follows = troop.target.is_some_and(|target| units[usize::from(target)].position.y < 0);
            let floor = self.arena.deck_under(troop.position.flat(), troop.position.y).unwrap_or(Fp::ZERO);
            if let Some(speed) = troop.walk(&drill, &mut ground, follows, floor) {
                self.events.push(Event { mech: me, kind: EventKind::Landed { speed } });
            }
            ride.end(&mut troop.position, &mut troop.velocity);
            smashed.extend(ground.smashed.into_iter().map(|(prop, way)| (prop, way, me)));
            battle.shoot(index, self, &units);
        }
        self.battle = Some(battle);
        for (prop, way, by) in smashed {
            self.break_prop(prop, way, by);
        }
        wrecked.into_iter().for_each(|wrecked: Wrecked| self.wreck_bursts(&wrecked));
    }

    /// A full mech that is fast enough goes straight through enemy light ones.
    fn trample(&mut self) {
        for index in 0..self.mechs.len() {
            let mech = &self.mechs[index];
            let fast = self.tuning.troop_trample;
            let velocity = if self.arena.space.is_some() { mech.velocity } else { Vec3Fp::ZERO.with_flat(mech.velocity.flat()) };
            // Whoever lunges has a blade in front, and cuts whom it comes to.
            let cuts = mech.blade.lunging();
            if !mech.alive() || cuts || velocity.length_squared() < wide_mul(fast, fast) {
                continue;
            }
            for victim in self.mechs.len()..self.first_fixture() {
                let (mech, unit) = (self.unit(index), self.unit(victim));
                if unit.alive && unit.side != mech.side && inside(&mech, &unit).is_some() {
                    self.tell(victim, EventKind::Blasted { damage: self.tuning.troop_armor, by: index });
                    if self.rewards_nerve() {
                        self.tell(index, EventKind::Rammed { other: victim, at: unit.middle(), speed: mech.velocity.length() });
                    }
                    self.hurt(victim, index, Fp::MAX, Fp::ZERO, mech.velocity.flat());

                    let slower = Fp::ONE - self.tuning.smash_slows / 100;
                    let mech = &mut self.mechs[index];
                    mech.velocity = mech.velocity.with_flat(mech.velocity.flat().scaled(slower));
                }
            }
        }
    }

    pub(crate) fn hurt_troop(&mut self, victim: usize, by: usize, damage: Fp, push: Vec2Fp) {
        /// It weighs that much less than a full mech.
        const LIGHTER: Fp = Fp::lit("1.6");
        let (tick, first, tuning) = (self.tick, self.mechs.len(), self.tuning);
        let Some(battle) = &mut self.battle else {
            return;
        };
        let troop = &mut battle.troops[victim - first];
        if !troop.alive() {
            return;
        }
        troop.armor = (troop.armor - troop.takes(damage, push, &tuning)).max(Fp::ZERO);
        troop.velocity = troop.velocity.with_flat(troop.velocity.flat() + push.scaled(LIGHTER));
        if troop.armor > 0 {
            return;
        }
        // Not the very next wave if that is about to come.
        troop.down_ticks = (WAVE - tick % WAVE + if tick % WAVE > WAVE * 2 / 3 { WAVE } else { 0 }) as u16;
        troop.falls(by, &tuning);
        troop.gun = Mount::default();
        troop.target = None;
        self.count_kill(victim, by);
        self.tell(victim, EventKind::Destroyed { by });
        self.lose(victim);
    }

    /// Only full mechs keep count, and blowing itself or a friend up is nobody's kill.
    pub(crate) fn count_kill(&mut self, victim: usize, by: usize) {
        let side = self.side(victim);
        if by < self.mechs.len() && self.side(by) != side {
            let mech = &mut self.mechs[by];
            mech.kills = mech.kills.saturating_add(1);
            self.fells(victim, by);
        }
    }

    /// Takes a destroyed unit off its side's strength.
    pub(crate) fn lose(&mut self, unit: usize) {
        let (side, worth) = (self.side(unit), if self.is_mech(unit) { MECH_WORTH } else { 1 });
        if let Some(battle) = &mut self.battle
            && battle.winner.is_none()
        {
            let left = &mut battle.strength[usize::from(side)];
            *left = left.saturating_sub(worth);
            if *left == 0 {
                battle.winner = Some(1 - side);
            }
        }
    }
}

/// How far two bodies are into each other, seen from above, and nothing if they don't touch.
fn inside(a: &Unit, b: &Unit) -> Option<Fp> {
    let reach = a.size.radius + b.size.radius;
    let gap = b.position - a.position;
    let level = gap.y < a.size.height && -gap.y < b.size.height;
    let near = gap.x.abs() < reach && gap.z.abs() < reach;
    (level && near && gap.flat().length_squared() < wide_mul(reach, reach)).then(|| reach - gap.flat().length())
}

impl Battle {
    /// Lets light mechs take turns at more than each other and the full mechs.
    pub(crate) fn make_room(&mut self, sought: usize) {
        self.hush.resize(sought, 0);
    }

    /// Brings a destroyed light mech back when its wave comes.
    fn come_back(&mut self, index: usize, world: &mut World) {
        let first = world.mechs.len();
        let troop = &mut self.troops[index];
        if self.winner.is_some() || troop.down_ticks == 1 && world.has_run_out(troop.side) {
            return;
        }
        troop.down_ticks -= 1;
        if troop.down_ticks > 0 {
            return;
        }
        let (start, yaw) = world.comes_from(usize::from(troop.side), troop.kind.flies());
        // Everybody over a place of their own, further back than where they first stood.
        let each = self.troops.len() / 2;
        let place = index % each.max(1);
        let ahead = forward(yaw);
        let right = Vec2Fp::new(-ahead.z, ahead.x);
        let (file, rank) = ((place % 9) as i32 - 4, (place / 9) as i32);
        let at = start.flat() + right.scaled(fp_int(file * 26)) - ahead.scaled(fp_int(40 + rank * 26));
        let troop = &mut self.troops[index];
        let flies = world.light_ones_fly() || troop.kind.flies();
        troop.position = Vec3Fp::up(start.y + DROP).with_flat(at);
        troop.velocity = Vec3Fp::up(-DROP_SPEED);
        if flies {
            // Out of the dark behind its side, and not from above.
            let over = if world.light_ones_fly() { Fp::ZERO } else { OVER_GROUND };
            troop.position.y = start.y + over + fp_int(FLOORS[place % FLOORS.len()]);
            troop.velocity = Vec3Fp::ZERO.with_flat(ahead.scaled(COMES_IN));
        }
        // Those of a drop come down in shells of their own.
        if world.mission.is_some() && world.drop().is_none() {
            // From much further off than in a battle, down to not quite as high.
            if !flies {
                troop.position.y = start.y + DROP / 2;
            }
            if let Some(from) = world.come_flying(first + index, troop.position, yaw, troop.velocity) {
                troop.position = from;
            }
        }
        troop.grounded = false;
        troop.asleep = 0;
        troop.yaw = yaw;
        troop.armor = troop.kind.armor(&world.tuning);
        troop.post = troop.position;
        troop.heading = Vec3Fp::ZERO;
        troop.knack = Knack::default();
        world.events.push(Event { mech: first + index, kind: EventKind::Respawned });
    }

    /// The light mechs of a squad, by place in [`Battle::troops`].
    fn members(&self, squad: usize) -> std::ops::Range<usize> {
        let each = self.troops.len() / 2;
        let (side, number) = (squad / each.div_ceil(SQUAD), squad % each.div_ceil(SQUAD));
        side * each + number * SQUAD..side * each + ((number + 1) * SQUAD).min(each)
    }

    /// Picks whom a squad goes for, and where each of it stands to do so.
    fn plan(&mut self, squad: usize, first: usize, units: &[Unit], tuning: &Tuning, in_space: bool, fixed: usize) {
        /// Metres that another squad of its side being after somebody is worth.
        const TAKEN: Fp = fp_int(260);
        /// Metres that staying with the same target is worth.
        const LOYAL: Fp = fp_int(90);
        /// From one place in the arc to the next, and in each of the squad's steps round it.
        const APART: i32 = 17;
        const SHIFT: i32 = 5;
        const MOST_SHIFT: i8 = 6;
        let members: Vec<usize> = self.members(squad).filter(|member| self.troops[*member].alive()).collect();
        let Some(&one) = members.first() else {
            self.squads[squad].target = None;
            return;
        };
        let side = self.troops[one].side;
        let sum = members.iter().fold(Vec3Fp::ZERO, |sum, member| {
            let at = self.troops[*member].position;
            sum + Vec3Fp::new(at.x / SQUAD as i32, at.y / SQUAD as i32, at.z / SQUAD as i32)
        });
        let share = Fp::from_num(SQUAD) / members.len() as i32;
        let centre = sum.scaled(share);
        // Those of one squad count as one.
        let group = |unit: usize| unit.checked_sub(first).map_or(unit, |troop| 1_000 + troop / SQUAD);
        let others = self
            .squads
            .iter()
            .enumerate()
            .filter(|(other, _)| *other != squad && self.troops[self.members(*other).start].side == side);
        let taken: Vec<usize> = others.filter_map(|(_, other)| Some(group(usize::from(other.target?)))).collect();
        let current = self.squads[squad].target.map(|target| group(usize::from(target)));
        let cost = |&(unit, foe): &(usize, &Unit)| {
            let after = taken.iter().filter(|taken| **taken == group(unit)).count() as i32;
            let loyal = if current == Some(group(unit)) { LOYAL } else { Fp::ZERO };
            (foe.position - centre).length() + TAKEN * after - loyal
        };
        let foes = units.iter().enumerate().filter(|(_, unit)| unit.alive && unit.side != side);
        // What stands fixed and can be gone for is a rocket. Some squads want that and nothing else.
        let rocket = units.iter().enumerate().skip(fixed).find(|(_, unit)| unit.alive && unit.side != side);
        let rocket = rocket.filter(|_| if in_space { squad % 3 == 2 } else { squad % 3 != 1 });
        let foes = foes.filter(|(unit, _)| *unit < fixed);
        let best = rocket.map(|(unit, _)| unit).or_else(|| foes.min_by_key(cost).map(|(unit, _)| unit));
        let plan = &mut self.squads[squad];
        plan.target = best.map(|unit| unit as u8);
        plan.shift += plan.way;
        if plan.shift.abs() >= MOST_SHIFT {
            plan.way = -plan.way;
        }
        let shift = i32::from(plan.shift) * SHIFT;
        let Some(target) = best else {
            for member in members {
                (self.troops[member].target, self.troops[member].post) = (None, self.troops[member].position);
            }
            return;
        };
        // Against another squad, everyone takes on somebody else of it.
        let mut each = vec![target];
        if target >= first && target < fixed {
            let same =
                units.iter().enumerate().filter(|(unit, foe)| *unit >= first && foe.alive && group(*unit) == group(target));
            each = same.map(|(unit, _)| unit).collect();
        }
        let back = (centre - units[target].position).flat();
        let back = if back == Vec2Fp::ZERO { Vec2Fp::new(Fp::ONE, Fp::ZERO) } else { back.normalized() };
        for (place, &member) in members.iter().enumerate() {
            let target = each[place % each.len()];
            let troop = &mut self.troops[member];
            let round = place as i32 * APART - (members.len() as i32 - 1) * APART / 2 + shift;
            // From further off where it is as large as that.
            let far = troop.kind.range(tuning) + if target >= fixed { ROCKET } else { Fp::ZERO };
            let out = turned(back, degrees(fp_int(round)) as u16).scaled(far);
            (troop.target, troop.sent) = (Some(target as u8), false);
            let up = if in_space || troop.kind.flies() { FLOORS[(place + squad) % FLOORS.len()] + shift / 2 } else { 0 };
            let over = if troop.kind.flies() && !in_space { OVER_GROUND } else { Fp::ZERO };
            if !troop.stays {
                troop.post = units[target].position + Vec3Fp::up(over + fp_int(up)).with_flat(out);
            }
        }
    }

    /// Steps out of what it stands in: full mechs don't give way, and light ones do by half.
    fn make_way(&mut self, index: usize, first: usize, units: &[Unit]) {
        let me = self.troops[index].unit();
        let mut moved = Vec2Fp::ZERO;
        for (other, unit) in units.iter().enumerate().filter(|(other, unit)| *other != first + index && unit.alive) {
            let Some(deep) = inside(&me, unit) else {
                continue;
            };
            let away = (me.position - unit.position).flat();
            // On the same spot, each goes a way of its own.
            let away = if away == Vec2Fp::ZERO { forward((index * 9_973) as u16) } else { away.normalized() };
            moved = moved + away.scaled(if other < first { deep } else { deep / 2 });
        }
        let troop = &mut self.troops[index];
        troop.position = troop.position.with_flat(troop.position.flat() + moved);
    }

    /// Finds a way toward its post that nothing stands in.
    fn look_ahead(&mut self, index: usize, world: &World) {
        /// Degrees off the straight way, the smallest first.
        const TRIES: [i32; 8] = [0, 30, -30, 60, -60, 95, -95, 140];
        /// This near its post it is there.
        const THERE: Fp = fp_int(7);
        /// This much deck has to be round every place it goes to.
        const SURE: Fp = fp_int(4);
        let troop = &mut self.troops[index];
        // Out of a channel first, if the forge's wave is on its way.
        if world.wave_comes(troop.position) {
            let out = world.arena.melts.iter().find_map(|melt| melt.way_out(troop.position.flat()));
            troop.heading = Vec3Fp::ZERO.with_flat(out.unwrap_or_default());
            return;
        }
        if troop.stays {
            troop.heading = Vec3Fp::ZERO;
            return;
        }
        // Without a line to its target it has to come closer, whatever its post is.
        let middle = troop.unit().middle();
        let target = troop.target.map(usize::from).filter(|target| world.is_mech(*target) && !troop.sent);
        let hidden = target.map(|target| world.mechs[target].middle()).filter(|at| !world.in_sight(middle, *at));
        let goal = hidden.unwrap_or(troop.post);
        if world.light_ones_fly() || troop.kind.flies() {
            let there = (goal - troop.position).length() < THERE * 2;
            let next = world.arena.way_round(middle, goal);
            let way = world.arena.feel_ahead(&world.props, middle, next, FEELER * 3 / 2, index);
            troop.heading = if there { Vec3Fp::ZERO } else { way };
            return;
        }
        let goal = world.arena.next_deck(troop.position, goal.flat()).unwrap_or(goal.flat());
        let way = goal - troop.position.flat();
        if way.length_squared() < wide_mul(THERE, THERE) {
            troop.heading = Vec3Fp::ZERO;
            return;
        }
        let way = way.normalized();
        // Half of them go round the other side.
        let hand = if index.is_multiple_of(2) { 1 } else { -1 };
        let from = troop.position + Vec3Fp::up(fp_int(4));
        let ways = TRIES.map(|off| turned(way, degrees(fp_int(off * hand)) as u16));
        let clear = |way: &Vec2Fp| {
            let step = Vec3Fp::ZERO.with_flat(way.scaled(FEELER));
            let near = troop.position.flat() + way.scaled(FEELER / 2);
            world.arena.first_touch_nearby(&world.props, from, step).is_none()
                && world.arena.holds(near, troop.position.y, SURE)
                && !world.wave_comes(troop.position + step)
        };
        let back = if world.arena.storm.is_none() { -way } else { Vec2Fp::ZERO };
        troop.heading = Vec3Fp::ZERO.with_flat(ways.into_iter().find(clear).unwrap_or(back));
    }

    /// Turns to its target and shoots at it when it is its turn.
    fn shoot(&mut self, index: usize, world: &mut World, units: &[Unit]) {
        /// It has to face its target this well to open fire: 15 degrees.
        const FACING: i32 = 0x0AAA;
        let me = world.mechs.len() + index;
        let tuning = world.tuning;
        let fixed = world.mechs.len() + self.troops.len();
        let troop = &mut self.troops[index];
        troop.gun.wait = troop.gun.wait.saturating_sub(1);
        troop.gun.next = troop.gun.next.saturating_sub(1);
        // One that was destroyed earlier in this tick is only known to be so in the next.
        let target = troop.target.map(usize::from).filter(|target| units[*target].alive);
        let way = target.map(|target| (units[target].position - troop.position).flat()).filter(|way| *way != Vec2Fp::ZERO);
        let want = match way {
            Some(way) => yaw_of(way),
            None if troop.heading.flat() != Vec2Fp::ZERO => yaw_of(troop.heading.flat()),
            None => troop.yaw,
        };
        troop.yaw = turn_toward(troop.yaw, want, turn_per_tick(troop.kind.turn(&tuning)));
        let Some(target) = target else {
            (troop.gun.windup, troop.gun.left) = (0, 0);
            troop.knack = Knack::default();
            return;
        };

        let gun = &mut troop.gun;
        if gun.windup > 0 {
            gun.windup -= 1;
            if gun.windup == 0 {
                (gun.left, gun.next) = (troop.kind.rounds(&tuning), 0);
            }
            self.takes_aim(index, world, &units[target]);
        }
        let troop = &mut self.troops[index];
        if troop.gun.left > 0 {
            if troop.kind.streams() {
                self.swings(index, world, &units[target]);
            }
            let troop = &mut self.troops[index];
            if troop.gun.next == 0 {
                self.fire(index, world, target, units);
            }
            return;
        }
        let faces = i32::from(want.wrapping_sub(troop.yaw) as i16).abs() < FACING;
        let ready =
            troop.gun.wait == 0 && troop.gun.windup == 0 && (troop.grounded || troop.kind.flies() || world.light_ones_fly());
        if !ready || !faces || self.hush[target] > 0 || tuning.bot_fights == 0 || world.light_ones_hold_fire() {
            return;
        }
        let (from, to) = (troop.unit().middle(), units[target].middle());
        // Nothing hides a rocket.
        let large = target >= fixed && world.contest.is_none();
        let reach = troop.kind.range(&tuning) * 3 / 2 + if large { ROCKET } else { Fp::ZERO };
        if (to - from).length_squared() > wide_mul(reach, reach) || !large && !world.in_sight(from, to) {
            // It costs too much to ask in every tick.
            troop.gun.wait = 20;
            return;
        }
        // A lance has to point at them.
        let stiff = troop.kind != TroopKind::Rocketeer && !troop.kind.flies() && !world.arena.space.is_some();
        if stiff && world.too_steep_for_light_ones(to - from) {
            troop.gun.wait = 20;
            return;
        }
        // Rockets home, so one that is not to aim at its target needs somebody else to send them to.
        let spares = !world.may_aim(target);
        if spares && troop.kind == TroopKind::Rocketeer && somebody_near(units, target).is_none() {
            troop.gun.wait = 20;
            return;
        }
        if self.enough_at_it(index, target, &tuning) || !self.is_in_place(index, &units[target], &tuning) {
            self.troops[index].gun.wait = 20;
            return;
        }
        // Up to a third more, so that they don't fall into step.
        let troop = &mut self.troops[index];
        let reload = troop.kind.reload(&tuning) / world.rallied(troop.side, troop.position);
        let reload = reload + mul(reload, Fp::from_bits(i32::from(roll(&mut self.dice)))) / 3;
        troop.gun.wait = ticks(reload).max(1);
        troop.gun.windup = ticks(troop.kind.windup(&tuning)).max(1);
        troop.misses = spares;
        if !spares {
            world.take_aim(target);
        }
        // They take turns at a full mech, and care less among themselves.
        let turn = if world.is_mech(target) { world.turn_of_light_ones(target) } else { ticks(tuning.troop_gap / 3) };
        self.hush[target] = turn * troop.kind.turns();
        if troop.kind != TroopKind::Rocketeer {
            world.events.push(Event { mech: me, kind: EventKind::CannonWindup });
        }
    }

    fn fire(&mut self, index: usize, world: &mut World, target: usize, units: &[Unit]) {
        let me = world.mechs.len() + index;
        let troop = &mut self.troops[index];
        troop.gun.left -= 1;
        let from = troop.muzzle();
        // Not through a wall that its gun sticks into.
        let middle = troop.unit().middle();
        let from = if world.arena.first_touch_nearby(&world.props, middle, from - middle).is_some() { middle } else { from };
        let mut off = || Fp::from_bits(i32::from(roll(&mut self.dice)) * 2 - 65_536);
        let wide = mul(troop.kind.spread(&world.tuning), Fp::lit("0.01745"));
        let miss = Vec3Fp::new(off(), off() / 2, off()).scaled(wide);
        let arms = &self.arms[troop.kind as usize];
        match troop.kind {
            TroopKind::Lancer | TroopKind::Garfish => {
                let speed = arms.cannon_speed;
                let point = lead(from, &units[target], speed);
                let point = if troop.misses {
                    wide_of(&units[target], point, from, &mut self.dice)
                } else {
                    world.lags_behind(target, &units[target], point, &mut self.dice)
                };
                let way = ((point - from).normalized() + miss).normalized();
                world.send_off(me, troop.kind.weapon(), 0, from, way.scaled(speed));
            }
            TroopKind::Rocketeer => {
                troop.gun.next = ticks(arms.missile_gap).max(1);
                let ahead = forward(troop.yaw);
                let side = Vec2Fp::new(-ahead.z, ahead.x).scaled(if troop.gun.left.is_multiple_of(2) {
                    Fp::lit("0.35")
                } else {
                    Fp::lit("-0.35")
                });
                let way = (Vec3Fp::up(Fp::lit("0.8")).with_flat(ahead + side) + miss).normalized();
                world.send_off(me, troop.kind.weapon(), 0, from, way.scaled(fp_int(70)));
                let target = if troop.misses { somebody_near(units, target).unwrap_or(target) } else { target };
                world.projectiles.last_mut().expect("just launched").target = Some(target as u8);
            }
            TroopKind::Drummer | TroopKind::Skate => {
                troop.gun.next = ticks(arms.rotary_gap).max(1);
                let way = (troop.knack.sight + miss).normalized();
                world.send_off(me, troop.kind.weapon(), 0, from, way.scaled(arms.rotary_speed));
            }
            // Side by side if there are two, so that they are as wide as they look.
            TroopKind::Stoker | TroopKind::Grouper => {
                let way = (troop.knack.sight - troop.eye()).normalized();
                world.send_off(me, troop.kind.weapon(), 0, from, way.scaled(arms.plasma_speed));
            }
        }
    }

    /// The first two full mechs in each other's place: see [`World::mirrored`].
    pub(crate) fn mirror(&mut self) {
        self.starts.swap(0, 1);
        self.hush.swap(0, 1);
        self.squads.iter_mut().filter_map(|squad| squad.target.as_mut()).for_each(turn);
        for troop in &mut self.troops {
            troop.target.iter_mut().for_each(turn);
            troop.knack.mirror();
        }
    }

    /// Adds everything that can change a later step. Taken apart by name, so that a new field does not
    /// compile until it is added here.
    pub(crate) fn add_to(&self, sum: &mut Checksum) {
        // The arms follow from the tuning, and the sides and starts never change.
        let Self { troops, strength, full_strength, winner, first_side: _, starts: _, arms: _, squads, hush, dice } = self;
        for troop in troops {
            let Troop {
                side,
                kind,
                position,
                velocity,
                yaw,
                grounded,
                armor,
                down_ticks,
                asleep,
                stays,
                sent,
                gun,
                target,
                misses,
                post,
                heading,
                knack,
            } = troop;
            if *asleep > 0 {
                sum.add(i64::from(*asleep));
            }
            if *stays {
                sum.add(1);
            }
            if *sent {
                sum.add(1);
            }
            let Mount { wait, windup, left, next } = gun;
            for value in [yaw, down_ticks, wait, windup, left, next] {
                sum.add(i64::from(*value));
            }
            sum.add(i64::from(*side) << 16 | (*kind as i64) << 8 | i64::from(*grounded));
            sum.add(target.map_or(-1, i64::from));
            if *misses {
                sum.add(1);
            }
            sum.fp(*armor);
            for place in [position, velocity, post, heading] {
                sum.vec3(*place);
            }
            knack.add_to(sum);
        }
        for Squad { target, shift, way } in squads {
            sum.add(target.map_or(-1, i64::from));
            sum.add(i64::from(*shift) << 8 | i64::from(*way as u8));
        }
        let [full, theirs] = full_strength;
        // The same for both, unless one side brings more.
        for value in strength.iter().chain(hush).chain([full]).chain((theirs != full).then_some(theirs)) {
            sum.add(i64::from(*value));
        }
        sum.add(winner.map_or(-1, i64::from));
        sum.add(i64::from(*dice));
    }
}
