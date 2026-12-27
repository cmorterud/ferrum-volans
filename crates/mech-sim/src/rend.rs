//! Cutting a space station apart with a blade: the lines that it can be dragged along, what is cut of them, and what
//! becomes of the station once nothing holds its arm any more.
//!
//! A blade that is out goes into the metal by itself when its mech flies low along one of the lines, on a dash or the
//! afterburner. From there on the metal holds it: the mech stays over the line until it slows down or steers away, and
//! neither its energy nor its blade runs out meanwhile. What is cut stays cut, so a line can be done in pieces, from
//! either end.
//!
//! The first of them winds round the arm in [`LEGS`]. Over an edge the metal takes a blade along by itself, but at a bend
//! its mech has to look to where that goes, or it flies on straight ahead and has to come back.
//!
//! Once all of the neck is cut the arm floats off with everybody on it. In the arena it is the arm that stands still. It
//! goes to pieces from its crown to its neck, and whoever is on a piece that goes had better not be.

use crate::arena::Arena;
use crate::blade::Stance;
use crate::fixtures::FixtureKind;
use crate::math::{Fp, Vec2Fp, Vec3Fp, fp_int, mul, per_tick, ticks};
use crate::mech::{Input, Mech, look};
use crate::mission::{MissionKind, Outcome};
use crate::places::halyard::{self, LEGS, PAIRS, SEAMS, Seam, WALLS};
use crate::space::steer;
use crate::tuning::Tuning;
use crate::units::Size;
use crate::world::{Checksum, EventKind, World};
use std::sync::Arc;

/// How many parts a line is cut in, a bit for each.
pub const PARTS: u32 = 64;

/// A blade that is in the metal.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Drag {
    /// Which of the lines it goes along, and whether toward its far end.
    pub seam: usize,
    pub ahead: bool,
    /// How far along it the blade is, in metres.
    pub at: Fp,
}

/// How much of the station is cut.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rend {
    /// For each line, the parts of it that are.
    pub cut: [u64; SEAMS.len()],
    /// What each mech is cutting right now.
    pub drags: [Option<Drag>; 2],
    /// The tick that the arm came free in.
    pub parted: Option<u32>,
    /// Ticks until the last of the arm goes, from then on.
    pub left: u32,
    /// How many pieces of it are gone, from the crown on.
    pub gone: usize,
    /// The place without the rest of the station. It never changes.
    adrift: Arc<Arena>,
}

/// This high over the metal, and this far to a side of the line, a blade gets hold of it. Once it has, it takes more to
/// get it out.
const REACHES: (Fp, Fp) = (fp_int(48), fp_int(34));
const HOLDS: (Fp, Fp) = (fp_int(64), fp_int(58));
/// How high over the metal the middle of the mech is while its blade is in there.
const RIDES: Fp = fp_int(14);
/// How fast it is drawn to there, at most.
const DRAWN: Fp = fp_int(120);
/// Slower than this, nothing is cut.
const SLOW: Fp = fp_int(110);
/// This far before a line it is drawn to it already, also from a little under the edge, so that nobody flies into the
/// end of a wall.
const COMES: Fp = fp_int(90);
const UNDER: Fp = fp_int(-30);
/// How far behind the blade the line goes up, and how far that reaches.
const TRAILS: Fp = fp_int(120);
const BLAST: Fp = fp_int(150);
/// So far before a bend a blade can go round it, and so far after it.
const TURNS: Fp = fp_int(45);
const LATE: Fp = fp_int(60);
/// It is over an edge this far after it.
const OVER: Fp = fp_int(6);
/// A bend that changes the way by less than this takes a blade along by itself, and nobody who looks further away than
/// this looks to where one goes: both as the cosine of that.
pub const SLIGHT: Fp = Fp::lit("0.55");
const LOOKS: Fp = Fp::lit("0.3");
/// How much speed a bend leaves.
const KEEPS: Fp = Fp::lit("0.97");

impl Seam {
    /// The way along it, and how long it is.
    fn way(&self) -> (Vec3Fp, Fp) {
        let way = self.to - self.from;
        (way.normalized(), way.length())
    }

    /// How far along a place is, how far to its side, and how high over the metal.
    fn measure(&self, at: Vec3Fp) -> (Fp, Fp, Fp) {
        let ((along, _), off) = (self.way(), at - self.from);
        (off.dot(along), off.dot(self.side()), off.dot(self.out))
    }

    fn side(&self) -> Vec3Fp {
        let (a, b) = (self.out, self.way().0);
        Vec3Fp::new(mul(a.y, b.z) - mul(a.z, b.y), mul(a.z, b.x) - mul(a.x, b.z), mul(a.x, b.y) - mul(a.y, b.x))
    }

    /// The place on it that is so far along.
    pub fn at(&self, along: Fp) -> Vec3Fp {
        self.from + self.way().0.scaled(along)
    }

    /// Where to come from to go into it at one end or the other, and the way from there.
    pub(crate) fn way_in(&self, ahead: bool) -> (Vec3Fp, Vec3Fp) {
        let (from, way) = if ahead { (self.from, self.way().0) } else { (self.to, -self.way().0) };
        (from - way.scaled(fp_int(130)) + self.out.scaled(fp_int(24)), way)
    }

    pub fn middle(&self) -> Vec3Fp {
        self.at(self.way().1 / 2)
    }

    pub fn length(&self) -> Fp {
        self.way().1
    }

    /// The way along it in this direction.
    pub fn heads(&self, ahead: bool) -> Vec3Fp {
        if ahead { self.way().0 } else { -self.way().0 }
    }
}

/// The line that a blade comes to at the end of this one.
pub fn next_leg(seam: usize, ahead: bool) -> Option<usize> {
    let next = if ahead { seam.checked_add(1) } else { seam.checked_sub(1) };
    next.filter(|next| seam < LEGS && *next < LEGS)
}

/// How much the way changes from one line to the next, as the cosine of that. Over an edge it is measured as if both lay
/// flat.
pub fn bends(seam: usize, next: usize, ahead: bool) -> Fp {
    let (from, to) = (&SEAMS[seam], &SEAMS[next]);
    let mut way = from.heads(ahead);
    if from.out != to.out {
        let over = way.dot(to.out);
        way = way - to.out.scaled(over) - from.out.scaled(over);
    }
    way.dot(to.heads(ahead))
}

impl Rend {
    pub(crate) fn new(tuning: &Tuning) -> Self {
        Self {
            cut: [0; SEAMS.len()],
            drags: [None; 2],
            parted: None,
            left: u32::from(ticks(tuning.wreck_time)),
            gone: 0,
            adrift: Arc::new(halyard::arena(true)),
        }
    }

    /// How much of a line is cut, from 0 to 1.
    pub fn share(&self, seam: usize) -> Fp {
        Fp::from_num(self.cut[seam].count_ones()) / PARTS as i32
    }

    /// How much of the long line is, from 0 to 1.
    pub fn wound(&self) -> Fp {
        let whole: Fp = SEAMS[..LEGS].iter().map(Seam::length).sum();
        (0..LEGS).map(|leg| mul(self.share(leg), SEAMS[leg].length())).sum::<Fp>() / whole
    }

    /// The first leg of the long line that still has to be cut. What was missed of a short one isn't worth coming back for.
    pub fn goes_on_at(&self) -> Option<usize> {
        const WORTH: Fp = fp_int(180);
        (0..LEGS).find(|&leg| mul(Fp::ONE - self.share(leg), SEAMS[leg].length()) > WORTH)
    }

    /// How far along a line the first part of it is that isn't cut, from 0 to 1.
    pub fn whole_from(&self, seam: usize) -> Fp {
        Fp::from_num(self.cut[seam].trailing_ones()) / PARTS as i32
    }

    /// Whether so much of a line is cut that the rest of it tears. The legs of the long one are all through at once.
    pub fn is_through(&self, seam: usize) -> bool {
        let whole = if seam < LEGS { 0..LEGS } else { seam..seam + 1 };
        self.cut[whole].iter().all(|cut| *cut == u64::MAX)
    }

    /// Ticks from when the arm comes free until the last of it goes.
    pub fn lasts(&self, tuning: &Tuning) -> u16 {
        ticks(tuning.wreck_time)
    }

    /// Ticks until the next piece of the arm goes, once it is adrift.
    pub fn next_goes(&self, tuning: &Tuning) -> Option<u32> {
        self.parted?;
        // The last one takes everybody with it.
        let each = u32::from(ticks(tuning.wreck_time)) / PAIRS as u32;
        let still = PAIRS.checked_sub(self.gone + 1)? as u32;
        Some(self.left.saturating_sub(each * still))
    }

    pub(crate) fn add_to(&self, sum: &mut Checksum) {
        let Self { cut, drags, parted, left, gone, adrift: _ } = self;
        cut.iter().for_each(|cut| sum.add(*cut as i64));
        for drag in drags {
            sum.add(drag.map_or(-1, |drag| (drag.seam as i64) << 1 | i64::from(drag.ahead)));
            sum.fp(drag.map_or(Fp::ZERO, |drag| drag.at));
        }
        sum.add(parted.map_or(-1, i64::from));
        sum.add(i64::from(*left) << 8 | *gone as i64);
    }
}

/// Ticks before a piece of the arm goes that it can be seen to.
pub const STRAINS: u32 = 240;

impl World {
    /// How the station is being cut apart, if this is the mission for it.
    pub fn rend(&self) -> Option<&Rend> {
        self.mission.as_ref()?.rend.as_ref()
    }

    /// The lines that a blade can be dragged along here.
    pub fn seams(&self) -> &'static [Seam] {
        if self.rend().is_some() { &SEAMS } else { &[] }
    }

    /// Puts a blade that flies low along one of the lines into the metal, and keeps it there. `before` is what each mech
    /// had in its tanks, and how hot its engines were.
    pub(crate) fn drag_blades(&mut self, before: &[Kept]) {
        let Some(mut rend) = self.mission.as_mut().and_then(|mission| mission.rend.take()) else { return };
        let running = self.mission.as_ref().is_some_and(|mission| mission.outcome.is_none());
        for (index, &(energy, heat, tanks)) in before.iter().enumerate().take(rend.drags.len()) {
            let held = rend.drags[index];
            let now = if running { self.reach_in(index, &rend) } else { None };
            rend.drags[index] = now;
            let Some(drag) = now else { continue };
            // Where each line begins for this blade and ends.
            let start = |drag: Drag| if drag.ahead { Fp::ZERO } else { SEAMS[drag.seam].length() };
            let end = |drag: Drag| if drag.ahead { SEAMS[drag.seam].length() } else { Fp::ZERO };
            let mut from = drag.at;
            match held {
                Some(held) if held.seam == drag.seam => from = held.at,
                Some(held) if next_leg(held.seam, held.ahead) == Some(drag.seam) => {
                    if bends(held.seam, drag.seam, held.ahead) < SLIGHT {
                        self.tell(index, EventKind::BladeBites { seam: drag.seam });
                    }
                    self.cut_along(&mut rend, index, Drag { at: end(held), ..held }, held.at);
                    from = start(drag);
                }
                _ => self.tell(index, EventKind::BladeBites { seam: drag.seam }),
            }
            let mech = &mut self.mechs[index];
            (mech.energy, mech.heat) = (mech.energy.max(energy), mech.heat.min(heat));
            mech.tanks = mech.tanks.max(tanks);
            self.cut_along(&mut rend, index, drag, from);
        }
        self.mission.as_mut().expect("it was there").rend = Some(rend);
    }

    /// The line that a mech's blade is in, if it is in one, with the mech drawn to its place over it.
    fn reach_in(&mut self, index: usize, rend: &Rend) -> Option<Drag> {
        let (least, most) = (self.tuning.rend_speed, self.tuning.rend_most);
        let mech = &mut self.mechs[index];
        let burns = mech.dashing() || mech.burn_ticks > 0;
        let able = mech.alive() && mech.blade.stance == Stance::Drawn && mech.blade.strike.is_none() && mech.stagger_ticks == 0;
        if !able || !burns {
            return None;
        }
        let held = rend.drags[index].map(|held| round_the_bend(mech, held));
        let first = rend.goes_on_at().unwrap_or_default();
        let (at, speed) = (mech.middle(), mech.velocity.length());
        // The one it is in comes before any other that it is near to.
        for number in held.map(|held| held.seam).into_iter().chain(0..SEAMS.len()) {
            let (seam, held) = (&SEAMS[number], held.is_some_and(|held| held.seam == number));
            // Nothing is left to hold a blade where it is through, and none gets in on the far side of what was left out.
            if rend.is_through(number) || (!held && (first + 3..LEGS).contains(&number)) {
                continue;
            }
            let ((along, long), (far, aside, high)) = (seam.way(), seam.measure(at));
            let (over, beside) = if held { HOLDS } else { REACHES };
            let goes = mech.velocity.dot(along);
            let straight = goes.abs() > SLOW && goes.abs() > mul(speed, Fp::lit(if held { "0.6" } else { "0.78" }));
            // Whoever goes on past the end of it is let go, but not at once where it only bends.
            let come = if goes > 0 { far } else { long - far };
            let past = if held && next_leg(number, goes > 0).is_some() { LATE } else { Fp::ZERO };
            let least_high = if come < 0 || held { UNDER } else { Fp::ZERO };
            let on_it = come > -COMES && come < long + past && high > least_high && high < over && aside.abs() < beside;
            if !on_it || !straight {
                continue;
            }
            let draw = |off: Fp| (off * 7).clamp(-DRAWN, DRAWN);
            let (in_line, down) = (draw(-aside), draw(RIDES + step_up(number, goes > 0, long - come) - high));
            let forward = if goes > 0 { Fp::ONE } else { Fp::NEG_ONE };
            let side = seam.side();
            // Where it is drawn to it goes at once, or a burn that steers for itself would never let it.
            mech.position = mech.position + side.scaled(per_tick(in_line)) + seam.out.scaled(per_tick(down));
            mech.velocity = along.scaled(mul(goes.abs().clamp(least, most.max(least)), forward))
                + side.scaled(in_line / 2)
                + seam.out.scaled(down / 2);
            if come < 0 && !held {
                return None;
            }
            return Some(Drag { seam: number, ahead: goes > 0, at: far.clamp(Fp::ZERO, long) });
        }
        None
    }

    /// Cuts the parts of a line between where a blade was and where it is.
    fn cut_along(&mut self, rend: &mut Rend, index: usize, drag: Drag, from: Fp) {
        let seam = &SEAMS[drag.seam];
        let long = seam.way().1;
        let part = |at: Fp| ((at / long * PARTS as i32).to_num::<i32>()).clamp(0, PARTS as i32 - 1);
        let (first, last) = (part(from.min(drag.at)), part(from.max(drag.at)));
        let was = rend.cut[drag.seam];
        (first..=last).for_each(|part| rend.cut[drag.seam] |= 1 << part);
        // On the arm's back things stand beside it.
        let on_the_back = drag.seam < LEGS && seam.out.y > 0;
        if self.tick.is_multiple_of(4) && on_the_back {
            // What stands beside it goes up, but not right under whoever does it.
            let back = if drag.ahead { -TRAILS } else { TRAILS };
            self.blast_props(seam.at((drag.at + back).clamp(Fp::ZERO, long)), BLAST, fp_int(2_000), index, None);
        }
        if rend.cut[drag.seam] == was {
            return;
        }
        if on_the_back {
            self.starve_the_guns(seam.at(drag.at), index);
        }
        let (share, enough, whole) = if drag.seam < LEGS {
            (rend.wound(), self.tuning.rend_spine, 0..LEGS)
        } else {
            (rend.share(drag.seam), self.tuning.rend_neck, drag.seam..drag.seam + 1)
        };
        if share * 100 >= enough {
            // The rest tears by itself.
            rend.cut[whole].fill(u64::MAX);
            self.tell(index, EventKind::CutThrough { seam: drag.seam });
        }
    }

    /// The guns on the arm's back are fed by the line in it.
    fn starve_the_guns(&mut self, at: Vec3Fp, by: usize) {
        /// So far to each side of the cut they go out.
        const NEAR: Fp = fp_int(48);
        let first = self.first_fixture();
        let gun = |fixture: &crate::Fixture| {
            fixture.kind.is_gun()
                && fixture.standing()
                && fixture.position.z > SEAMS[LEGS - 1].to.z
                && (fixture.position.z - at.z).abs() < NEAR
        };
        let dead: Vec<usize> =
            self.fixtures().iter().enumerate().filter(|(_, fixture)| gun(fixture)).map(|(gun, _)| gun).collect();
        dead.into_iter().for_each(|gun| self.hurt(first + gun, by, fp_int(30_000), Fp::ZERO, Vec2Fp::ZERO));
    }

    /// The arm comes free: the rest of the station isn't in anybody's way from here on, nothing on it shoots, and the four
    /// walls at the arm's end of the neck fly apart.
    pub(crate) fn part_the_arm(&mut self) {
        let tick = self.tick;
        let Some(mission) = self.mission.as_mut().filter(|mission| mission.kind == MissionKind::Breakaway) else { return };
        let Some(rend) = &mut mission.rend else { return };
        rend.parted = Some(tick);
        self.arena = rend.adrift.clone();
        for gun in mission.fixtures.iter_mut().filter(|fixture| fixture.kind != FixtureKind::Rocket) {
            (gun.armor, gun.shut) = (Fp::ZERO, true);
        }
        let stays: Vec<_> =
            self.standing_sections().skip(WALLS).map(|(first, section, _)| first..first + section.count()).collect();
        for blocks in stays {
            self.props[blocks].iter_mut().for_each(|block| block.broken = true);
        }
        // Everybody stops and stares, so nothing that is on its way may hit them.
        self.projectiles.clear();
        self.tell(0, EventKind::ArmParts);
    }

    /// One tick of a wreck that goes to pieces.
    pub(crate) fn go_to_pieces(&mut self) {
        let Some(mut mission) = self.mission.take() else { return };
        let over = mission.outcome.is_some();
        let Some(rend) = mission.rend.as_mut().filter(|rend| rend.parted.is_some() && !over) else {
            self.mission = Some(mission);
            return;
        };
        rend.left = rend.left.saturating_sub(1);
        let (next, pair) = (rend.next_goes(&self.tuning), rend.gone);
        if next == Some(0) {
            rend.gone += 1;
        }
        self.mission = Some(mission);
        match next {
            Some(STRAINS) => self.tell(0, EventKind::PairStrains { pair }),
            Some(0) if pair + 1 < PAIRS => self.lose_a_pair(pair),
            _ => {}
        }
    }

    /// A piece of the arm goes, and hurts whoever is still on it.
    fn lose_a_pair(&mut self, pair: usize) {
        let halves: Vec<_> = self
            .standing_sections()
            .enumerate()
            .skip(pair * 2)
            .take(2)
            .map(|(index, (first, section, _))| (index, first..first + section.count(), section.at.z))
            .collect();
        let middle = halves[0].2;
        for (section, blocks, _) in halves {
            for block in blocks {
                self.props[block].broken = true;
                let solid = self.arena.props()[block].solid;
                for (prop, state) in self.arena.props().iter().zip(&mut self.props) {
                    let on_it = prop.solid.min.y == solid.max.y && solid.under(prop.solid.middle().flat(), Fp::ONE);
                    state.broken |= !prop.kind.holds() && on_it;
                }
            }
            self.tell(0, EventKind::BrokeAway { section });
        }
        /// How far from its middle it still hurts: along the arm, to the sides, and up and down.
        const NEAR: (i32, i32, i32) = (250, 330, 260);
        let damage = self.tuning.wreck_hurts;
        for index in 0..self.mechs.len() {
            let off = self.mechs[index].middle() - Vec3Fp::ints(0, halyard::LEVEL, 0).with_z(middle);
            let on_it = off.z.abs() < NEAR.0 && off.x.abs() < NEAR.1 && off.y.abs() < NEAR.2;
            if on_it && self.mechs[index].alive() {
                let way = off.flat().normalized().scaled(fp_int(90));
                self.tell(index, EventKind::Blasted { damage, by: index });
                self.hurt(index, index, damage, fp_int(60), way);
            }
        }
    }

    /// What a hit on this mech comes to here, and how much armor it can't cost it yet: the rival holds out until the arm
    /// is free, and then until two pieces of it are gone, because it is on a wreck that goes to pieces that this ends.
    pub(crate) fn on_the_station(&self, victim: usize, damage: Fp) -> Option<(Fp, Fp)> {
        let rend = self.rend()?;
        let tuning = &self.tuning;
        let share = match (victim, rend.parted) {
            (0, None) => tuning.station_player,
            (_, None) => tuning.station_rival,
            (0, Some(_)) => tuning.wreck_player,
            (_, Some(_)) => tuning.wreck_rival,
        };
        let spared = match (victim, rend.parted, rend.gone) {
            (0, ..) => Fp::ZERO,
            (_, None, _) => tuning.station_spares,
            (.., 0) => tuning.wreck_spares,
            (.., 1) => tuning.wreck_spares / 2,
            _ => Fp::ZERO,
        };
        let kept = mul(self.rigs[victim].body.armor_max, spared / 100);
        Some((mul(damage, share / 100), kept.min(self.mechs[victim].armor)))
    }

    /// Flies a bot back to what is left of the arm once that is adrift, and off the piece that goes next: nobody means to
    /// fight in empty space here. `input` is what it wanted to do.
    pub(crate) fn keeps_to_the_wreck(&self, me: usize, input: Input) -> Input {
        /// How far off it still feels at home, and in how many ticks a piece has to go for it to be left alone.
        const NEAR: Fp = fp_int(75);
        const SOON: u32 = 330;
        /// It stays this far off the metal.
        const CLEAR: Fp = fp_int(34);
        let mech = &self.mechs[me];
        let Some((rend, left)) = self.rend().and_then(|rend| Some((rend, rend.next_goes(&self.tuning)?))) else { return input };
        if mech.blade.strike.is_some() || mech.burn_ticks > 0 {
            return input;
        }
        let first = (rend.gone + usize::from(left < SOON && rend.gone + 1 < PAIRS)) * 2;
        let whole = self.standing_sections().take(WALLS).skip(first).flat_map(|(_, section, _)| section.solids());
        let from = mech.middle();
        let Some(to) = whole.map(|solid| solid.closest(from) - from).min_by_key(|off| off.length()) else { return input };
        let far = to.length();
        if far >= NEAR {
            return steer(input, to.normalized().scaled(((far - CLEAR) / 60).min(Fp::ONE)));
        }
        input
    }

    /// Whether the wreck has gone to pieces with everybody on it.
    pub(crate) fn is_all_gone(&self) -> bool {
        self.rend().is_some_and(|rend| rend.parted.is_some() && rend.left == 0)
    }

    /// Ticks since the last of the arm began to go: the duel on it is won, or it has lasted too long.
    pub fn arm_goes(&self) -> Option<u32> {
        let mission = self.mission.as_ref()?;
        let all_gone = self.is_all_gone();
        mission.rend.as_ref()?.parted?;
        (mission.outcome? == Outcome::Won || all_gone).then(|| self.tick - mission.ended)
    }
}

impl Vec3Fp {
    const fn with_z(self, z: Fp) -> Self {
        Self { z, ..self }
    }
}

/// What a mech has that a blade in the metal doesn't cost it: energy, engines that aren't hot, and what is in its tanks.
type Kept = (Fp, Fp, Option<u16>);

pub(crate) fn kept(mech: &Mech) -> Kept {
    (mech.energy, mech.heat, mech.tanks)
}

/// What a blade is in from here on: the same line, or the next one if this one ends here and the metal or the pilot takes
/// it there. Then its mech goes that way at once.
fn round_the_bend(mech: &mut Mech, held: Drag) -> Drag {
    let Some(next) = next_leg(held.seam, held.ahead) else { return held };
    let (seam, to) = (&SEAMS[held.seam], &SEAMS[next]);
    let (far, ..) = seam.measure(mech.middle());
    let left = if held.ahead { seam.length() - far } else { far };
    let near = if seam.out == to.out { left < TURNS } else { left < -OVER };
    let way = to.heads(held.ahead);
    let looks = look(mech.aim_yaw, mech.aim_pitch);
    let to_it = looks.dot(way) > LOOKS.max(looks.dot(seam.heads(held.ahead)));
    let goes = to_it || bends(held.seam, next, held.ahead) > SLIGHT;
    if !near || left < -LATE || !goes {
        return held;
    }
    mech.velocity = way.scaled(mul(mech.velocity.length(), KEEPS));
    let (at, ..) = to.measure(mech.middle());
    Drag { seam: next, ahead: held.ahead, at: at.clamp(Fp::ZERO, to.length()) }
}

/// How much higher a mech has to be by now because the next line begins on something, with so much of this one left.
fn step_up(seam: usize, ahead: bool, left: Fp) -> Fp {
    /// So far before that it begins to climb.
    const CLIMBS: Fp = fp_int(130);
    let Some(next) = next_leg(seam, ahead).filter(|next| SEAMS[*next].out == SEAMS[seam].out) else { return Fp::ZERO };
    let (end, begins) = if ahead { (SEAMS[seam].to, SEAMS[next].from) } else { (SEAMS[seam].from, SEAMS[next].to) };
    let rise = (begins - end).dot(SEAMS[seam].out).max(Fp::ZERO);
    mul(rise, ((CLIMBS - left) / 60).clamp(Fp::ZERO, Fp::ONE))
}

/// Room for a mech between the metal and the middle of it.
const _: () = assert!(RIDES.to_bits() > Size::MECH.height.to_bits() / 2);
