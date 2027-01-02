//! What there is to fight over in a large battle, besides each other.
//!
//! Three **relays** stand between the two sides, and whoever has more of their own within the ring round one takes it over. The
//! side that holds more relays than the other calls down its **siege gun** with them. That lands on its own half, takes aim for a while
//! and then fires, which costs the other side a good part of its strength. Until then it can be broken: its three cells lie
//! open. But it stands in a field that stops every shot from outside, so somebody has to go in there.
//!
//! So there is something to capture, something to defend and something to destroy, and never all of it in one place. None of it
//! takes long to shoot through: what it takes is to be there in time.
//!
//! A gun that fires burns out the relays that called it down. Nobody holds those after that, and so whoever is ahead has to
//! begin again like everybody else.
//!
//! Who of the bots and the light mechs goes where is in errands.rs.

mod errands;

use crate::arena::Arena;
use crate::fixtures::{Fixture, FixtureKind};
use crate::math::{Fp, Vec2Fp, Vec3Fp, approach, fp_int, mul, ticks, wide_mul, yaw_of};
use crate::mech::forward;
use crate::props::PropState;
use crate::units::Unit;
use crate::world::{Checksum, EventKind, World};
pub use errands::{Errand, Job};

/// How many cells a siege gun has.
pub const CELLS: usize = 3;
/// How far from the middle of the gun each of them is.
pub const CELL_OUT: Fp = fp_int(15);
/// Nobody gets into a gun or a cell: how far from their middles that is.
const BODY: Fp = fp_int(7);
const CELL: Fp = fp_int(3);
/// How high over a relay or a gun whoever flies there still counts.
const HIGH: Fp = fp_int(70);
/// What a full mech counts for at a relay, next to a light one.
const FULL: i32 = 3;
/// How high a gun comes down from.
pub const FALLS_FROM: Fp = fp_int(420);
/// Ticks from when a gun fires to when that strikes, and for how long there is something to see of it after that.
pub const STRIKES: u16 = 75;
pub const COOLS: u16 = 150;
/// Ticks for which one that was broken still burns.
pub const BURNS: u16 = 240;

/// A place to take and to hold.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Relay {
    pub at: Vec3Fp,
    /// How far it is on its way to one side or the other: 1 is all the first side's, and -1 all the second's.
    pub pull: Fp,
    /// Who holds it.
    pub owner: Option<u8>,
    /// How much of each side is there, a full mech counting for three.
    pub there: [u8; 2],
}

/// What a siege gun is doing.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    /// It isn't there.
    #[default]
    Away,
    /// It comes down, and is there in so many ticks.
    Comes(u16),
    /// It takes aim, and fires in so many.
    Aims(u16),
    /// It has fired. That strikes, and then the gun goes.
    Fires(u16),
    /// It was broken, and burns.
    Broken(u16),
}

/// The siege gun of a side.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SiegeGun {
    /// Where it stands when it is there.
    pub at: Vec3Fp,
    pub yaw: u16,
    pub phase: Phase,
    /// How much of what it takes to call it down there is, from 0 to 1.
    pub charge: Fp,
}

/// What there is to fight over.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Contest {
    /// The one near the first side, the one in the middle, and the one near the second side.
    pub relays: [Relay; 3],
    /// Of each side.
    pub guns: [SiegeGun; 2],
    /// How far round each of those its field reaches.
    pub field: Fp,
    /// The cells of the first side's gun, and then those of the other's.
    pub(crate) cells: Vec<Fixture>,
    /// Where each full mech is sent, and each squad.
    pub(crate) full: Vec<Option<Errand>>,
    pub(crate) squads: Vec<Option<Errand>>,
}

/// Something that happened to one of those.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum News {
    /// A side took this relay, or nobody holds it any more.
    Taken {
        relay: usize,
        side: u8,
    },
    Lost {
        relay: usize,
    },
    /// A side's gun is on its way down, and then it stands.
    GunComes {
        side: u8,
    },
    GunLands {
        side: u8,
    },
    /// It fires, and that strikes the other side.
    GunFires {
        side: u8,
    },
    GunStrikes {
        side: u8,
    },
    /// Its last cell broke, and all of it goes up.
    GunBreaks {
        side: u8,
    },
}

impl SiegeGun {
    /// Whether it is there to be broken.
    pub fn stands(&self) -> bool {
        matches!(self.phase, Phase::Aims(_))
    }

    /// Whether there is anything to do about it: it stands, or is about to.
    pub fn matters(&self) -> bool {
        matches!(self.phase, Phase::Aims(_) | Phase::Comes(_))
    }

    /// Where this one of its cells stands.
    pub fn cell(&self, index: usize) -> Vec3Fp {
        let yaw = self.yaw.wrapping_add((index * 65_536 / CELLS) as u16);
        self.at.with_flat(self.at.flat() + forward(yaw).scaled(CELL_OUT))
    }

    /// Whether a place is in its field.
    fn shelters(&self, at: Vec3Fp, field: Fp) -> bool {
        let gap = at - self.at;
        let near = gap.x.abs().max(gap.y.abs()).max(gap.z.abs()) < field;
        near && gap.length_squared() < wide_mul(field, field)
    }
}

impl Relay {
    fn add_to(&self, sum: &mut Checksum) {
        let Self { at, pull, owner, there: _ } = self;
        sum.vec3(*at);
        sum.fp(*pull);
        sum.add(owner.map_or(-1, i64::from));
    }
}

impl Contest {
    /// How many relays a side holds.
    pub fn held(&self, side: u8) -> usize {
        self.relays.iter().filter(|relay| relay.owner == Some(side)).count()
    }

    /// Where this full mech was sent, if it was. Nobody counts on a person to go.
    pub fn sent(&self, mech: usize) -> Option<Errand> {
        self.full.get(mech).copied().flatten()
    }

    /// The cells of a side's gun.
    pub fn cells(&self, side: u8) -> &[Fixture] {
        &self.cells[usize::from(side) * CELLS..][..CELLS]
    }

    /// Adds everything that can change a later step.
    pub(crate) fn add_to(&self, sum: &mut Checksum) {
        // Who is there is counted anew in every step.
        let Self { relays, guns, field, cells, full, squads } = self;
        sum.fp(*field);
        relays.iter().for_each(|relay| relay.add_to(sum));
        for SiegeGun { at, yaw, phase, charge } in guns {
            sum.vec3(*at);
            sum.fp(*charge);
            let (kind, left) = match phase {
                Phase::Away => (0, 0),
                Phase::Comes(left) => (1, *left),
                Phase::Aims(left) => (2, *left),
                Phase::Fires(left) => (3, *left),
                Phase::Broken(left) => (4, *left),
            };
            sum.add(i64::from(*yaw) << 32 | kind << 16 | i64::from(left));
        }
        cells.iter().for_each(|cell| cell.add_to(sum));
        full.iter().chain(squads).for_each(|errand| sum.add(errand.map_or(-1, Errand::number)));
    }

    /// The first two full mechs in each other's place: see [`World::mirrored`].
    pub(crate) fn mirror(&mut self) {
        self.full.swap(0, 1);
    }
}

/// Where all of it stands, if there is room for it: the relays, and the guns.
fn grounds(arena: &Arena) -> ([Vec3Fp; 3], [Vec3Fp; 2]) {
    /// How much room there has to be round each.
    const ROOM: Fp = fp_int(20);
    const GUN_ROOM: Fp = fp_int(25);
    // Everything of the second side's is across the middle from what the first side has, so that neither has the better ground.
    let near = across(arena, (-250, 120), ROOM);
    // On the other side of its own start than its relay, or on the same one where there is only room too near the middle.
    let guns = [(200, 270), (-200, 300)].map(|wants| (wants, across(arena, wants, GUN_ROOM)));
    let off = |(wants, at): &((i32, i32), Vec3Fp)| (at.z.to_num::<i32>() - wants.1).abs() > 75;
    let gun = if off(&guns[0]) && !off(&guns[1]) { guns[1].1 } else { guns[0].1 };
    let middle = find(arena, |place| place.0.abs() + place.1.abs() * 12, (0, 0), fp_int(15), false);
    ([near, middle, opposite(arena, near)], [gun, opposite(arena, gun)])
}

/// The open place nearest to this one that has an open one across the middle as well.
fn across(arena: &Arena, wants: (i32, i32), room: Fp) -> Vec3Fp {
    let far = |(x, z): (i32, i32)| (x - wants.0) * (x - wants.0) + (z - wants.1) * (z - wants.1);
    find(arena, far, wants, room, true)
}

/// Half way round the middle of an arena.
fn opposite(arena: &Arena, at: Vec3Fp) -> Vec3Fp {
    let middle = (arena.spawns[0].0.flat() + arena.spawns[1].0.flat()).scaled(Fp::ONE / 2);
    at.with_flat(middle + middle - at.flat())
}

/// The cheapest open place round another. Every arena has one within a few steps, and a test sees to that.
fn find(arena: &Arena, cost: impl Fn((i32, i32)) -> i32, from: (i32, i32), room: Fp, both: bool) -> Vec3Fp {
    const STEP: i32 = 10;
    const STEPS: i32 = 18;
    let middle = (arena.spawns[0].0.flat() + arena.spawns[1].0.flat()).scaled(Fp::ONE / 2);
    let level = arena.spawns[0].0.y;
    let place = |(x, z): (i32, i32)| Vec3Fp::up(level).with_flat(middle + Vec2Fp::new(fp_int(x), fp_int(z)));
    let steps = -STEPS..=STEPS;
    let all = steps.clone().flat_map(|x| steps.clone().map(move |z| (from.0 + x * STEP, from.1 + z * STEP)));
    let open = |at: Vec3Fp| is_open_ground(arena, at, room);
    let mut all: Vec<_> = all.collect();
    all.sort_by_key(|place| (cost(*place), *place));
    let found = all.into_iter().map(place).find(|at| open(*at) && (!both || open(opposite(arena, *at))));
    found.unwrap_or(place(from))
}

/// Whether nothing stands this near, and there is firm ground or open space all round.
fn is_open_ground(arena: &Arena, at: Vec3Fp, room: Fp) -> bool {
    if arena.space.is_some() {
        return arena.is_open(at, room + room / 2);
    }
    let flat = at.flat();
    let corners = [(0, 0), (1, 1), (1, -1), (-1, 1), (-1, -1)].map(|(x, z)| flat + Vec2Fp::new(room * x, room * z));
    let whole = vec![PropState::default(); arena.props().len()];
    let inside = flat.x.abs().max(flat.z.abs()) < arena.half - room * 2;
    // Over a storm it is the deck that has to be there, and elsewhere the ground. Who fights round a gun needs more of it: nobody
    // stays close to an edge.
    let firm = if arena.storm.is_some() {
        arena.holds(flat, at.y, if room > 20 { room + fp_int(20) } else { room })
    } else {
        corners.iter().all(|corner| arena.ground_at(*corner) == 0)
    };
    let stands = |solid: &crate::Solid| solid.max.y > at.y && solid.under(flat, room);
    inside
        && firm
        && !arena.standing(&whole).any(|(solid, prop)| (prop.is_some() || solid.max.y > at.y) && stands(solid))
        && !arena.standing(&whole).any(|(solid, prop)| prop.is_some() && solid.under(flat, room))
        && !corners.iter().any(|corner| arena.melts.iter().any(|melt| melt.holds(*corner)))
        && !corners.iter().any(|corner| arena.lanes.iter().any(|lane| lane.carries(at.with_flat(*corner))))
        && !arena.vents.iter().any(|vent| (vent.at - flat).length() < vent.radius + room)
        // Molten metal falls there.
        && (arena.melts.is_empty() || flat.length() > 60)
}

impl World {
    /// Gives a battle something to fight over. Each side can lose more then, since those guns take a good part of it. For the
    /// start of a battle, once both sides have all that they bring. Does nothing where there is no battle, or where there would be
    /// too many to tell apart.
    pub fn stake_out(&mut self) {
        let fits = self.crowd() + CELLS * 2 <= usize::from(u8::MAX);
        let (tuning, full) = (self.tuning, self.mechs.len());
        let Some(battle) = self.battle.as_mut().filter(|_| fits && self.mission.is_none()) else { return };
        for side in 0..2 {
            let more = u32::from(battle.full_strength[side]) * tuning.goal_strength.to_num::<u32>() / 100;
            battle.full_strength[side] += more as u16;
            battle.strength[side] = battle.full_strength[side];
        }
        let squads = battle.squad_count();
        let (relays, guns) = grounds(&self.arena);
        let relay = |at| Relay { at, pull: Fp::ZERO, owner: None, there: [0; 2] };
        let guns = [0, 1].map(|side: usize| SiegeGun {
            at: guns[side],
            // At where the other side comes from.
            yaw: yaw_of((self.arena.spawns[1 - side].0 - guns[side]).flat()),
            phase: Phase::Away,
            charge: Fp::ZERO,
        });
        let kinds = [FixtureKind::OurCell, FixtureKind::TheirCell];
        let all = (0..2).flat_map(|side| (0..CELLS).map(move |index| (side, index)));
        let cells = all.map(|(side, index)| {
            let gun = &guns[side];
            let out = gun.yaw.wrapping_add((index * 65_536 / CELLS) as u16);
            let mut cell = Fixture::new(kinds[side], gun.cell(index), out, &tuning);
            cell.shut = true;
            cell
        });
        let cells = cells.collect();
        self.contest = Some(Contest {
            relays: relays.map(relay),
            guns,
            // Nobody stops as quickly in open space.
            field: if self.arena.space.is_some() { tuning.goal_field * 3 / 2 } else { tuning.goal_field },
            cells,
            full: vec![None; full],
            squads: vec![None; squads],
        });
        let sought = self.sought();
        self.battle.as_mut().expect("there is one").make_room(sought);
    }

    /// All of it, one tick on.
    pub(crate) fn contend(&mut self) {
        let Some(mut contest) = self.contest.take() else { return };
        let decided = self.battle.as_ref().is_none_or(|battle| battle.winner.is_some());
        self.contest = if decided {
            // Whatever is still up there stays as it is, and nobody is sent anywhere.
            contest.full.iter_mut().chain(&mut contest.squads).for_each(|errand| *errand = None);
            contest.cells.iter_mut().for_each(|cell| cell.shut = true);
            Some(contest)
        } else {
            self.turn_relays(&mut contest);
            self.work_guns(&mut contest);
            let contest = self.contest.insert(contest);
            if self.tick.is_multiple_of(errands::PLAN) {
                let (full, squads) = errands::send_out(
                    contest,
                    self.battle.as_ref().expect("a contest is a battle"),
                    &self.mechs,
                    &self.covers,
                    self.arena.space.is_some(),
                );
                (contest.full, contest.squads) = (full, squads);
            }
            self.contest.take()
        };
        self.walk_round_the_guns();
    }

    fn turn_relays(&mut self, contest: &mut Contest) {
        let tuning = self.tuning;
        let (ring, high) = (tuning.relay_ring, HIGH);
        let units: Vec<(bool, Unit)> = (0..self.mechs.len())
            .map(|index| (true, self.unit(index)))
            .chain((self.mechs.len()..self.first_fixture()).map(|index| (false, self.unit(index))))
            .filter(|(_, unit)| unit.alive)
            .collect();
        // What one full mech by itself moves it by in a tick.
        let step = Fp::ONE / i32::from(ticks(tuning.relay_time).max(1));
        for (index, relay) in contest.relays.iter_mut().enumerate() {
            let mut there = [0_i32; 2];
            for (full, unit) in &units {
                let gap = unit.position - relay.at;
                let near = gap.x.abs().max(gap.z.abs()) < ring && gap.y.abs() < high;
                if near && gap.flat().length_squared() < wide_mul(ring, ring) {
                    there[usize::from(unit.side)] += if *full { FULL } else { 1 };
                }
            }
            relay.there = there.map(|count| count.min(255) as u8);
            let more = (there[0] - there[1]).clamp(-FULL * 2, FULL * 2);
            if more != 0 {
                relay.pull = (relay.pull + step * more / FULL).clamp(Fp::NEG_ONE, Fp::ONE);
            } else if there == [0; 2] {
                // Left alone it goes back to whoever holds it.
                let rests = relay.owner.map_or(Fp::ZERO, |side| if side == 0 { Fp::ONE } else { Fp::NEG_ONE });
                relay.pull = approach(relay.pull, rests, step / 2);
            }
            let side = match relay.pull {
                pull if pull == Fp::ONE => Some(0),
                pull if pull == Fp::NEG_ONE => Some(1),
                _ => None,
            };
            if let Some(side) = side.filter(|side| relay.owner != Some(*side)) {
                relay.owner = Some(side);
                self.tell(0, EventKind::Goals(News::Taken { relay: index, side }));
            }
            let slips = match relay.owner {
                Some(0) => relay.pull <= 0,
                Some(_) => relay.pull >= 0,
                None => false,
            };
            if slips {
                relay.owner = None;
                self.tell(0, EventKind::Goals(News::Lost { relay: index }));
            }
        }
    }

    fn work_guns(&mut self, contest: &mut Contest) {
        let tuning = self.tuning;
        let held = [0, 1].map(|side| contest.held(side) as i32);
        for side in 0..2_usize {
            let own = side as u8;
            let gun = &mut contest.guns[side];
            let (news, next) = match gun.phase {
                Phase::Away => {
                    let lead = (held[side] - held[1 - side]).clamp(0, 2);
                    let step = Fp::ONE / i32::from(ticks(tuning.goal_charge).max(1));
                    gun.charge = (gun.charge + step * lead).min(Fp::ONE);
                    if gun.charge < 1 {
                        continue;
                    }
                    (News::GunComes { side: own }, Phase::Comes(ticks(tuning.goal_comes).max(1)))
                }
                Phase::Comes(left) if left > 1 => {
                    gun.phase = Phase::Comes(left - 1);
                    continue;
                }
                Phase::Comes(_) => (News::GunLands { side: own }, Phase::Aims(ticks(tuning.goal_aims).max(1))),
                Phase::Aims(left) => {
                    let broken = contest.cells[side * CELLS..][..CELLS].iter().all(|cell| !cell.standing());
                    if broken {
                        gun.charge = Fp::ZERO;
                        self.take_strength(own, tuning.goal_lost.to_num());
                        (News::GunBreaks { side: own }, Phase::Broken(BURNS))
                    } else if left > 1 {
                        gun.phase = Phase::Aims(left - 1);
                        continue;
                    } else {
                        gun.charge = Fp::ZERO;
                        (News::GunFires { side: own }, Phase::Fires(STRIKES + COOLS))
                    }
                }
                Phase::Fires(left) => {
                    gun.phase = if left > 1 { Phase::Fires(left - 1) } else { Phase::Away };
                    if left == COOLS {
                        self.take_strength(1 - own, tuning.goal_worth.to_num());
                        self.tell(0, EventKind::Goals(News::GunStrikes { side: own }));
                    }
                    continue;
                }
                Phase::Broken(left) => {
                    gun.phase = if left > 1 { Phase::Broken(left - 1) } else { Phase::Away };
                    continue;
                }
            };
            gun.phase = next;
            self.tell(0, EventKind::Goals(news));
            let stands = gun.stands();
            for cell in &mut contest.cells[side * CELLS..][..CELLS] {
                cell.shut = !stands;
                if stands {
                    cell.armor = cell.kind.armor(&tuning);
                }
            }
            if let News::GunFires { .. } = news {
                // That took all there was in the relays.
                for (index, relay) in contest.relays.iter_mut().enumerate().filter(|(_, relay)| relay.owner == Some(own)) {
                    (relay.owner, relay.pull) = (None, Fp::ZERO);
                    self.events.push(crate::Event { mech: 0, kind: EventKind::Goals(News::Lost { relay: index }) });
                }
            }
        }
    }

    /// Nobody walks through a gun.
    fn walk_round_the_guns(&mut self) {
        let Some(contest) = &self.contest else { return };
        // The gun itself, and what is left of its cells.
        let guns = contest.guns.iter().filter(|gun| gun.stands()).map(|gun| (gun.at, BODY));
        let cells = contest.cells.iter().filter(|cell| cell.standing() && !cell.shut).map(|cell| (cell.position, CELL));
        let all: Vec<(Vec3Fp, Fp)> = guns.chain(cells).collect();
        let out = |at: &mut Vec3Fp, wide: Fp| {
            for &(middle, reach) in &all {
                let (gap, reach) = (*at - middle, reach + wide);
                let near = gap.x.abs().max(gap.z.abs()) < reach && gap.y > -wide * 3 && gap.y < 20;
                let far = gap.flat().length();
                if near && far < reach {
                    let way = if far == 0 { forward(0) } else { gap.flat().normalized() };
                    *at = at.with_flat(middle.flat() + way.scaled(reach));
                }
            }
        };
        let mechs = self.mechs.iter_mut().filter(|mech| mech.alive());
        mechs.for_each(|mech| out(&mut mech.position, crate::mech::RADIUS));
        let troops = self.battle.iter_mut().flat_map(|battle| &mut battle.troops);
        troops.filter(|troop| troop.alive()).for_each(|troop| out(&mut troop.position, fp_int(3)));
    }

    /// What a gun's field stops: how far along `way` something of this side's runs into one that it isn't in yet.
    pub fn field_on(&self, side: u8, from: Vec3Fp, way: Vec3Fp) -> Option<Fp> {
        let contest = self.contest.as_ref()?;
        let gun = &contest.guns[usize::from(1 - side.min(1))];
        let field = contest.field;
        if !gun.stands() || gun.shelters(from, field) {
            return None;
        }
        // The nearest it comes to the middle of it, and then the place before that where it goes in.
        let long = way.length();
        let ahead = way.normalized();
        let along = (gun.at - from).dot(ahead).clamp(Fp::ZERO, long);
        if !gun.shelters(from + ahead.scaled(along), field) {
            return None;
        }
        let (mut out, mut inside) = (Fp::ZERO, along);
        while inside - out > Fp::lit("0.1") {
            let half = out + (inside - out) / 2;
            if gun.shelters(from + ahead.scaled(half), field) { inside = half } else { out = half }
        }
        Some((inside / long.max(Fp::DELTA)).min(Fp::ONE))
    }

    /// The same, if it is before whatever else is in the way.
    pub(crate) fn or_the_field(
        &self,
        wall: Option<(Fp, Option<usize>)>,
        side: u8,
        from: Vec3Fp,
        way: Vec3Fp,
    ) -> Option<(Fp, Option<usize>)> {
        let field = self.contest.as_ref().and_then(|_| self.field_on(side, from, way));
        wall.into_iter().chain(field.map(|share| (share, None))).min_by_key(|(share, _)| *share)
    }

    /// Where this mech was sent, if it was. Nobody counts on a person to go.
    pub(crate) fn errand(&self, mech: usize) -> Option<Errand> {
        self.contest.as_ref().and_then(|contest| contest.sent(mech))
    }

    /// Whether this mech may lock on to that unit: a cell only once it is in the field with it.
    pub(crate) fn is_within_reach_of(&self, from: Vec3Fp, unit: usize) -> bool {
        let Some(contest) = &self.contest else { return true };
        let Some(cell) = unit.checked_sub(self.first_fixture()) else { return true };
        contest.guns[cell / CELLS].shelters(from, contest.field)
    }

    /// Damages a cell, and says whether there is one to damage.
    pub(crate) fn hurt_cell(&mut self, victim: usize, by: usize, damage: Fp) -> bool {
        /// Whoever fired from within may have got this far out of it again.
        const LEFT: Fp = fp_int(20);
        let (first, light) = (self.first_fixture(), !self.is_mech(by));
        let from = self.unit(by).position;
        let Some(contest) = &mut self.contest else { return false };
        let inside = contest.guns[(victim - first) / CELLS].shelters(from, contest.field + LEFT);
        let cell = &mut contest.cells[victim - first];
        if cell.shut || !cell.standing() || !inside {
            return true;
        }
        let damage = damage.min(fp_int(5_000));
        let damage = if light { mul(damage, self.tuning.goal_light / 100) } else { damage };
        cell.armor = (cell.armor - damage).max(Fp::ZERO);
        if cell.armor == 0 {
            self.tell(victim, EventKind::Destroyed { by });
        }
        true
    }

    /// Takes something off a side at once. Whoever has nothing left has lost.
    fn take_strength(&mut self, side: u8, much: u16) {
        let Some(battle) = self.battle.as_mut().filter(|battle| battle.winner.is_none()) else { return };
        let left = &mut battle.strength[usize::from(side)];
        *left = left.saturating_sub(much);
        if *left == 0 {
            battle.winner = Some(1 - side);
        }
    }
}
