//! The air of a colony on its way out through a hole in the wall. It carries along everybody and everything: those
//! who fly far more than those with their feet on the ground, and hardly anybody who has a building between them
//! and where it comes from. What it has torn loose comes flying with it.
//!
//! It is the air that moves, so a mech's own speed stays what it was. What the air does comes on top of that.

use crate::arena::Arena;
use crate::body;
use crate::combat::{ENDS, Weapon};
use crate::fixtures::FixtureKind;
use crate::math::{Fp, Vec2Fp, Vec3Fp, approach, cos_sin, fp_int, mul, per_tick, ticks, wide_mul};
use crate::mech::forward;
use crate::mission::{Mission, Objective, Outcome};
use crate::places::bulkhead::{GAPS, INSIDE, MOUTH, PIECES, Piece, THICK, TOWER_TOP, WALL, parts};
use crate::props::{Ground, PropKind, PropState};
use crate::tower::{Course, PUSHES, Tower};
use crate::troops::roll;
use crate::tuning::Tuning;
use crate::units::{Size, Unit};
use crate::vents::{Beat, Blow};
use crate::world::{Checksum, EventKind, World};

/// The tick the wall breaks open in.
/// Until then it is a street like any other.
pub const WALL_BREAKS: u32 = 720;
const GUST: Beat = Beat { every: 1_020, warning: 120, lasts: 210 };
const FIRST_GUST: u32 = WALL_BREAKS + 1_020;
/// The doors fall shut so many ticks after the last ram broke, and then the air comes to rest.
pub const SHUTS: u32 = 84;
/// How strong it blows for each goal.
const STRENGTH: [Fp; 7] = [Fp::ONE, Fp::ONE, Fp::lit("0.85"), Fp::ONE, Fp::lit("0.8"), Fp::ONE, Fp::lit("1.15")];
/// When each top of a building goes: the goal, and so many ticks into it. The last of them doesn't fly off by itself:
/// see `tower.rs`.
const TEARS: [(usize, u32); TOWER_TOP] = [(1, 350), (1, 205), (2, 420), (3, 640), (3, 260), (4, 420), (3, 1_000)];
/// How long after the wall broke the air takes until it blows as hard as it can, in ticks.
const GATHERS: u32 = 130;
/// Ticks in which a cable that was cut whips back to where it came from.
pub const LASHES: u32 = 78;
/// Where the cables come out of the machine in the hole, on its right side.
const CABLE: Vec3Fp = Vec3Fp::ints(40, 212, WALL + 10);
/// And how high over its foot an anchor holds one.
const HOLDS: i32 = 27;
/// How long the rival gets to stand in the way before the tower falls all the same.
const FACED: u32 = 60 * 70;
/// The doors get so far within so many ticks of the tower's striking home.
const CLOSES: [u32; 2] = [90, 190];
/// How much of the wind reaches the rival, who walks against it.
const WALKS: Fp = Fp::lit("0.3");
/// Nothing is left of whoever gets this far out, but the player, who has a moment to come back.
const GONE: Fp = fp_int(WALL - THICK - 120);
/// How much of the air a mech feels behind a building.
const LEE: Fp = Fp::lit("0.2");
/// So far up the wind it looks for a building.
const SHELTER: Fp = fp_int(60);

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum WreckKind {
    /// A container.
    Crate,
    Truck,
    /// A piece of a wall, or of a street.
    Slab,
    /// A tram, off its rails.
    Tram,
    /// The top of a building, by its place among them.
    Top(usize),
}

/// Something that the air has torn loose, on its way to the hole.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Wreck {
    pub id: u32,
    pub kind: WreckKind,
    pub at: Vec3Fp,
    pub velocity: Vec3Fp,
    /// It is turned about its x axis by `tilt`, and then about y by `yaw`. Each tick adds the `spin` to them.
    pub tilt: u16,
    pub yaw: u16,
    pub spin: (i16, i16),
    pub armor: Fp,
    pub age: u16,
    /// How fast it goes to the side and up until it is this far down the wind. From there on the air takes it.
    drift: Vec3Fp,
    until: Fp,
    /// Whom it has struck already, a bit for each unit.
    struck: u64,
    /// It lies on the ground, and nothing moves it any more.
    pub rests: bool,
}

/// What has to happen in a colony whose air is on its way out, where that is no matter of what is destroyed.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Stretch {
    /// Nothing is wrong yet.
    Quiet,
    /// The rival stands in the way.
    Face,
    /// The tower sails into what holds the doors.
    Ride,
    /// Away from the doors before they shut.
    Back,
}

/// A cable that was cut, on its way back to the machine in the hole. Its loose end sweeps across the street.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Lash {
    /// Which of the anchors held it.
    pub anchor: usize,
    /// Where that is.
    foot: Vec3Fp,
    /// Ticks since it was cut.
    pub age: u32,
    /// Whom it has struck, a bit for each unit.
    struck: u64,
}

impl Lash {
    /// Where the end of a cable is that still hangs on the machine, and where its loose end is after so many ticks.
    pub fn ends(foot: Vec3Fp, age: u32) -> [Vec3Fp; 2] {
        let side = if foot.x < 0 { Fp::NEG_ONE } else { Fp::ONE };
        let from = Vec3Fp { x: mul(CABLE.x, side), ..CABLE };
        let share = (Fp::from_num(age.min(LASHES)) / LASHES as i32).min(Fp::ONE);
        let left = Fp::ONE - share;
        let square = mul(share, share);
        // Down onto the street first, over to the other side of it, and up and away at last.
        let (_, swing) = cos_sin((share * 0x7FFF).to_num::<i32>() as u16);
        let x = mul(foot.x, left) + mul(from.x, share) - mul(side, swing * 150);
        let y = foot.y + mul(left, left) * HOLDS + mul(mul(square, square), from.y);
        let z = foot.z + mul(from.z - foot.z, square);
        [from, Vec3Fp::new(x, y.max(fp_int(5)), z)]
    }

    /// The same for this one now.
    pub fn now(&self) -> [Vec3Fp; 2] {
        Self::ends(self.foot, self.age)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gale {
    /// How hard it blows. 1 is the usual.
    pub strength: Fp,
    /// How far the doors have closed, by the place they stand in. In the last one they are shut.
    pub doors: usize,
    pub wrecks: Vec<Wreck>,
    pub tower: Tower,
    pub lashes: Vec<Lash>,
    /// Which of the cables have been cut, a bit for each.
    cut: u8,
    /// How the air carries each unit, in metres a second.
    carried: Vec<Vec3Fp>,
    /// Ticks that the player has been out in space.
    pub outside: u16,
    /// Ticks in which nothing strikes the player, because something just has.
    spared: u16,
    /// Ticks until it brings something else.
    wait: u16,
    next: u32,
    dice: u32,
}

impl WreckKind {
    /// How wide it is from the middle, and how long from there to where its round ends begin.
    pub fn reach(self) -> (Fp, Fp) {
        match self {
            Self::Crate => (fp_int(5), fp_int(4)),
            Self::Truck => (fp_int(4), fp_int(5)),
            Self::Slab => (fp_int(10), Fp::ZERO),
            Self::Tram => (fp_int(6), fp_int(18)),
            Self::Top(top) => {
                let size = top_size(top);
                let long = size.x.max(size.y).max(size.z) / 2;
                let wide = if long * 2 == size.x { size.y.min(size.z) } else { size.x.min(size.z) } / 2;
                (wide, (long - wide).max(Fp::ZERO))
            }
        }
    }

    fn armor(self) -> Fp {
        fp_int(match self {
            Self::Crate | Self::Truck => 60,
            Self::Slab => 200,
            Self::Tram => 340,
            Self::Top(_) => 6_000,
        })
    }

    /// Armor that it costs to be struck by one.
    fn damage(self) -> Fp {
        fp_int(match self {
            Self::Crate => 150,
            Self::Truck => 130,
            Self::Slab => 220,
            Self::Tram => 300,
            Self::Top(_) => 480,
        })
    }

    /// How fast it goes next to a mech that lets itself be carried, and how soon.
    fn sails(self) -> (Fp, Fp) {
        let (fast, soon) = match self {
            Self::Crate => (Fp::lit("2.3"), 70),
            Self::Truck => (Fp::lit("2.5"), 80),
            Self::Slab => (Fp::lit("2"), 60),
            Self::Tram => (Fp::lit("1.9"), 45),
            Self::Top(_) => (Fp::lit("1.45"), 22),
        };
        (fast, fp_int(soon))
    }

    /// It breaks up on whatever it strikes first.
    fn is_small(self) -> bool {
        matches!(self, Self::Crate | Self::Truck | Self::Slab)
    }
}

fn top_size(top: usize) -> Vec3Fp {
    let solid = PIECES.iter().find(|(part, _)| *part == Piece::Top(top)).expect("there is one").1;
    solid.max - solid.min
}

impl Wreck {
    /// Which way its long side points.
    fn along(&self) -> Vec3Fp {
        let own = match self.kind {
            WreckKind::Top(top) if top_size(top).x > top_size(top).y => Vec3Fp::new(Fp::ONE, Fp::ZERO, Fp::ZERO),
            WreckKind::Top(_) => Vec3Fp::up(Fp::ONE),
            _ => Vec3Fp::new(Fp::ZERO, Fp::ZERO, Fp::ONE),
        };
        let (cos, sin) = cos_sin(self.tilt);
        let way = Vec3Fp::new(own.x, mul(own.y, cos) - mul(own.z, sin), mul(own.y, sin) + mul(own.z, cos));
        let (cos, sin) = cos_sin(self.yaw);
        Vec3Fp::new(mul(way.x, cos) + mul(way.z, sin), way.y, mul(way.z, cos) - mul(way.x, sin))
    }

    /// The balls that stand for its body: their middles, and how wide each is.
    pub fn balls(&self) -> impl Iterator<Item = (Vec3Fp, Fp)> + use<> {
        let (radius, half) = self.kind.reach();
        let each = (half / radius).ceil().to_num::<i32>();
        let (at, along) = (self.at, self.along());
        (-each..=each).map(move |ball| (at + along.scaled(half * ball / each.max(1)), radius))
    }

    /// Whether it touches a body.
    fn meets(&self, unit: &Unit) -> bool {
        // Nearly all of them are far from nearly everybody.
        let (radius, half) = self.kind.reach();
        let far = radius + half + unit.size.height;
        let off = self.at - unit.position;
        if off.x.abs().max(off.y.abs()).max(off.z.abs()) > far {
            return false;
        }
        self.balls().any(|(at, radius)| {
            let near = unit.position + Vec3Fp::up((at.y - unit.position.y).clamp(Fp::ZERO, unit.size.height));
            let reach = radius + unit.size.radius;
            let off = at - near;
            off.x.abs().max(off.y.abs()).max(off.z.abs()) < reach && off.length_squared() < wide_mul(reach, reach)
        })
    }
}

/// How much of the wind somebody feels. `lightness` is what [`crate::loadout::Rig`] has: tons hold on, and somebody
/// light is blown further.
pub(crate) fn share(tuning: &Tuning, grounded: bool, lightness: Fp) -> Fp {
    let weight = Fp::ONE + mul(lightness - Fp::ONE, tuning.air_weight / 100);
    let feet = if grounded { tuning.air_feet / 100 } else { Fp::ONE };
    mul(feet, weight.clamp(Fp::lit("0.5"), Fp::lit("1.5")))
}

impl Gale {
    pub(crate) fn new(units: usize) -> Self {
        Self {
            strength: Fp::ZERO,
            doors: 0,
            wrecks: Vec::new(),
            tower: Tower::new(),
            lashes: Vec::new(),
            cut: 0,
            carried: vec![Vec3Fp::ZERO; units],
            outside: 0,
            spared: 0,
            wait: 0,
            next: 0,
            dice: 9_137,
        }
    }

    /// Whether it is about to blow harder for a while, or does.
    pub fn gust(tick: u32) -> Blow {
        GUST.at(tick, FIRST_GUST)
    }

    /// How the air moves at a place, in metres a second, where nothing is in its way.
    pub fn flow(&self, tuning: &Tuning, at: Vec3Fp) -> Vec3Fp {
        /// From here on it gets faster toward the hole.
        const NEAR: Fp = fp_int(430);
        if self.strength == 0 {
            return Vec3Fp::ZERO;
        }
        let air = mul(tuning.air_speed, self.strength);
        let past = fp_int(WALL) - at.z;
        if past > 0 {
            // Out there it thins out.
            let left = (Fp::ONE - past / 190).max(Fp::ZERO);
            return Vec3Fp::new(Fp::ZERO, Fp::ZERO, -mul(air * 2, left));
        }
        // Around what stands in the hole.
        let gap = fp_int(GAPS[self.doors]).clamp(fp_int(92), fp_int(MOUTH));
        let wide = at.x.abs().clamp(fp_int(70), gap * 4 / 5);
        let hole = Vec3Fp::new(if at.x < 0 { -wide } else { wide }, at.y.clamp(fp_int(40), fp_int(330)), fp_int(WALL - THICK));
        let way = hole - at;
        let near = (Fp::ONE - way.length() / NEAR).max(Fp::ZERO);
        way.normalized().scaled(mul(air, Fp::lit("0.85") + mul(near, Fp::lit("1.25"))))
    }

    /// How the air carries a unit now, in metres a second.
    pub fn carries(&self, unit: usize) -> Vec3Fp {
        self.carried.get(unit).copied().unwrap_or_default()
    }

    /// Takes a mech along for a tick, by its [`share`] of the wind. It stops at whatever is in the way.
    pub(crate) fn carry(
        &mut self,
        unit: usize,
        at: &mut Vec3Fp,
        share: Fp,
        ground: &mut Ground,
        step_height: Fp,
        tuning: &Tuning,
    ) {
        /// How soon it takes somebody along, and lets go of them.
        const TAKES: Fp = fp_int(75);
        const LETS_GO: Fp = fp_int(150);
        let mut wants = self.flow(tuning, *at).scaled(share);
        let middle = *at + Vec3Fp::up(ground.size.middle);
        if self.tower.is_near(*at) {
            // It goes with the wind, and so does whoever is on it.
            wants = Vec3Fp::ZERO;
        } else if unit == 1 {
            wants = wants.scaled(WALKS);
        }
        if wants != Vec3Fp::ZERO && sheltered(ground.arena, ground.props, middle, wants) {
            wants = wants.scaled(LEE);
        }
        let now = &mut self.carried[unit];
        let rate = if wants.length_squared() > now.length_squared() { TAKES } else { LETS_GO };
        *now = follow(*now, wants, per_tick(rate));
        if now.flat() == Vec2Fp::ZERO {
            return;
        }
        *at = at.with_flat(at.flat() + now.per_tick().flat());
        let mut still = Vec3Fp::ZERO;
        body::settle(ground, at, &mut still, step_height);
    }

    /// Adds everything that can change a later step. Taken apart by name, so that a new field does not
    /// compile until it is added here.
    pub(crate) fn add_to(&self, sum: &mut Checksum) {
        let Self { strength, doors, wrecks, tower, lashes, cut, carried, outside, spared, wait, next, dice } = self;
        sum.fp(*strength);
        sum.add(*doors as i64);
        for Wreck { id, kind, at, velocity, tilt, yaw, spin, armor, age, drift, until, struck, rests } in wrecks {
            sum.add(i64::from(*id) << 32 | i64::from(*tilt) << 16 | i64::from(*yaw));
            sum.add(match kind {
                WreckKind::Crate => 0,
                WreckKind::Truck => 1,
                WreckKind::Slab => 2,
                WreckKind::Tram => 3,
                WreckKind::Top(top) => 4 + *top as i64,
            });
            [at, velocity, drift].into_iter().for_each(|value| sum.vec3(*value));
            sum.add(i64::from(spin.0) << 16 | i64::from(spin.1 as u16));
            sum.fp(*armor);
            sum.fp(*until);
            sum.add(i64::from(*age) << 1 | i64::from(*rests));
            sum.add(*struck as i64);
        }
        tower.add_to(sum);
        for Lash { anchor, foot, age, struck } in lashes {
            sum.add((*anchor as i64) << 32 | i64::from(*age));
            sum.vec3(*foot);
            sum.add(*struck as i64);
        }
        sum.add(i64::from(*cut));
        carried.iter().for_each(|value| sum.vec3(*value));
        for value in [u32::from(*outside), u32::from(*spared), u32::from(*wait), *next, *dice] {
            sum.add(i64::from(value));
        }
    }

    fn add(&mut self, kind: WreckKind, at: Vec3Fp, velocity: Vec3Fp, drift: Vec3Fp, until: Fp) -> &mut Wreck {
        let id = self.next;
        self.next += 1;
        // A long thing turns slowly.
        let most = match kind {
            WreckKind::Top(_) => 60,
            WreckKind::Tram => 230,
            _ => 520,
        };
        let mut spin = || (i32::from(roll(&mut self.dice)) * 2 * most / 65_536 - most) as i16;
        let spin = (spin(), spin());
        let (tilt, yaw) = (roll(&mut self.dice), roll(&mut self.dice));
        let armor = kind.armor();
        let wreck = Wreck { id, kind, at, velocity, tilt, yaw, spin, armor, age: 0, drift, until, struck: 0, rests: false };
        self.wrecks.push(wreck);
        self.wrecks.last_mut().expect("just pushed")
    }

    /// A number between these two.
    fn between(&mut self, least: i32, most: i32) -> Fp {
        fp_int(least) + Fp::from_bits(i32::from(roll(&mut self.dice))) * (most - least)
    }

    /// Lets something else come down the wind. Whoever looks where it comes from gets some of it thrown straight at
    /// them, because they can see it. Whoever has their back to it is spared: it goes by, and only looks close.
    fn bring(&mut self, tuning: &Tuning, me: Vec3Fp, looks: u16) {
        /// The most there can be at a time.
        const MOST: usize = 24;
        /// This much room it leaves to whoever can't see it coming.
        const ROOM: i32 = 26;
        if self.wrecks.len() >= MOST {
            return;
        }
        let sees = forward(looks).z > Fp::lit("0.25");
        let kind = match roll(&mut self.dice) % 20 {
            0..=6 => WreckKind::Crate,
            7..=11 => WreckKind::Truck,
            12..=16 => WreckKind::Slab,
            _ => WreckKind::Tram,
        };
        let far = if sees { 780 } else { 420 };
        let from = (me.z + fp_int(far)).clamp(fp_int(-300), fp_int(1_500));
        let speed = mul(mul(tuning.air_speed, self.strength), kind.sails().0).max(fp_int(20));
        let time = ((from - me.z) / speed).max(Fp::ONE);
        let aimed = roll(&mut self.dice) % 100 < if sees { 42 } else { 0 };
        let (at, drift) = if aimed {
            let at = me + Vec3Fp::new(self.between(-90, 90), self.between(0, 60), Fp::ZERO);
            let goal = me + Vec3Fp::up(fp_int(9));
            let way = goal - at;
            (at, Vec3Fp::new(way.x / time, way.y / time, Fp::ZERO))
        } else if roll(&mut self.dice) % 100 < 55 {
            // Down the avenue, at the height of a mech or a little over it.
            let at = Vec3Fp::new(self.between(-46, 46), self.between(8, 80), Fp::ZERO);
            (at, Vec3Fp::ZERO)
        } else {
            // Over the roofs.
            let at = Vec3Fp::new(me.x + self.between(-260, 260), self.between(110, 380), Fp::ZERO);
            (at, Vec3Fp::up(self.between(-6, 3)))
        };
        let (mut at, near) = (Vec3Fp { z: from, ..at }, fp_int(ROOM));
        if !aimed && (at.x - me.x).abs() < near && (at.y - me.y - fp_int(10)).abs() < near + fp_int(8) {
            at.y += near * 2;
        }
        let until = if aimed { me.z - fp_int(60) } else { fp_int(-330) };
        self.add(kind, at, Vec3Fp::new(drift.x, drift.y, -speed), drift, until);
    }
}

/// Whether something that doesn't move stands where the wind comes from.
fn sheltered(arena: &Arena, props: &[PropState], middle: Vec3Fp, wind: Vec3Fp) -> bool {
    let up_the_wind = Vec3Fp::ZERO.with_flat(-wind.flat().normalized().scaled(SHELTER));
    arena.first_touch_nearby(props, middle, up_the_wind).is_some()
}

/// `now` on its way to `wants`, by no more than `step`.
fn follow(now: Vec3Fp, wants: Vec3Fp, step: Fp) -> Vec3Fp {
    let change = wants - now;
    if change.length() <= step { wants } else { now + change.normalized().scaled(step) }
}

impl World {
    pub fn gale(&self) -> Option<&Gale> {
        self.mission.as_ref()?.gale.as_ref()
    }

    /// Seconds that the player still has to get back in, if they are out in space.
    pub fn air_left(&self) -> Option<Fp> {
        let gale = self.gale().filter(|gale| gale.outside > 0)?;
        Some((self.tuning.air_out - Fp::from_num(gale.outside) / 60).max(Fp::ZERO))
    }

    /// What stands for a while and whether it does now: the first of the arena's props.
    pub fn parts(&self) -> impl Iterator<Item = (Piece, bool)> {
        let there = self.gale().is_some();
        parts().take_while(move |_| there).zip(&self.props).map(|((part, _), state)| (part, !state.broken))
    }

    /// Lets the air blow for a tick.
    pub(crate) fn blow_out(&mut self) {
        let Some(mut mission) = self.mission.take() else { return };
        let Some(mut gale) = mission.gale.take() else {
            self.mission = Some(mission);
            return;
        };
        self.let_the_tower_go(&mut mission, &mut gale);
        self.stand_or_go(&mut mission, &mut gale);
        self.lash_out(&mission, &mut gale);
        self.freshen(&mission, &mut gale);
        self.carry_wrecks(&mut gale);
        self.lose_who_is_out(&mission, &mut gale);
        self.give_up(&mission);
        mission.gale = Some(gale);
        self.mission = Some(mission);
    }

    /// Ticks since it was won.
    fn won_for(&self, mission: &Mission) -> Option<u32> {
        (mission.outcome == Some(Outcome::Won)).then(|| self.tick.saturating_sub(mission.ended))
    }

    /// The wall, the doors, the crowbar and the tops of buildings: which of them stand.
    fn stand_or_go(&mut self, mission: &mut Mission, gale: &mut Gale) {
        let tick = self.tick;
        let gone = |kind| mission.fixtures.iter().filter(|fixture| fixture.kind == kind && !fixture.standing()).count();
        let shut = self.won_for(mission).is_some_and(|ago| ago >= SHUTS);
        let last = GAPS.len() - 1;
        let struck = match gale.tower.course {
            Course::Struck(since) => tick - since,
            Course::Gone => u32::MAX,
            _ => 0,
        };
        let closer = CLOSES.iter().filter(|wait| struck >= **wait).count();
        let doors = if shut { last } else { (gone(FixtureKind::Anchor) + closer).min(last - 1) };
        // Its guns come with it.
        mission.fixtures.iter_mut().filter(|fixture| fixture.kind.is_gun()).for_each(|gun| gun.shut = tick < WALL_BREAKS);
        if doors != gale.doors {
            gale.doors = doors;
            self.tell(0, EventKind::DoorsClose { place: doors });
        }
        if tick == WALL_BREAKS {
            self.tell(0, EventKind::WallBroke);
            self.burst_in(gale);
            self.throw_back();
        }
        let open = tick >= WALL_BREAKS;
        for (index, (part, solid)) in parts().enumerate() {
            let stands = match part {
                Piece::Plug => !open,
                Piece::Door(place) => place == doors,
                Piece::Crowbar => open && struck < PUSHES,
                Piece::Top(TOWER_TOP) => gale.tower.course == Course::Stands,
                Piece::Top(top) => {
                    let (goal, wait) = TEARS[top];
                    let due = mission.goal > goal || mission.goal == goal && tick.saturating_sub(mission.since) >= wait;
                    if due && !self.props[index].broken && mission.outcome.is_none() {
                        let wreck = gale.add(WreckKind::Top(top), solid.middle(), Vec3Fp::ZERO, Vec3Fp::ZERO, fp_int(2_000));
                        (wreck.tilt, wreck.yaw) = (0, 0);
                        // It leans the way the wind goes.
                        wreck.spin.0 = -wreck.spin.0.abs() - 14;
                        let id = wreck.id;
                        self.tell(0, EventKind::TornOff { top, id });
                        self.props[index].broken = true;
                    }
                    continue;
                }
            };
            self.props[index].broken = !stands;
        }
    }

    /// Drops the tower once its time has come, and moves it. What it strikes gives way.
    fn let_the_tower_go(&mut self, mission: &mut Mission, gale: &mut Gale) {
        let rides = mission.goal().is_some_and(|goal| goal.objective == Objective::Breach(Stretch::Ride));
        if rides && gale.tower.course == Course::Stands {
            gale.tower.course = Course::Falls(self.tick);
            self.tell(0, EventKind::TowerFalls);
        }
        // Once beaten after that, the rival doesn't come again.
        if gale.tower.course != Course::Stands
            && let Some(rival) = self.mechs.get_mut(1).filter(|rival| !rival.alive() && rival.down_ticks < 300)
        {
            rival.down_ticks = 300;
        }
        if self.sail(&mut gale.tower) {
            self.tell(0, EventKind::TowerStrikes { at: gale.tower.frame.at });
            let first = self.first_fixture();
            for (index, fixture) in mission.fixtures.iter_mut().enumerate() {
                if fixture.standing() {
                    fixture.armor = Fp::ZERO;
                    self.events.push(crate::Event { mech: first + index, kind: EventKind::Destroyed { by: 0 } });
                }
            }
        }
    }

    /// Whether a stretch of the mission is behind the player.
    pub(crate) fn is_past(&self, stretch: Stretch) -> bool {
        let Some((mission, gale)) = self.mission.as_ref().and_then(|mission| Some((mission, mission.gale.as_ref()?))) else {
            return false;
        };
        match stretch {
            Stretch::Quiet => self.tick >= WALL_BREAKS,
            Stretch::Face => {
                let since = self.tick.saturating_sub(mission.since);
                let half = self.mechs.get(1).is_none_or(|rival| {
                    let came = rival.down_ticks == 0;
                    (came || since > 600) && rival.armor * 2 <= self.tuning_of(1).armor_max
                });
                half && since > 60 || since > FACED
            }
            Stretch::Ride => matches!(gale.tower.course, Course::Struck(_) | Course::Gone),
            Stretch::Back => {
                let closed = match gale.tower.course {
                    Course::Struck(since) => self.tick - since > CLOSES[1] + 20,
                    course => course == Course::Gone,
                };
                closed && self.mechs[0].position.z >= fp_int(INSIDE)
            }
        }
    }

    /// How far it still is until it is, in metres.
    pub(crate) fn way_past(&self, stretch: Stretch) -> Option<Fp> {
        match stretch {
            Stretch::Quiet | Stretch::Face => None,
            Stretch::Ride => self.tower().filter(|tower| tower.floats()).map(Tower::left_to_go),
            Stretch::Back => Some((fp_int(INSIDE) - self.mechs[0].position.z).max(Fp::ZERO)),
        }
    }

    /// What is left of a hit in here, and the armor that it can't go below. The rival doesn't fall before the tower does.
    pub(crate) fn in_the_breach(&self, victim: usize, damage: Fp) -> Option<(Fp, Fp)> {
        let gale = self.gale()?;
        // What is meant to end it does.
        if damage > ENDS {
            return Some((damage, Fp::ZERO));
        }
        if victim == 0 {
            return Some((mul(damage, self.tuning.breach_player / 100), Fp::ZERO));
        }
        let spared = if gale.tower.course == Course::Stands { self.tuning_of(victim).armor_max * 2 / 5 } else { Fp::ZERO };
        Some((mul(damage, self.tuning.breach_rival / 100), spared.min(self.mechs[victim].armor)))
    }

    /// A cable that was cut whips across the street, and takes along whoever stands there.
    fn lash_out(&mut self, mission: &Mission, gale: &mut Gale) {
        /// How long the end of it is that does harm, and how thick.
        const END: Fp = fp_int(70);
        const THICK: Fp = fp_int(6);
        let anchors = mission.fixtures.iter().filter(|fixture| fixture.kind == FixtureKind::Anchor);
        for (anchor, fixture) in anchors.enumerate() {
            if !fixture.standing() && gale.cut >> anchor & 1 == 0 {
                gale.cut |= 1 << anchor;
                gale.lashes.push(Lash { anchor, foot: fixture.position, age: 0, struck: 0 });
            }
        }
        for lash in &mut gale.lashes {
            let before = lash.now()[1];
            lash.age += 1;
            let [from, end] = lash.now();
            let rest = (from - end).normalized().scaled(END);
            for index in 0..self.first_fixture().min(64) {
                let unit = self.unit(index);
                let touches = crate::combat::touch(end - unit.position, rest, unit.size, THICK).is_some();
                if !unit.alive || lash.struck >> index & 1 == 1 || !touches {
                    continue;
                }
                lash.struck |= 1 << index;
                let damage = if self.is_mech(index) { self.tuning.lash_damage } else { fp_int(30_000) };
                self.tell(index, EventKind::Slammed { damage, at: unit.middle() });
                let way = (end - before).flat().normalized();
                self.hurt(index, index, damage, self.tuning.gun_impact, way.scaled(fp_int(55)));
            }
            for index in 0..self.props.len() {
                let solid = self.arena.props()[index].solid;
                let near = (solid.middle() - end).flat();
                let near = near.x.abs().max(near.z.abs()) < 90;
                let breaks = near && !self.props[index].broken && !self.arena.props()[index].kind.holds();
                if breaks && solid.first_touch(end, rest).is_some() {
                    self.break_prop(index, (end - before).scaled(fp_int(20)), 0);
                }
            }
        }
        gale.lashes.retain(|lash| lash.age < LASHES);
    }

    /// Pieces of the wall fly in, before the air takes them back out.
    fn burst_in(&mut self, gale: &mut Gale) {
        let me = self.mechs[0].position;
        for piece in 0..12 {
            let x = gale.between(-200, 200);
            let (x, y) = (if (x - me.x).abs() < 40 { x + fp_int(90) } else { x }, gale.between(20, 330));
            let at = Vec3Fp::new(x, y, fp_int(WALL + 30));
            let velocity = Vec3Fp::new(x / 3, gale.between(-10, 40), gale.between(130, 290));
            let kind = if piece % 4 == 3 { WreckKind::Crate } else { WreckKind::Slab };
            gale.add(kind, at, velocity, Vec3Fp::ZERO, fp_int(2_000));
        }
    }

    /// Whoever stands where the machine comes in goes ahead of it. Otherwise they would be in the middle of it, as it is there from one
    /// tick to the next.
    fn throw_back(&mut self) {
        /// How fast, in m/s.
        const FAST: Fp = fp_int(90);
        let size = Size::MECH;
        for mech in &mut self.mechs {
            // From the wall inward, so that its nose finds whom the rest of it has pushed there.
            for (_, solid) in PIECES.iter().filter(|(piece, _)| *piece == Piece::Crowbar) {
                let (feet, head) = (mech.position.y, mech.position.y + size.height);
                let level = feet < solid.max.y && head > solid.min.y;
                let front = solid.max.z + size.radius;
                let deep = mech.position.z < front && mech.position.z > solid.min.z - size.radius;
                if level && deep && (mech.position.x - solid.middle().x).abs() < (solid.max.x - solid.min.x) / 2 + size.radius {
                    mech.position.z = front;
                    mech.velocity.z = mech.velocity.z.max(FAST);
                }
            }
        }
    }

    /// How hard it blows, and what it brings.
    fn freshen(&mut self, mission: &Mission, gale: &mut Gale) {
        let tuning = self.tuning;
        if self.tick < WALL_BREAKS {
            return;
        }
        if gale.doors == GAPS.len() - 1 {
            gale.strength = approach(gale.strength, Fp::ZERO, Fp::lit("0.05"));
            return;
        }
        let mut wants = STRENGTH[mission.goal.min(STRENGTH.len() - 1)];
        let gust = matches!(Gale::gust(self.tick), Blow::Erupts(_));
        if gust {
            wants += mul(wants, tuning.gust_adds / 100);
        }
        // It takes a moment until all of it is on its way, and then it wants out at once.
        let since = self.tick - WALL_BREAKS;
        wants += (Fp::lit("1.1") - Fp::from_num(since.saturating_sub(GATHERS)) / 300).max(Fp::ZERO);
        gale.strength = approach(gale.strength, wants, if since < GATHERS { Fp::lit("0.004") } else { Fp::lit("0.02") });
        if gust && matches!(Gale::gust(self.tick.saturating_sub(1)), Blow::Rumbles(_)) {
            self.tear_crates(gale);
        }
        gale.wait = gale.wait.saturating_sub(1);
        if gale.wait == 0 && since > 60 {
            let gap = ticks(tuning.wreck_gap).max(1);
            gale.wait = if gust { gap / 2 } else { gap } + roll(&mut gale.dice) % gap;
            let me = &self.mechs[0];
            gale.bring(&tuning, me.position, me.aim_yaw);
        }
    }

    /// A gust takes some of the containers that stand about.
    fn tear_crates(&mut self, gale: &mut Gale) {
        let me = self.mechs[0].position;
        let far = |index: usize| (self.arena.props()[index].solid.middle() - me).length();
        let whole = |index: &usize| self.arena.props()[*index].kind == PropKind::Cargo && !self.props[*index].broken;
        let mut near: Vec<usize> = (0..self.props.len()).filter(whole).filter(|index| far(*index) < 420).collect();
        // Those that carry nothing else, and nobody is about to be thrown the one they stand behind.
        near.retain(|&index| {
            let solid = self.arena.props()[index].solid;
            let above = |(other, state): (&crate::props::Prop, &PropState)| {
                !state.broken && other.solid.min.y == solid.max.y && other.solid.overlaps_from_above(&solid)
            };
            !self.arena.props().iter().zip(&self.props).any(above)
        });
        for index in near.into_iter().take(7) {
            let at = self.arena.props()[index].solid.middle();
            self.props[index].broken = true;
            let up = gale.between(12, 34);
            let out = Vec3Fp::new(Fp::ZERO, up, Fp::ZERO);
            let id = gale.add(WreckKind::Crate, at + Vec3Fp::up(Fp::ONE), out, out, at.z - fp_int(70)).id;
            self.tell(0, EventKind::TornLoose { prop: index, id });
        }
    }

    fn carry_wrecks(&mut self, gale: &mut Gale) {
        /// Where they are lost from sight, out in space.
        const LOST: Fp = fp_int(-2_600);
        /// And how fast they fall once the air is still.
        const FALLS: Fp = fp_int(42);
        gale.spared = gale.spared.saturating_sub(1);
        let mut wrecks = std::mem::take(&mut gale.wrecks);
        let still = gale.strength == 0;
        wrecks.retain_mut(|wreck| {
            wreck.age = wreck.age.saturating_add(1);
            if wreck.rests {
                return true;
            }
            let (radius, _) = wreck.kind.reach();
            let inside = wreck.at.z > fp_int(WALL);
            if still && inside {
                wreck.velocity = wreck.velocity.scaled(Fp::lit("0.985"));
                wreck.velocity.y -= per_tick(FALLS);
            } else if inside {
                let (fast, soon) = wreck.kind.sails();
                let flow = gale.flow(&self.tuning, wreck.at).scaled(fast);
                let wants = if wreck.at.z > wreck.until { Vec3Fp { z: flow.z, ..wreck.drift } } else { flow };
                wreck.velocity = follow(wreck.velocity, wants, per_tick(soon));
            }
            wreck.tilt = wreck.tilt.wrapping_add(wreck.spin.0 as u16);
            wreck.yaw = wreck.yaw.wrapping_add(wreck.spin.1 as u16);
            let way = wreck.velocity.per_tick();
            if inside && !matches!(wreck.kind, WreckKind::Top(_)) {
                match self.arena.first_touch_nearby(&self.props, wreck.at, way) {
                    Some((_, prop)) if prop.is_none_or(|prop| self.arena.props()[prop].kind.holds()) => {
                        self.tell(0, EventKind::WreckBroke { id: wreck.id, kind: wreck.kind, at: wreck.at, way: wreck.velocity });
                        return false;
                    }
                    Some((_, Some(prop))) => self.break_prop(prop, wreck.velocity, 0),
                    _ => {}
                }
            }
            wreck.at = wreck.at + way;
            if inside && wreck.at.y < radius {
                wreck.at.y = radius;
                wreck.velocity.y = Fp::ZERO;
                wreck.drift.y = wreck.drift.y.abs();
                wreck.rests = still;
                if still {
                    self.tell(0, EventKind::WreckFell { id: wreck.id, kind: wreck.kind, at: wreck.at });
                }
            }
            wreck.at.z > LOST && !self.strikes(wreck, &mut gale.spared)
        });
        gale.wrecks.append(&mut wrecks);
    }

    /// Lets a wreck strike whoever is in its way, and says whether that was the end of it.
    fn strikes(&mut self, wreck: &mut Wreck, spared: &mut u16) -> bool {
        /// As slow as this, relative to them, it only shoves them.
        const HARD: Fp = fp_int(35);
        for index in 0..self.first_fixture().min(64) {
            let unit = self.unit(index);
            if !unit.alive || wreck.struck >> index & 1 == 1 || index == 0 && *spared > 0 || !wreck.meets(&unit) {
                continue;
            }
            wreck.struck |= 1 << index;
            let comes = wreck.velocity - unit.velocity;
            if comes.length_squared() < wide_mul(HARD, HARD) {
                continue;
            }
            let damage = mul(wreck.kind.damage(), self.tuning.wreck_damage / 100);
            if index == 0 {
                *spared = 40;
            }
            if self.is_mech(index) {
                self.mechs[index].burn_ticks = 0;
            }
            self.tell(index, EventKind::Slammed { damage, at: wreck.at });
            // Not into the hole and out of it: it is thrown half as fast as what struck it.
            self.hurt(index, index, damage, self.tuning.gun_impact * 2, wreck.velocity.flat().scaled(Fp::lit("0.5")));
            if wreck.kind.is_small() {
                self.tell(0, EventKind::WreckBroke { id: wreck.id, kind: wreck.kind, at: wreck.at, way: wreck.velocity });
                return true;
            }
        }
        false
    }

    /// Once it is won there is nothing left to fight for, and whoever came with the machine goes with it, one after another.
    fn give_up(&mut self, mission: &Mission) {
        let Some(ago) = self.won_for(mission) else { return };
        for unit in 1..self.first_fixture() {
            if ago == SHUTS / 2 + unit as u32 * 9 && self.unit(unit).alive {
                self.hurt(unit, unit, fp_int(30_000), Fp::ZERO, Vec2Fp::ZERO);
            }
        }
    }

    /// Whether the doors are closing for good. What still flies about can't spoil it.
    pub(crate) fn has_shut_them(&self) -> bool {
        self.mission.as_ref().is_some_and(|mission| mission.gale.is_some() && mission.outcome == Some(Outcome::Won))
    }

    /// Where whoever is to be at `to` comes from: in through the hole, on whichever side of the machine nothing is in the way.
    pub(crate) fn through_the_hole(&self, to: Vec3Fp) -> Option<Vec3Fp> {
        self.gale().filter(|_| self.tick > WALL_BREAKS)?;
        let mut sides = [-540, -150, 150, 540].map(|x| Vec3Fp::ints(x, 190, WALL - 900));
        sides.sort_by_key(|from| (from.x - to.x).abs());
        // Wide of what they pass by a little more than they are.
        let clear = |from: &Vec3Fp| {
            [-12, 12].into_iter().all(|wide| {
                let off = Vec3Fp::new(fp_int(wide), fp_int(10), Fp::ZERO);
                self.first_touch(to + off, *from - to).is_none()
            })
        };
        sides.into_iter().find(clear)
    }

    /// Whoever is blown out into space is gone. The player has a few seconds to come back in.
    fn lose_who_is_out(&mut self, mission: &Mission, gale: &mut Gale) {
        for index in 0..self.first_fixture() {
            let unit = self.unit(index);
            if !unit.alive {
                gale.carried[index] = Vec3Fp::ZERO;
                continue;
            }
            // Between the wall's faces there is no air either, only doors that may be in the way back.
            let out = unit.position.z < fp_int(WALL) || unit.position.y < fp_int(-30);
            if index == 0 {
                gale.outside = if out && mission.outcome.is_none() { gale.outside + 1 } else { 0 };
                if gale.outside >= ticks(self.tuning.air_out) {
                    self.hurt(0, 0, fp_int(30_000), Fp::ZERO, Vec2Fp::ZERO);
                }
            } else if !self.arrives(index) && (unit.position.z < GONE || unit.position.y < fp_int(-120)) {
                self.hurt(index, index, fp_int(30_000), Fp::ZERO, Vec2Fp::ZERO);
            }
        }
    }

    /// The first wreck that a line passes, and how far along it.
    pub(crate) fn wreck_on(&self, from: Vec3Fp, line: Vec3Fp, wide: Fp) -> Option<(Fp, usize)> {
        let wrecks = &self.gale()?.wrecks;
        let (long, way) = (line.length().max(Fp::DELTA), line.normalized());
        let touches = wrecks.iter().enumerate().filter_map(|(index, wreck)| {
            let (radius, half) = wreck.kind.reach();
            let (off, far) = (wreck.at - from, radius + half + wide + long);
            if off.x.abs().max(off.y.abs()).max(off.z.abs()) > far {
                return None;
            }
            let shares = wreck.balls().filter_map(|(at, radius)| {
                let gap = at - from;
                let along = gap.dot(way).clamp(Fp::ZERO, long);
                let reach = radius + wide;
                let off = gap - way.scaled(along);
                (off.length_squared() < wide_mul(reach, reach)).then(|| along / long)
            });
            shares.min().map(|share| (share, index))
        });
        touches.min()
    }

    /// Damages a wreck, and says whether it broke up.
    pub(crate) fn hurt_wreck(&mut self, index: usize, damage: Fp, by: usize) -> bool {
        let Some(gale) = self.mission.as_mut().and_then(|mission| mission.gale.as_mut()) else { return false };
        let wreck = &mut gale.wrecks[index];
        wreck.armor = (wreck.armor - damage).max(Fp::ZERO);
        if wreck.armor > 0 {
            return false;
        }
        let Wreck { id, kind, at, velocity, .. } = gale.wrecks.remove(index);
        self.tell(by, EventKind::WreckBroke { id, kind, at, way: velocity });
        true
    }

    /// How far the air takes something that is in flight in this tick. Only what flies slowly is light enough.
    pub(crate) fn wind_on(&self, weapon: Weapon, at: Vec3Fp) -> Vec3Fp {
        let light = matches!(weapon, Weapon::Missile | Weapon::Rocket | Weapon::Bomblet);
        let gale = self.gale().filter(|gale| light && gale.strength > 0);
        gale.map_or(Vec3Fp::ZERO, |gale| gale.flow(&self.tuning, at).per_tick())
    }

    /// Whether a wreck is about to be in the way of a line, for whoever looks where they go.
    pub(crate) fn wreck_ahead(&self, from: Vec3Fp, velocity: Vec3Fp, room: Fp) -> bool {
        let Some(gale) = self.gale() else { return false };
        gale.wrecks.iter().any(|wreck| {
            [Fp::lit("0.25"), Fp::lit("0.5"), Fp::lit("0.8"), Fp::lit("1.2")].iter().any(|&when| {
                let off = wreck.at + wreck.velocity.scaled(when) - from - velocity.scaled(when);
                let (radius, half) = wreck.kind.reach();
                let reach = radius + half / 2 + room;
                off.x.abs().max(off.y.abs()).max(off.z.abs()) < reach
            })
        })
    }
}
