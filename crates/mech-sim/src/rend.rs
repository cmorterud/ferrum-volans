//! Cutting a space station apart with a blade: the lines that it can be dragged along, what is cut of them, and what
//! becomes of the station once nothing holds its arm any more.
//!
//! A blade that is out is drawn to the nearest of them that still has to be cut, from far enough away that nobody has to
//! aim for it, and pulls its mech along: the engines burn by themselves, and neither the energy nor the blade runs out
//! meanwhile. It lets go for a strike, for a blade that hits the mech, and for a press on the button that climbs, and takes
//! hold again after that. What is cut stays cut.
//!
//! The first of the lines winds round the arm in [`LEGS`], and a blade always goes along it toward the neck. Nobody loses it
//! at a bend, but whoever doesn't steer into one goes round it slowly. The four round the neck are a ring.
//!
//! The rival keeps ahead of whoever cuts, with their blade out, and strikes at them every other second: see
//! [`World::chase_the_blade`].
//!
//! Once all of the neck is cut the arm floats off with everybody on it. In the arena it is the arm that stands still. It
//! goes to pieces from its crown to its neck, and whoever is on a piece that goes had better not be.

use crate::arena::Arena;
use crate::blade::Stance;
use crate::fixtures::FixtureKind;
use crate::level::Level;
use crate::math::{Fp, Vec2Fp, Vec3Fp, angle_of, approach, fp_int, mul, per_tick, ticks, yaw_of};
use crate::mech::{Buttons, Input, Mech, look};
use crate::mission::{MissionKind, Outcome};
use crate::places::halyard::{self, LEGS, PAIRS, SEAMS, Seam, WALLS};
use crate::space::{cross, push, steer, toward};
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
    /// How fast it goes through.
    pub speed: Fp,
    /// Where the middle of its mech is while it is out of the metal, on its way over an edge to where this line begins.
    pub hops: Option<Vec3Fp>,
}

impl Drag {
    fn seam(&self) -> &'static Seam {
        &SEAMS[self.seam]
    }

    fn heads(&self) -> Vec3Fp {
        self.seam().heads(self.ahead)
    }

    /// How much of the line is still in front of it.
    fn left(&self) -> Fp {
        if self.ahead { self.seam().length() - self.at } else { self.at }
    }

    /// So much further along.
    fn on_by(&self, way: Fp) -> Self {
        let at = if self.ahead { self.at + way } else { self.at - way };
        Self { at: at.clamp(Fp::ZERO, self.seam().length()), ..*self }
    }

    /// The place so far ahead of it on the way that it goes, over the edges between the lines too, and the way out from the
    /// metal there.
    fn ahead_of_it(&self, mut far: Fp) -> (Vec3Fp, Vec3Fp) {
        let (mut drag, mut from) = (*self, self.hops);
        loop {
            if let Some(at) = from {
                let gap = drag.place() - at;
                let whole = gap.length();
                if far < whole {
                    return (at + gap.scaled(far / whole), drag.seam().out);
                }
                far -= whole;
            }
            match drag.next().filter(|_| far > drag.left()) {
                Some(next) => (far, from, drag) = (far - drag.left(), next.hops, next),
                None => {
                    drag = drag.on_by(far);
                    return (drag.place(), drag.seam().out);
                }
            }
        }
    }

    /// Where its mech's middle belongs.
    fn place(&self) -> Vec3Fp {
        let up = RIDES + step_up(self.seam, self.ahead, self.left());
        self.seam().at(self.at) + self.seam().out.scaled(up)
    }

    /// The beginning of the line that comes after this one, if there is one, on the way there.
    fn next(&self) -> Option<Self> {
        let seam = next_leg(self.seam, self.ahead)?;
        let at = if self.ahead { Fp::ZERO } else { SEAMS[seam].length() };
        Some(Self { seam, at, hops: Some(self.on_by(self.left()).place()), ..*self })
    }
}

/// How much of the station is cut.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rend {
    /// For each line, the parts of it that are.
    pub cut: [u64; SEAMS.len()],
    /// What each mech is cutting right now.
    pub drags: [Option<Drag>; 2],
    /// The line that the player's blade is being drawn to, and for how many ticks it has been.
    pub comes: Option<(Drag, u16)>,
    /// Ticks for which it isn't drawn to any.
    pub(crate) rests: u16,
    /// Ticks until the rival strikes at whoever cuts, once they are in place for it.
    pub(crate) strikes: u16,
    /// The tick that the arm came free in.
    pub parted: Option<u32>,
    /// Ticks until the last of the arm goes, from then on.
    pub left: u32,
    /// How many pieces of it are gone, from the crown on.
    pub gone: usize,
    /// The place without the rest of the station. It never changes.
    adrift: Arc<Arena>,
}

/// From this far off a blade is drawn to a line, though from not much further in than the metal it is in.
const GRABS: Fp = fp_int(180);
const UNDER: Fp = fp_int(-50);
/// How fast it is drawn there at least, for how many ticks at most, and when it is there.
const DRAWN: Fp = fp_int(260);
const GIVES_UP: u16 = 150;
const THERE: Fp = fp_int(9);
/// After so many ticks a mech that is slower than this has something in its way.
const HELD_UP: (u16, Fp) = (20, fp_int(40));
/// So far behind where the long line has got to, and so far ahead of that, a blade is drawn to it. What it leaves out
/// ahead tears.
const BEHIND: Fp = fp_int(500);
const AHEAD: Fp = fp_int(600);
/// How high over the metal the middle of the mech is while its blade is in there, and how fast it is drawn back to there at
/// most.
const RIDES: Fp = fp_int(14);
const SETTLES: Fp = fp_int(120);
/// How far behind the blade the line goes up, and how far that reaches.
const TRAILS: Fp = fp_int(120);
const BLAST: Fp = fp_int(150);
/// A bend that changes the way by less than this doesn't have to be steered into. For one that does, the player has to look
/// or push no further away from where it goes than this. Both as the cosine of that.
pub const SLIGHT: Fp = Fp::lit("0.55");
const STEERS: Fp = Fp::lit("0.6");
/// What is left of its speed at a bend that nobody steered into, and how fast it gets that back with somebody who steers
/// along and with somebody who doesn't, in m/s2.
const DRAGS: Fp = Fp::lit("0.45");
const PICKS_UP: (Fp, Fp) = (fp_int(420), fp_int(85));
/// Ticks for which a blade is left alone after its mech climbed away, and after it was hit off the line.
const LEFT_ALONE: u16 = 75;
const KNOCKED: u16 = 24;
/// How long its engines still burn once it is off the line.
const BURNS: u16 = 30;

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
        cross(self.out, self.way().0)
    }

    /// The place on it that is so far along.
    pub fn at(&self, along: Fp) -> Vec3Fp {
        self.from + self.way().0.scaled(along)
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

/// The line that a blade comes to at the end of this one. The long one ends, those round the neck don't.
pub fn next_leg(seam: usize, ahead: bool) -> Option<usize> {
    const ROUND: usize = SEAMS.len() - LEGS;
    if seam >= LEGS {
        return Some(LEGS + (seam - LEGS + if ahead { 1 } else { ROUND - 1 }) % ROUND);
    }
    let next = if ahead { seam.checked_add(1) } else { seam.checked_sub(1) };
    next.filter(|next| *next < LEGS)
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
            comes: None,
            rests: 0,
            strikes: ticks(tuning.chase_first),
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

    /// The leg of the long line that it has got to, while there is any left.
    pub fn goes_on_at(&self) -> Option<usize> {
        (0..LEGS).find(|&leg| self.cut[leg] != u64::MAX)
    }

    /// How far down the long line it has got, in metres.
    fn got_to(&self) -> Fp {
        let Some(leg) = self.goes_on_at() else { return before(LEGS) };
        before(leg) + mul(self.whole_from(leg), SEAMS[leg].length())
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

    /// Ticks since the arm came free, by when its pieces go.
    pub fn adrift_for(&self, tuning: &Tuning) -> u32 {
        u32::from(ticks(tuning.wreck_time)).saturating_sub(self.left)
    }

    /// Ticks until the next piece of the arm goes, once it is adrift.
    pub fn next_goes(&self, tuning: &Tuning) -> Option<u32> {
        self.parted?;
        Some(goes_at(self.gone, tuning).saturating_sub(self.adrift_for(tuning)))
    }

    pub(crate) fn add_to(&self, sum: &mut Checksum) {
        let Self { cut, drags, comes, rests, strikes, parted, left, gone, adrift: _ } = self;
        cut.iter().for_each(|cut| sum.add(*cut as i64));
        for drag in drags.iter().copied().chain([comes.map(|(drag, _)| drag)]) {
            sum.add(
                drag.map_or(-1, |drag| (drag.seam as i64) << 2 | i64::from(drag.hops.is_some()) << 1 | i64::from(drag.ahead)),
            );
            sum.fp(drag.map_or(Fp::ZERO, |drag| drag.at));
            sum.fp(drag.map_or(Fp::ZERO, |drag| drag.speed));
            let at = drag.and_then(|drag| drag.hops).unwrap_or_default();
            [at.x, at.y, at.z].into_iter().for_each(|part| sum.fp(part));
        }
        sum.add(comes.map_or(0, |(_, since)| i64::from(since)) << 32 | i64::from(*rests) << 16 | i64::from(*strikes));
        sum.add(parted.map_or(-1, i64::from));
        sum.add(i64::from(*left) << 8 | *gone as i64);
    }
}

/// Ticks before a piece of the arm goes that it can be seen to.
pub const STRAINS: u32 = 240;

/// Ticks from when the arm comes free until this piece of it goes. The first two go soon, because the rival holds out until
/// then, and the last one takes everybody with it.
pub fn goes_at(pair: usize, tuning: &Tuning) -> u32 {
    let (first, whole) = (u32::from(ticks(tuning.wreck_first)), u32::from(ticks(tuning.wreck_time)));
    match pair as u32 {
        pair @ 0..2 => (first * (pair + 1)).min(whole),
        pair => (first * 2 + whole.saturating_sub(first * 2) * (pair - 1) / (PAIRS as u32 - 2)).min(whole),
    }
}

/// How long the legs of the long line before this one are.
fn before(leg: usize) -> Fp {
    SEAMS[..leg].iter().map(Seam::length).sum()
}

impl World {
    /// How the station is being cut apart, if this is the mission for it.
    pub fn rend(&self) -> Option<&Rend> {
        self.mission.as_ref()?.rend.as_ref()
    }

    /// The lines that a blade can be dragged along here.
    pub fn seams(&self) -> &'static [Seam] {
        if self.rend().is_some() { &SEAMS } else { &[] }
    }

    /// Draws the player's blade to a line, takes it along that, and has the rival chase it. `before` is what each mech had
    /// in its tanks, and how hot its engines were.
    pub(crate) fn drag_blades(&mut self, before: &[Kept], input: Input) {
        let Some(mut rend) = self.mission.as_mut().and_then(|mission| mission.rend.take()) else { return };
        let running = self.mission.as_ref().is_some_and(|mission| mission.outcome.is_none());
        rend.rests = rend.rests.saturating_sub(1);
        if !running || !self.has_a_grip(&mut rend) {
            (rend.drags[0], rend.comes) = (None, None);
        } else if self.mechs[0].blade.still == 0 {
            if let Some(drag) = rend.drags[0] {
                rend.drags[0] = self.drag_on(&mut rend, drag, input);
            } else {
                self.draw_near(&mut rend, input);
            }
            if rend.drags[0].is_some() || rend.comes.is_some() {
                let (energy, heat, tanks) = before[0];
                let mech = &mut self.mechs[0];
                (mech.energy, mech.heat, mech.gliding) = (mech.energy.max(energy), mech.heat.min(heat), false);
                mech.tanks = mech.tanks.max(tanks);
                // It never burns down while the metal pulls.
                mech.burn_ticks = mech.burn_ticks.max(BURNS);
                let ahead = mech.velocity;
                mech.burn_yaw = yaw_of(ahead.flat());
                mech.burn_pitch = angle_of(ahead.flat().length(), ahead.y) as i16;
            }
        }
        if running && rend.parted.is_none() {
            self.chase_the_blade(&mut rend);
        }
        self.mission.as_mut().expect("it was there").rend = Some(rend);
    }

    /// Whether the player's blade can be in the metal at all. The button that climbs gets it out. On its way over an edge it goes on
    /// to the end of that first, or it would be left inside of the hull that it goes through there.
    fn has_a_grip(&mut self, rend: &mut Rend) -> bool {
        let mech = &mut self.mechs[0];
        if mech.jump_pressed > 0 && (rend.drags[0].is_some() || rend.comes.is_some()) {
            (rend.rests, mech.burn_ticks) = (LEFT_ALONE, 0);
        }
        let hops = rend.drags[0].is_some_and(|drag| drag.hops.is_some());
        let able = mech.blade.stance == Stance::Drawn && mech.blade.strike.is_none() && mech.stagger_ticks == 0;
        mech.alive() && (hops || able && rend.rests == 0) && rend.parted.is_none()
    }

    /// A blade went into this mech: that throws its own out of the metal for a moment.
    pub(crate) fn knock_off_the_line(&mut self, victim: usize) {
        if victim == 0
            && let Some(rend) = self.mission.as_mut().and_then(|mission| mission.rend.as_mut())
        {
            let hops = rend.drags[0].filter(|drag| drag.hops.is_some());
            (rend.drags[0], rend.comes, rend.rests) = (hops, None, rend.rests.max(KNOCKED));
        }
    }

    /// Pulls a blade toward the nearest line that still has to be cut, and puts it in there.
    fn draw_near(&mut self, rend: &mut Rend, input: Input) {
        let Some((mut drag, gap)) = self.nearest_line(rend) else {
            rend.comes = None;
            return;
        };
        let since = rend.comes.map_or(0, |(_, since)| since + 1);
        let way = gap.normalized();
        if since > GIVES_UP || push(input, &self.tuning).dot(way) < Fp::lit("-0.6") && gap.length() > 40 {
            // Something is in the way, or somebody means to go elsewhere.
            (rend.comes, rend.rests) = (None, KNOCKED);
            return;
        }
        if since > HELD_UP.0 && self.mechs[0].velocity.length() < HELD_UP.1 {
            // It is pulled straight into a wall, and would hang there: time enough to fly round that.
            (rend.comes, rend.rests) = (None, LEFT_ALONE);
            return;
        }
        let mech = &mut self.mechs[0];
        drag.speed = mech.velocity.length().max(DRAWN);
        if gap.length() < THERE {
            rend.comes = None;
            self.tell(0, EventKind::BladeBites { seam: drag.seam });
            self.catch_up(rend, drag);
            rend.drags[0] = Some(drag);
            return;
        }
        // To a place further on, so that it is already going that way when it gets there.
        let to = drag.on_by(gap.length() / 2).place() - mech.middle();
        mech.velocity = to.normalized().scaled(drag.speed.min(gap.length() * 40));
        rend.comes = Some((drag, since));
    }

    /// Where a blade would go into the nearest line that it can go on with, and how far its mech is from there.
    fn nearest_line(&self, rend: &Rend) -> Option<(Drag, Vec3Fp)> {
        let mech = &self.mechs[0];
        let (at, looks) = (mech.middle(), look(mech.aim_yaw, mech.aim_pitch));
        let winds = rend.goes_on_at().is_some();
        let got_to = rend.got_to();
        let line = |seam: usize| {
            let line = &SEAMS[seam];
            let (along, _, high) = line.measure(at);
            let along = along.clamp(Fp::ZERO, line.length());
            if high < UNDER {
                return None;
            }
            if winds {
                let on = before(seam) + along - got_to;
                let on_it = on > -BEHIND && on < AHEAD;
                return on_it.then_some(Drag { seam, ahead: true, at: along, speed: Fp::ZERO, hops: None });
            }
            // Round the neck the way that it flies, or looks if it hardly does.
            let way = line.heads(true);
            let (goes, sees) = (mech.velocity.dot(way), looks.dot(way));
            let ahead = if goes.abs() > 60 { goes > 0 } else { sees >= 0 };
            (!rend.is_through(seam)).then_some(Drag { seam, ahead, at: along, speed: Fp::ZERO, hops: None })
        };
        let lines = if winds { 0..LEGS } else { LEGS..SEAMS.len() };
        let lines = lines.filter_map(line).map(|drag| (drag, drag.place() - at)).filter(|(_, gap)| gap.length() < GRABS);
        lines.min_by_key(|(_, gap)| gap.length())
    }

    /// What there is between where the long line had got to and a blade that goes into it further on tears.
    fn catch_up(&mut self, rend: &mut Rend, drag: Drag) {
        let Some(first) = rend.goes_on_at().filter(|first| *first <= drag.seam) else { return };
        for (seam, line) in SEAMS.iter().enumerate().take(drag.seam).skip(first) {
            let whole = Drag { seam, at: line.length(), ..drag };
            self.cut_along(rend, 0, whole, Fp::ZERO);
        }
        let from = if first == drag.seam { mul(rend.whole_from(first), SEAMS[first].length()) } else { Fp::ZERO };
        self.cut_along(rend, 0, drag, from);
    }

    /// One tick of a blade in the metal: how far it gets, and what it is in after that.
    fn drag_on(&mut self, rend: &mut Rend, mut drag: Drag, input: Input) -> Option<Drag> {
        let most = if drag.seam < LEGS { self.tuning.rend_most } else { self.tuning.rend_round };
        let looks = look(self.mechs[0].aim_yaw, self.mechs[0].aim_pitch);
        let pushes = push(input, &self.tuning);
        // Nobody can look where the ring round the neck goes as fast as that is.
        let rounds = drag.seam >= LEGS;
        let steers = |way: Vec3Fp| rounds || looks.dot(way) > STEERS || pushes.dot(way) > STEERS;
        let picks_up = if drag.speed > most || steers(drag.heads()) { PICKS_UP.0 } else { PICKS_UP.1 };
        drag.speed = approach(drag.speed, most, per_tick(picks_up));
        let mech = &mut self.mechs[0];
        let goes = per_tick(drag.speed);
        if let Some(at) = drag.hops {
            // Straight across, whatever stands out a little there.
            let gap = drag.place() - at;
            let whole = gap.length();
            let at = if whole > goes { at + gap.scaled(goes / whole) } else { drag.place() };
            mech.position = mech.position + (at - mech.middle());
            if whole > 1 {
                mech.velocity = gap.normalized().scaled(drag.speed);
            }
            drag.hops = (whole > goes).then_some(at);
            return Some(drag);
        }
        let from = drag.at;
        let left = drag.left();
        drag = drag.on_by(goes);
        let seam = drag.seam();
        let (far, aside, high) = seam.measure(mech.middle());
        let draw = |off: Fp| (off * 7).clamp(-SETTLES, SETTLES);
        let (in_line, down) = (draw(-aside), draw((drag.place() - seam.at(drag.at)).dot(seam.out) - high));
        // Where it is drawn to it goes at once, or a burn that steers for itself would never let it.
        mech.position = mech.position
            + seam.way().0.scaled(drag.at - far)
            + seam.side().scaled(per_tick(in_line))
            + seam.out.scaled(per_tick(down));
        mech.velocity = drag.heads().scaled(drag.speed) + seam.side().scaled(in_line / 2) + seam.out.scaled(down / 2);
        self.cut_along(rend, 0, drag, from);
        if left > goes {
            return Some(drag);
        }
        let Some(next) = drag.next() else {
            // Off the end of the long line, clear of the collar and on to the neck.
            let to = Vec3Fp::ints(0, halyard::LEVEL - 290, 90);
            let mech = &mut self.mechs[0];
            mech.velocity = (to - mech.middle()).normalized().scaled(drag.speed);
            return None;
        };
        if drag.seam >= LEGS && (LEGS..SEAMS.len()).all(|seam| rend.is_through(seam)) {
            return None;
        }
        if bends(drag.seam, next.seam, drag.ahead) < SLIGHT && !steers(next.heads()) {
            drag.speed = mul(drag.speed, DRAGS);
        }
        if drag.seam < LEGS && bends(drag.seam, next.seam, drag.ahead) < SLIGHT {
            self.tell(0, EventKind::BladeBites { seam: next.seam });
        }
        Some(Drag { speed: drag.speed, ..next })
    }

    /// Keeps the rival ahead of the blade that cuts the station up, out from the hull and with their face to it, so that
    /// whoever holds it sees every strike coming. One that is parried flies on beside it, and can be struck.
    fn chase_the_blade(&mut self, rend: &mut Rend) {
        /// How far ahead along the line, how far out from it and to a side, and for how long on each.
        const LEADS: Fp = fp_int(85);
        const OUT: Fp = fp_int(18);
        const ASIDE: Fp = fp_int(24);
        const SWAPS: u32 = 110;
        /// How far off they come after it from, how fast at most, and how hard they can turn, in m/s2.
        const COMES: Fp = fp_int(2_200);
        const FASTEST: Fp = fp_int(620);
        const TURNS: Fp = fp_int(1_400);
        /// How near to that place they have to be to strike.
        const READY: Fp = fp_int(70);
        let cuts = rend.drags[0].is_some();
        let Some(drag) = rend.drags[0].or(rend.comes.map(|(drag, _)| drag)) else { return };
        let (me, going, comes_in) = (self.mechs[0].middle(), self.mechs[0].velocity, self.comes_in(1).is_some());
        let every = ticks(match self.level(1) {
            Level::Easy => self.tuning.chase_every * 5 / 3,
            Level::Normal => self.tuning.chase_every * 4 / 3,
            Level::Hard => self.tuning.chase_every,
        });
        let Some(mech) = self.mechs.get(1).filter(|mech| mech.alive() && !comes_in && mech.blade.still == 0) else { return };
        if cuts {
            rend.strikes = rend.strikes.saturating_sub(1);
        }
        if mech.blade.thrown() {
            // Tumbles along, near enough to be struck.
            let mech = &mut self.mechs[1];
            mech.velocity = mech.velocity + (going - mech.velocity).scaled(Fp::lit("0.2"));
            rend.strikes = every;
            return;
        }
        if mech.blade.lunging() {
            rend.strikes = every;
            return;
        }
        let at = mech.middle();
        if mech.stagger_ticks > 0 || (at - me).length() > COMES {
            return;
        }
        let ((now, out), (soon, _)) = (drag.ahead_of_it(LEADS), drag.ahead_of_it(LEADS + per_tick(drag.speed)));
        let way = (soon - now).scaled(fp_int(60));
        let side = cross(out, way.normalized()).scaled(if (self.tick / SWAPS).is_multiple_of(2) { ASIDE } else { -ASIDE });
        let gap = now + out.scaled(OUT) + side - at;
        let mut want = way + gap.scaled(fp_int(4));
        if !self.in_sight(at, now + out.scaled(OUT)) {
            // Something of the arm is in between: out from it first.
            let off = at - Vec3Fp::ints(0, halyard::LEVEL, 0).with_z(at.z);
            want = way + off.normalized().scaled(fp_int(300)) + gap;
        }
        let want = if want.length() > FASTEST { want.normalized().scaled(FASTEST) } else { want };
        let ready = cuts && gap.length() < READY;
        let mech = &mut self.mechs[1];
        mech.velocity = toward(mech.velocity, want, per_tick(TURNS));
        (mech.boosting, mech.gliding) = (true, false);
        if !ready && mech.blade.strike.is_none() {
            // Not from here.
            rend.strikes = rend.strikes.max(1);
        }
    }

    /// What a bot does while it chases a blade that cuts the station up: it has its own out, and strikes when it is time.
    pub(crate) fn strikes_at_the_cutter(&self, me: usize, input: Input) -> Input {
        let Some(rend) = self.rend().filter(|rend| me == 1 && rend.parted.is_none()) else { return input };
        if rend.drags[0].is_none() && rend.comes.is_none() {
            return input;
        }
        let mech = &self.mechs[me];
        let mut input = Input { move_forward: 0, move_right: 0, ..input };
        let blade = &mech.blade;
        input.buttons = match blade.stance {
            Stance::Guns if !mech.held.has(Buttons::BLADE) => Buttons::BLADE,
            Stance::Drawn if rend.strikes == 0 && !mech.held.has(Buttons::RIGHT_HAND) => Buttons::RIGHT_HAND,
            _ => Buttons::default(),
        };
        input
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
