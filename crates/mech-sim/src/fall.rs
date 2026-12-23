//! A place that falls: how high it still is, what breaks off it on the way, and the fire of the drives that push
//! it down. In the end only its head falls on, with the heart in it.
//!
//! The place stands still in the arena and the planet comes nearer, so everything here that moves does so
//! against the ship.

use crate::fixtures::{Fixture, FixtureKind};
use crate::math::{Fp, Vec2Fp, Vec3Fp, cos_sin, fp_int, mul, per_tick, wide_mul};
use crate::mech;
use crate::mission::{Mission, MissionKind, Outcome};
use crate::places::gravamen::{self, Breaks, Section};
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
}

impl Fall {
    pub(crate) fn new(from: Fp, to: i32, seconds: i32) -> Self {
        let total = seconds as u32 * 60;
        Self { from, to: fp_int(to), left: total, total }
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
        let Self { from, to, left, total } = self;
        sum.fp(*from);
        sum.fp(*to);
        sum.add(i64::from(*left) << 32 | i64::from(*total));
    }
}

/// A burning piece of the ship that falls beside its head.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Chunk {
    pub at: Vec3Fp,
    /// Half its size.
    pub radius: Fp,
}

/// How many there are.
const CHUNKS: u32 = 44;
/// Ticks that the fall takes longer for every drive that goes.
pub(crate) const SLOWER: u32 = 10 * 60;

/// Ticks from the heart's end until the front of its blast is on its way out of the ship, how far out it begins,
/// how far it gets in a tick, and how far in all.
const FRONT: (u32, Fp, Fp, Fp) = (100, fp_int(500), fp_int(32), fp_int(6_500));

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
        match self.mission.as_ref().map(|mission| mission.kind) {
            Some(MissionKind::Perigee) => gravamen::SECTIONS,
            _ => &[],
        }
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
        let mission = self.mission.as_ref().filter(|mission| mission.kind == MissionKind::Perigee && mission.goal == 0)?;
        mission.outcome.is_none().then(|| gravamen::WAY.into_iter().find(|at| at.z < self.mechs[0].position.z))?
    }

    /// The burning pieces that are about now. They fly out of the ship as it breaks up, and then fall with it.
    pub fn chunks(&self) -> impl Iterator<Item = Chunk> + use<> {
        let since = self.mission.as_ref().filter(|mission| mission.goal().is_some_and(|goal| goal.breaks_up));
        let since = since.map(|mission| self.tick.saturating_sub(mission.since));
        since.into_iter().flat_map(|ticks| (0..CHUNKS).map(move |index| chunk(index, ticks)))
    }

    /// Lets everything fall a tick further.
    pub(crate) fn fall(&mut self) {
        let Some(mut mission) = self.mission.take() else { return };
        if mission.outcome.is_none()
            && let Some(fall) = &mut mission.fall
        {
            fall.left = fall.left.saturating_sub(1);
        }
        if mission.kind == MissionKind::Perigee {
            self.come_apart(&mut mission);
            self.mission = Some(mission);
            self.burn_in_the_plumes();
            self.meet_the_chunks();
            self.sweep_along();
            return;
        }
        self.mission = Some(mission);
    }

    /// Breaks the sections off whose time has come, and all that stands on them.
    fn come_apart(&mut self, mission: &mut Mission) {
        let drives: Vec<bool> =
            mission.fixtures.iter().filter(|fixture| fixture.kind == FixtureKind::Drive).map(Fixture::standing).collect();
        let (tick, goal, since) = (self.tick, mission.goal, mission.since);
        let won = (mission.outcome == Some(Outcome::Won)).then(|| tick.saturating_sub(mission.ended));
        let goes = |section: &Section| match section.breaks {
            Breaks::Never => false,
            Breaks::Drive(drive) => !drives[drive],
            Breaks::Drives(one, other) => !drives[one] && !drives[other],
            Breaks::Goal(with, wait) => goal > with || goal == with && tick.saturating_sub(since) >= wait,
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

    /// The fire behind a drive: where it begins, and how far it goes toward +z and to every side.
    pub fn plumes(&self) -> impl Iterator<Item = (Vec3Fp, Fp, Fp)> {
        let (off, long, radius) = gravamen::PLUME;
        let drives = self.fixtures().iter().filter(|fixture| fixture.kind == FixtureKind::Drive && fixture.standing());
        drives.map(move |drive| {
            let from = drive.muzzle();
            (Vec3Fp { z: from.z + fp_int(off), ..from }, fp_int(long), fp_int(radius))
        })
    }

    fn burn_in_the_plumes(&mut self) {
        /// Ticks from one bite of it to the next.
        const BITE: u32 = 6;
        if !self.tick.is_multiple_of(BITE) {
            return;
        }
        let plumes: Vec<_> = self.plumes().collect();
        let damage = per_tick(self.tuning.plume_damage * BITE as i32);
        for index in 0..self.mechs.len() {
            let mech = &self.mechs[index];
            let at = mech.middle();
            let inside = |(from, long, radius): &(Vec3Fp, Fp, Fp)| {
                let off = at - *from;
                let near = off.x.abs().max(off.y.abs()) < *radius && (Fp::ZERO..*long).contains(&off.z);
                near && Vec2Fp::new(off.x, off.y).length_squared() < wide_mul(*radius, *radius)
            };
            if mech.alive() && plumes.iter().any(inside) {
                self.tell(index, EventKind::Burned { damage });
                self.scorch(index, damage);
            }
        }
    }

    /// Whoever flies into a burning piece is hurt by it and thrown off.
    fn meet_the_chunks(&mut self) {
        /// It is thrown off this fast.
        const THROWN: Fp = fp_int(120);
        let Some(mission) = &self.mission else { return };
        // On their way out of the ship they do no harm: nobody could see them coming.
        let harmful = self.tick.saturating_sub(mission.since) > 150;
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

/// Where one of the pieces is, so many ticks after the ship broke up. They are thrown out of the yoke and go
/// down on both sides of the head, a little ahead of whoever wants to get past it.
fn chunk(index: u32, ticks: u32) -> Chunk {
    // Somewhere from `least` on, as wide as `room`.
    let spread = |by: u32, room: u32, least: i32| fp_int((index.wrapping_mul(by).wrapping_add(by / 3) % room) as i32 + least);
    let share = Fp::from_num(ticks) / Fp::from_num(ticks + 90);
    let side = if index.is_multiple_of(2) { Fp::ONE } else { Fp::NEG_ONE };
    let out = |out: Fp| mul(out, side);
    let from = Vec3Fp::new(out(spread(211, 900, 300)), spread(97, 500, 900), fp_int(-700));
    let z = fp_int(-1_500 - 78 * index as i32);
    let to = Vec3Fp::new(out(spread(277, 620, gravamen::HEAD.0 + 70)), spread(173, 1_100, 560), z);
    // They sway, so that a gap between two of them is not there for ever.
    let (cos, sin) = cos_sin((ticks * 90 + index * 9_000) as u16);
    let sway = Vec3Fp::new(cos, sin, Fp::ZERO).scaled(mul(share, fp_int(30)));
    Chunk { at: from + (to - from).scaled(share) + sway, radius: fp_int(20 + (index * 7 % 6) as i32 * 7) }
}

/// Whether a piece is in the way of a line, for whoever looks where they go.
pub(crate) fn in_the_way(world: &World, from: Vec3Fp, way: Vec3Fp, room: Fp) -> bool {
    world.chunks().any(|chunk| {
        let size = Size { radius: chunk.radius + room, height: (chunk.radius + room) * 2, middle: Fp::ZERO };
        crate::combat::touch(from - chunk.at + Vec3Fp::up(chunk.radius + room), way, size, Fp::ZERO).is_some()
    })
}
