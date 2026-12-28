//! A tower block that falls across the avenue of a colony whose air is on its way out, and sails off to the hole with
//! whoever stands on it. It takes along what holds the doors there, and goes out with that.
//!
//! It lies on its back then, with its roof ahead. What it is made of is one block as seen from its own [`Frame`]: up is
//! the side that ends up on top, and ahead, toward -z, is the roof.

use crate::arena::Solid;
use crate::giant::{Deck, Frame};
use crate::math::{Fp, Vec2Fp, Vec3Fp, approach, cos_sin, fp_int, mul, per_tick, yaw_of};
use crate::mech;
use crate::places::bulkhead::{TOWER, WALL};
use crate::units::Unit;
use crate::world::{Checksum, EventKind, World};

/// From its middle to its sides, and to its roof or its foot.
const HALF: i32 = 28;
const LONG: i32 = 88;
/// The only block there is of it.
const BODY: [Solid; 1] = [Solid { min: Vec3Fp::ints(-HALF, -HALF, -LONG), max: Vec3Fp::ints(HALF, HALF, LONG) }];
/// Ticks from coming loose to lying on the air.
pub const FALLS: u32 = 270;
/// How high its middle is once it lies there, and when it gets to the hole.
const LIES: i32 = 50;
const COMES_IN: i32 = 80;
/// Where its middle is when its roof strikes what stands in the hole.
const STRIKES: Fp = fp_int(WALL + 42 + LONG);
/// How long it takes to push that out, and how fast it still goes meanwhile.
pub const PUSHES: u32 = 80;
const GRINDS: Fp = fp_int(13);
/// How fast it gets faster with somebody on it, in m/s², and without anybody.
const HURRIES: Fp = Fp::lit("8.5");
const DAWDLES: Fp = Fp::lit("2.2");
const FASTEST: Fp = fp_int(118);
/// Nothing of it matters any more from here on.
const LOST: Fp = fp_int(-2_600);
const LEAVES: Fp = fp_int(-1_010);

/// What it does, and since when.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Course {
    Stands,
    Falls(u32),
    /// Down the avenue.
    Sails(u32),
    /// Its roof is in what holds the doors, and in the end that gives way.
    Struck(u32),
    Gone,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tower {
    pub course: Course,
    pub frame: Frame,
    /// The same one tick ago.
    before: Frame,
    /// How fast it goes, toward -z.
    pub speed: Fp,
    /// Which full mechs stand on it, a bit for each.
    riders: u32,
    /// Somebody of the player's has been on it since it lies there.
    pub boarded: bool,
    /// Whom it has run into, a bit for each unit.
    struck: u64,
    /// Ticks until the rival may jump onto it, and from where and since when they do.
    waits: u16,
    pub leap: Option<(Vec3Fp, u16)>,
}

/// How long the rival is in the air for that, and how high up.
pub const LEAPS: u16 = 105;
const ARC: Fp = fp_int(130);
/// Where they come down, seen from its middle: by the roof, with the wind in the face.
const LANDS: Vec3Fp = Vec3Fp::ints(0, HALF, 26 - LONG);

/// Lies on its back and leans over to the side by so much. At a quarter of a turn from that it stands upright.
fn turned(at: Vec3Fp, up: u16, roll: i32) -> Frame {
    let (level, rise) = cos_sin(up);
    let (cos, sin) = cos_sin(roll as u16);
    let y = Vec3Fp::new(Fp::ZERO, level, rise);
    let z = Vec3Fp::new(Fp::ZERO, -rise, level);
    let x = Vec3Fp::ints(1, 0, 0);
    Frame { at, axes: [x.scaled(cos) + y.scaled(sin), y.scaled(cos) - x.scaled(sin), z] }
}

fn eased(share: Fp) -> Fp {
    mul(mul(share, share), fp_int(3) - share * 2)
}

impl Tower {
    pub(crate) fn new() -> Self {
        let frame = turned(TOWER.middle(), 0x4000, 0);
        Self {
            course: Course::Stands,
            frame,
            before: frame,
            speed: Fp::ZERO,
            riders: 0,
            boarded: false,
            struck: 0,
            waits: 80,
            leap: None,
        }
    }

    /// It is on its way: something that is solid, and moves.
    pub fn goes(&self) -> bool {
        !matches!(self.course, Course::Stands | Course::Gone)
    }

    /// It lies on the air, and can be stood on.
    pub fn floats(&self) -> bool {
        matches!(self.course, Course::Sails(_) | Course::Struck(_))
    }

    /// Whether this full mech stands on it.
    pub fn carries(&self, mech: usize) -> bool {
        self.riders >> mech & 1 == 1
    }

    /// What it was made of and how it lay one tick ago, for whoever draws it.
    pub fn frames(&self) -> [Frame; 2] {
        [self.before, self.frame]
    }

    /// How far its roof still is from what it is going to strike, in metres.
    pub fn left_to_go(&self) -> Fp {
        if matches!(self.course, Course::Struck(_) | Course::Gone) { Fp::ZERO } else { (self.frame.at.z - STRIKES).max(Fp::ZERO) }
    }

    /// The middle of the side that is on top.
    pub fn top(&self) -> Vec3Fp {
        self.frame.place(Vec3Fp::up(fp_int(HALF)))
    }

    /// Near enough to go along with it.
    pub(crate) fn is_near(&self, at: Vec3Fp) -> bool {
        let own = self.frame.own(at);
        self.floats() && own.x.abs() < HALF + 12 && own.z.abs() < LONG + 12 && own.y > 0 && own.y < HALF + 70
    }

    pub(crate) fn deck(&self, at: Vec3Fp) -> Option<Deck<'static>> {
        let own = self.frame.own(at);
        let near = self.floats() && own.x.abs() < HALF + 14 && own.z.abs() < LONG + 14 && own.y.abs() < 110;
        near.then(|| Deck { frame: self.frame, solids: &BODY, under: fp_int(-HALF) })
    }

    /// Before a full mech moves: carries it along, and has its velocity be the one over the deck. Gives what to put back
    /// after that.
    pub(crate) fn carry(&self, mech: usize, at: &mut Vec3Fp, velocity: &mut Vec3Fp) -> Option<Vec3Fp> {
        if !self.is_near(*at) {
            return None;
        }
        let flow = Vec3Fp::new(Fp::ZERO, Fp::ZERO, -self.speed);
        *at = if self.carries(mech) { self.frame.place(self.before.own(*at)) } else { *at + flow.per_tick() };
        *velocity = *velocity - flow;
        Some(flow)
    }

    /// How far along `way` a line from `from` first meets it, as a share of `way`.
    pub fn first_touch(&self, from: Vec3Fp, way: Vec3Fp) -> Option<Fp> {
        const REACH: Fp = fp_int(130);
        if !self.goes() {
            return None;
        }
        let off = from - self.frame.at;
        let near = |off: Fp, way: Fp| off.min(off + way) < REACH && off.max(off + way) > -REACH;
        if !(near(off.x, way.x) && near(off.y, way.y) && near(off.z, way.z)) {
            return None;
        }
        BODY[0].first_touch(self.frame.own(from), self.frame.own_way(way))
    }

    /// Whether a body is in it.
    fn meets(&self, unit: &Unit) -> bool {
        let own = self.frame.own(unit.middle());
        let (wide, high) = (unit.size.radius, unit.size.height / 2);
        own.x.abs() < fp_int(HALF) + wide && own.y.abs() < fp_int(HALF - 3) + high && own.z.abs() < fp_int(LONG) + wide
    }

    /// Moves on by a tick. Says whether it struck what is in the hole in this one.
    fn move_on(&mut self, tick: u32) -> bool {
        self.before = self.frame;
        let foot = Vec3Fp { y: TOWER.min.y, z: TOWER.min.z, ..TOWER.middle() };
        match self.course {
            Course::Stands | Course::Gone => {}
            Course::Falls(since) => {
                let share = (Fp::from_num(tick.saturating_sub(since)) / FALLS as i32).min(Fp::ONE);
                // Over the edge of its foot: hardly at first, and then all at once. The air catches it.
                let over = mul(Fp::lit("0.1"), share) + mul(Fp::lit("0.9"), eased(mul(share, share)));
                let up = (mul(Fp::ONE - over, fp_int(0x4000)).to_num::<i32>()) as u16;
                let (level, rise) = cos_sin(up);
                let sinks = mul(eased(share), foot.y - fp_int(LIES - HALF));
                let at = Vec3Fp {
                    x: mul(foot.x, Fp::ONE - eased(share)),
                    y: foot.y - sinks + rise * LONG + level * HALF,
                    z: foot.z + rise * HALF - level * LONG,
                };
                self.frame = turned(at, up, 0);
                if share == Fp::ONE {
                    self.course = Course::Sails(tick);
                }
            }
            Course::Sails(since) => {
                let rate = if self.boarded { HURRIES } else { DAWDLES };
                self.speed = approach(self.speed, FASTEST, per_tick(rate));
                let mut at = self.frame.at;
                at.z -= per_tick(self.speed);
                // Up to where it is going to strike, and never quite still.
                let wants = if at.z < 0 { fp_int(COMES_IN) } else { fp_int(LIES) };
                at.y = approach(at.y, wants, per_tick(fp_int(6)));
                let (_, sway) = cos_sin(((tick - since) * 210) as u16);
                let settles = (Fp::from_num(tick - since) / 60).min(Fp::ONE);
                self.frame = turned(at, 0, mul(sway, settles * 420).to_num());
                if at.z <= STRIKES {
                    self.course = Course::Struck(tick);
                    return true;
                }
            }
            Course::Struck(since) => {
                let gone = tick - since;
                self.speed = if gone < PUSHES { GRINDS } else { approach(self.speed, fp_int(190), per_tick(fp_int(55))) };
                let mut at = self.frame.at;
                at.z -= per_tick(self.speed);
                // Its roof goes down first once nothing is in its way.
                let nods = gone.saturating_sub(PUSHES) * 26;
                self.frame = turned(at, 0u16.wrapping_sub(nods.min(0x3000) as u16), 0);
                if at.z < LOST {
                    (self.course, self.riders) = (Course::Gone, 0);
                }
            }
        }
        false
    }

    /// Adds everything that can change a later step.
    pub(crate) fn add_to(&self, sum: &mut Checksum) {
        let Self { course, frame, before, speed, riders, boarded, struck, waits, leap } = self;
        let (kind, since) = match course {
            Course::Stands => (0, 0),
            Course::Falls(since) => (1, *since),
            Course::Sails(since) => (2, *since),
            Course::Struck(since) => (3, *since),
            Course::Gone => (4, 0),
        };
        sum.add(kind << 32 | i64::from(since));
        for frame in [frame, before] {
            sum.vec3(frame.at);
            frame.axes.iter().for_each(|axis| sum.vec3(*axis));
        }
        sum.fp(*speed);
        sum.add(i64::from(*riders) << 1 | i64::from(*boarded));
        sum.add(*struck as i64);
        sum.add(i64::from(*waits));
        if let Some((from, since)) = leap {
            sum.vec3(*from);
            sum.add(i64::from(*since));
        }
    }
}

impl World {
    /// The tower that falls across the avenue, from when it is there to fall.
    pub fn tower(&self) -> Option<&Tower> {
        self.gale().map(|gale| &gale.tower)
    }

    /// Moves it on, and lets it go through whatever is in its way. Says whether it struck home in this tick.
    pub(crate) fn sail(&mut self, tower: &mut Tower) -> bool {
        if !tower.goes() {
            return false;
        }
        let strikes = tower.move_on(self.tick);
        tower.boarded |= tower.floats() && tower.carries(0);
        if tower.frame.at.z > fp_int(WALL) {
            self.go_through_props(tower);
        }
        self.run_into(tower);
        self.leap_aboard(tower);
        if strikes {
            // Its roof kicks up as it buckles, and throws them back up the street.
            for index in 0..self.mechs.len() {
                if tower.carries(index) {
                    let mech = &mut self.mechs[index];
                    mech.velocity.z = fp_int(34);
                    mech.velocity.y = fp_int(44);
                    mech.grounded = false;
                    tower.riders &= !(1 << index);
                }
            }
        }
        strikes
    }

    /// The rival doesn't let the player get away on it: one great leap, and they stand on the end that goes ahead.
    fn leap_aboard(&mut self, tower: &mut Tower) {
        const AGAIN: u16 = 200;
        let sails = matches!(tower.course, Course::Sails(_));
        let up = self.mechs.get(1).is_some_and(|rival| rival.alive() && rival.stagger_ticks == 0 && !rival.grab.hangs());
        if !sails || !up {
            tower.leap = None;
            return;
        }
        let Some((from, since)) = tower.leap else {
            if !tower.carries(0) || tower.carries(1) || tower.left_to_go() < 260 {
                return;
            }
            tower.waits = tower.waits.saturating_sub(1);
            if tower.waits == 0 {
                (tower.leap, tower.waits) = (Some((self.mechs[1].position, 0)), AGAIN);
                self.tell(1, EventKind::Leaps);
            }
            return;
        };
        let share = (Fp::from_num(since + 1) / i32::from(LEAPS)).min(Fp::ONE);
        let to = tower.frame.place(LANDS);
        let arc = mul(mul(share, Fp::ONE - share) * 4, ARC);
        let at = from + (to - from).scaled(share) + Vec3Fp::up(arc);
        let looks = yaw_of((self.mechs[0].position - at).flat());
        let mech = &mut self.mechs[1];
        (mech.position, mech.velocity, mech.grounded) = (at, Vec3Fp::ZERO, false);
        (mech.burn_ticks, mech.dash_ticks) = (0, 0);
        (mech.body_yaw, mech.aim_yaw) = (looks, looks);
        tower.leap = (share < Fp::ONE).then_some((from, since + 1));
    }

    fn go_through_props(&mut self, tower: &Tower) {
        let (at, reach) = (tower.frame.at, tower.frame.axes);
        // Its size along the world's axes.
        let half =
            |pick: fn(Vec3Fp) -> Fp| pick(reach[0]).abs() * HALF + pick(reach[1]).abs() * HALF + pick(reach[2]).abs() * LONG;
        let half = Vec3Fp::new(half(|way| way.x), half(|way| way.y), half(|way| way.z));
        let (min, max) = (at - half, at + half);
        for index in 0..self.props.len() {
            let prop = self.arena.props()[index];
            let solid = prop.solid;
            let meets = solid.min.x < max.x && solid.max.x > min.x && solid.min.y < max.y && solid.max.y > min.y;
            if !self.props[index].broken && !prop.kind.holds() && meets && solid.min.z < max.z && solid.max.z > min.z {
                self.break_prop(index, Vec3Fp::new(Fp::ZERO, fp_int(14), -tower.speed - fp_int(20)), 0);
            }
        }
    }

    /// Whoever is in its way and not on top of it.
    fn run_into(&mut self, tower: &mut Tower) {
        for index in 0..self.first_fixture().min(64) {
            let unit = self.unit(index);
            if !unit.alive || tower.struck >> index & 1 == 1 || !tower.meets(&unit) {
                continue;
            }
            let own = tower.frame.own(unit.position);
            // It pushes whoever is beside it out of the way, and only its roof hits them.
            if self.is_mech(index) && tower.floats() && (own.y > HALF - 6 || own.z > 8 - LONG) {
                continue;
            }
            tower.struck |= 1 << index;
            let light = !self.is_mech(index);
            let damage = if light { fp_int(30_000) } else { self.tuning.tower_damage };
            self.tell(index, EventKind::Slammed { damage, at: unit.middle() });
            let side = if own.x < 0 { Fp::NEG_ONE } else { Fp::ONE };
            let away = Vec2Fp::new(side * 60, -tower.speed);
            self.hurt(index, index, damage, self.tuning.gun_impact * 2, away);
        }
    }

    /// After a full mech has moved: whether it stands on the tower now.
    pub(crate) fn note_who_rides(&mut self, index: usize) {
        let mech = &self.mechs[index];
        let (at, stood) = (mech.position, mech.alive() && mech.grounded);
        let Some(tower) = self.mission.as_mut().and_then(|mission| mission.gale.as_mut()).map(|gale| &mut gale.tower) else {
            return;
        };
        let stands = stood
            && tower.frame.at.z > LEAVES
            && tower.deck(at).is_some_and(|deck| {
                let top = crate::body::deck_top(&deck, at.flat(), at.y + Fp::ONE, mech::RADIUS);
                top.is_some_and(|top| (top - at.y).abs() < Fp::lit("0.5"))
            });
        tower.riders = tower.riders & !(1 << index) | u32::from(stands) << index;
    }
}
