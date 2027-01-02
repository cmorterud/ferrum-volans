//! A fortress that walks: how it goes along on its spars, what each step does to the ground, how it goes down when
//! enough of them are gone, and how it tries to shake off whoever stands on it.
//!
//! Its hull is one frame that is never far from level. Everything on the hull is worked out in that frame, with
//! blocks that are square to it, so that a mech on its deck is on a deck like any other. The spars lean
//! much further, and are met as the wrecks of [`Hulk`] are.
//!
//! A spar goes through the hull. While it stands, the hull goes on past it. Then it is drawn up through its
//! collar, carried ahead, and driven into the ground again.

use crate::arena::{Solid, Touch};
use crate::fixtures::{Fixture, FixtureKind};
use crate::hulks::Hulk;
use crate::math::{Fp, Vec2Fp, Vec3Fp, approach, cos_sin, fp_int, mul, per_tick, ticks, wide_mul};
use crate::maw::Maw;
use crate::mech::{self, Buttons, Input};
use crate::mission::{Mission, Objective};
use crate::places::outskirts::{self, ALONG, ANKLE, COLLAR, FURNACE, GATE, HALL, HATCH, HULL, PLATE, SPAR};
use crate::storm::steer;
use crate::units::Size;
use crate::world::{Checksum, EventKind, World};

/// How many spars it has: three on the left from the bow to the stern, and then three on the right.
pub const SPARS: usize = 6;
/// How high its main deck is over the ground while it walks, and once it is down.
const STANDS: Fp = fp_int(330);
const KNEELS: Fp = fp_int(158);
/// How far to the side a spar is planted, then and then.
const WIDE: [Fp; 2] = [fp_int(174), fp_int(156)];
/// Ticks from one step of a spar to its next, and how many of them it is in the air for.
const ROUND: u32 = 840;
const SWING: u16 = 170;
/// How high it is lifted.
const LIFT: Fp = fp_int(86);
/// The furthest that a step still crushes what is under it, from the middle of its shoe.
const CRUSHES: Fp = fp_int(40);
/// How fast the ring of dust and broken ground goes out from a step, how thick it is and how high.
const RING_SPEED: Fp = fp_int(105);
const RING_THICK: Fp = fp_int(5);
const RING_HIGH: Fp = fp_int(7);
/// Ticks that it groans for before it goes down.
const GROANS: u16 = 110;
/// Ticks from one heave to the next, and how long each is seen coming.
const HEAVES: u16 = 500;
pub const WARNS: u16 = 84;
/// How far from its middle a mech has to be when it goes up.
const CLEAR: Fp = fp_int(900);
/// The wall of fire at the front of its last blast: the tick it comes out in, how far out that is, how far it gets in each
/// tick, and how far in all.
const FRONT: (u32, Fp, Fp, Fp) = (150, fp_int(420), fp_int(9), fp_int(2_600));
/// How fast that takes a mech along, and for how many ticks.
const SWEPT: (Fp, u32) = (fp_int(120), 40);
/// How far out it still breaks what stands there.
const RAZED: Fp = fp_int(1_050);
/// How high over the ground somebody waits for it, and what share of their speed they keep from one tick to the next.
const WATCHES: Fp = fp_int(74);
const BRAKES: Fp = Fp::lit("0.962");
/// How high over the floor of the hall the sheets of fire from its furnace are, from and to: the low ones to jump over,
/// and then the high ones to stay under. And half their width.
const SHEETS: [[i32; 2]; 2] = [[0, 12], [23, 100]];
const SPOKE_RADIUS: Fp = fp_int(4);
/// Ticks that these burn for, and that they rest, and how long of that they are seen coming.
const SPOKES_BURN: u16 = 270;
const SPOKES_REST: u16 = 360;
const SPOKES_WARN: u16 = 70;
/// The goals of its mission: its legs, its locks, who guards its hatch, the way in, its furnace and the way out.
const LOCKS: usize = 1;
const WAY_IN: usize = 3;
const HEART: usize = 4;
const WAY_OUT: usize = 5;
/// How far from the furnace's middle the plates round it are, at most.
const CAGE: Fp = fp_int(52);

/// Where something is and how it is turned.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    pub at: Vec3Fp,
    /// The way its own x, y and z go in the world.
    pub axes: [Vec3Fp; 3],
}

impl Frame {
    /// Upright along `up`, with its x along the world's as nearly as that lets it.
    fn new(at: Vec3Fp, up: Vec3Fp) -> Self {
        let y = up.normalized();
        let x = (Vec3Fp::ints(1, 0, 0) - y.scaled(y.x)).normalized();
        Self { at, axes: [x, y, across_z(x, y)] }
    }

    /// A place in the world, as it is seen from here.
    pub fn own(&self, place: Vec3Fp) -> Vec3Fp {
        self.own_way(place - self.at)
    }

    pub fn own_way(&self, way: Vec3Fp) -> Vec3Fp {
        let [x, y, z] = self.axes.map(|axis| axis.dot(way));
        Vec3Fp::new(x, y, z)
    }

    /// A place seen from here, in the world.
    pub fn place(&self, own: Vec3Fp) -> Vec3Fp {
        self.at + self.way(own)
    }

    pub fn way(&self, own: Vec3Fp) -> Vec3Fp {
        let [x, y, z] = self.axes;
        x.scaled(own.x) + y.scaled(own.y) + z.scaled(own.z)
    }
}

/// Blocks that move as one, for a body that moves among them.
pub(crate) struct Deck<'a> {
    pub frame: Frame,
    pub solids: &'a [Solid],
    /// Whatever is under this height on it, by its own measure, is under the whole of it. Nothing there is pushed
    /// out at its sides when it comes down.
    pub under: Fp,
}

/// One of the spars it walks on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spar {
    /// The middle of its shoe.
    pub foot: Vec3Fp,
    /// Where it was lifted from and where it comes down.
    pub from: Vec3Fp,
    pub to: Vec3Fp,
    /// Ticks until it comes down. 0 is standing.
    pub swing: u16,
    /// The tick it broke in.
    pub broke: Option<u32>,
    /// Broken, it goes over to its own side: how far it is from upright that way, in degrees, and how fast it falls.
    tip: Fp,
    tips: Fp,
    /// How far it has come down along itself since it broke, and how much it leans along the way for each metre up.
    drop: Fp,
    slant: Fp,
    /// It lies on the ground.
    pub fell: bool,
    /// How it lies there, to stand on: with its x along it, away from its foot on the right side and toward it on the
    /// left.
    lies: Option<(Frame, Vec<Solid>)>,
    /// All of it over its joint, as something solid, and what is under that. The y of each goes along it, up from
    /// the foot.
    pub(crate) body: Hulk,
    pub(crate) shoe: Hulk,
}

impl Spar {
    /// Where all of it over its joint is, seen from where its foot would be, and where its shoe is.
    pub fn frames(&self) -> [Frame; 2] {
        [&self.body, &self.shoe].map(|part| Frame { at: part.middle, axes: part.axes })
    }

    /// Its shoe is on the ground and stays there for now.
    fn is_planted(&self) -> bool {
        self.swing == 0 && self.foot.y == 0
    }

    /// Lines it up from its foot to a place over that.
    fn point_at(&mut self, collar: Vec3Fp) {
        let Frame { axes, .. } = Frame::new(self.foot, collar - self.foot);
        for part in [&mut self.body, &mut self.shoe] {
            (part.middle, part.axes) = (self.foot, axes);
        }
    }

    /// Lets go of the rest of it, which leans in toward the hull now.
    fn snap(&mut self, tick: u32, side: i32) {
        let up = self.body.axes[1];
        self.broke = Some(tick);
        // So near to upright, a slope is as good as its angle.
        self.tip = up.x * side / up.y * DEGREES;
        self.tips = fp_int(6);
        self.slant = up.z / up.y;
    }

    /// Falls on for a tick, and says whether it came down with that.
    fn topple(&mut self, side: i32) -> bool {
        // What was in the air when it broke comes down as well.
        self.foot.y = (self.foot.y - per_tick(fp_int(40))).max(Fp::ZERO);
        self.shoe.middle = self.foot;
        if self.fell {
            return false;
        }
        // A whole turn is 65,536 parts, as many as one degree has bits.
        let turned = |tip: Fp| cos_sin((tip.to_bits() / 360) as u16);
        let (_, sin) = turned(self.tip);
        self.tips += per_tick(mul(sin.max(Fp::lit("0.05")), fp_int(9)));
        self.tip += per_tick(self.tips);
        self.drop = (self.drop + per_tick(fp_int(44))).min(fp_int(outskirts::SHAFT));
        let down = self.tip >= LIES;
        self.tip = self.tip.min(LIES);
        let (cos, sin) = turned(self.tip);
        let up = Vec3Fp::new(sin * side, cos, mul(self.slant, cos)).normalized();
        // Its other axes the way that they can't lose when it lies.
        let z = (Vec3Fp::ints(0, 0, 1) - up.scaled(up.z)).normalized();
        self.body.axes = [across(up, z), up, z];
        // It is as thick as this when it lies.
        self.body.middle = self.foot + Vec3Fp::up(sin * 17) - up.scaled(self.drop);
        self.fell = down;
        if down {
            let x = up.scaled(fp_int(side));
            let y = (Vec3Fp::ints(0, 1, 0) - x.scaled(x.y)).normalized();
            let frame = Frame { at: self.body.middle, axes: [x, y, across_z(x, y)] };
            let laid = |solid: &Solid| {
                let ends = [solid.min.y * side, solid.max.y * side];
                let (min, max) = (
                    Vec3Fp::new(ends[0].min(ends[1]), solid.min.x, solid.min.z),
                    Vec3Fp::new(ends[0].max(ends[1]), solid.max.x, solid.max.z),
                );
                Solid { min, max }
            };
            self.lies = Some((frame, self.body.blocks.iter().map(laid).collect()));
        }
        down
    }
}

const DEGREES: Fp = Fp::lit("57.3");
/// As far over as one goes: its head is thicker than the rest.
const LIES: Fp = fp_int(89);

/// Square to both, the way x is to y and z.
fn across(y: Vec3Fp, z: Vec3Fp) -> Vec3Fp {
    Vec3Fp::new(mul(y.y, z.z) - mul(y.z, z.y), mul(y.z, z.x) - mul(y.x, z.z), mul(y.x, z.y) - mul(y.y, z.x))
}

fn across_z(x: Vec3Fp, y: Vec3Fp) -> Vec3Fp {
    Vec3Fp::new(mul(x.y, y.z) - mul(x.z, y.y), mul(x.z, y.x) - mul(x.x, y.z), mul(x.x, y.y) - mul(x.y, y.x))
}

/// Which side a spar is on.
fn side_of(spar: usize) -> i32 {
    if spar < 3 { -1 } else { 1 }
}

/// What goes out over the ground from a step, or from the whole of it coming down.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Ring {
    pub at: Vec3Fp,
    pub ticks: u16,
    /// It gets this far.
    pub reach: Fp,
    /// Which full mechs it has caught, a bit for each.
    caught: u32,
}

impl Ring {
    pub fn radius(&self) -> Fp {
        per_tick(RING_SPEED) * i32::from(self.ticks)
    }
}

/// How it holds itself.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Gait {
    Walks,
    /// Its spars give way, with so many ticks until they do.
    Groans(u16),
    Falls,
    /// Down on its keel, it drags itself along.
    Drags,
}

/// The way each thing on it moves with it.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Seat {
    Ankle(usize),
    Hull(Vec3Fp),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Giant {
    /// The middle of its main deck.
    pub frame: Frame,
    /// The same one tick ago.
    before: Frame,
    pub gait: Gait,
    /// How far along it is without its swaying, and how fast.
    along: Fp,
    pub speed: Fp,
    /// How high it is, and how fast that changes.
    height: Fp,
    rise: Fp,
    /// How far its top leans over toward +x and +z, as a slope, and how fast that changes.
    lean: Vec2Fp,
    sways: Vec2Fp,
    /// Goes on as long as it walks, and says which spar is next.
    beat: u32,
    pub spars: Vec<Spar>,
    pub rings: Vec<Ring>,
    /// Ticks until it heaves again. For the last [`WARNS`] of them it can be seen coming.
    pub heave: Option<u16>,
    /// Which way the next heave goes: right or left.
    heaves_right: bool,
    /// How far round the plates about its furnace are, and how fast they go: a whole turn is 65,536.
    pub spin: u16,
    pub spins: i32,
    /// How far they have sunk into the floor, from 0 to 1. They do while its fire is out.
    pub sunk: Fp,
    /// Ticks into the round of the fire between those plates, and whether it is the high one's turn.
    pub spokes: u16,
    pub high: bool,
    /// Ticks until each full mech can be burnt by one again.
    burnt: Vec<u16>,
    /// Its main gun.
    pub maw: Maw,
    /// The way into the hall is open, and then the way out.
    pub hatch: bool,
    pub gate: bool,
    /// Ticks until it goes up, once its furnace is broken.
    pub fuse: Option<u16>,
    /// The tick it went up in. There is nothing of it from then on.
    pub blown: Option<u32>,
    /// Which full mechs stand on it, a bit for each.
    riders: u32,
    solids: Vec<Solid>,
    seats: Vec<Seat>,
}

/// The way each of a frame's blocks is under a line: turned by an angle round the furnace.
fn round(at: Vec3Fp, angle: u16) -> Vec3Fp {
    let (cos, sin) = cos_sin(angle);
    Vec3Fp::new(mul(at.x, cos) - mul(at.z, sin), at.y, mul(at.x, sin) + mul(at.z, cos))
}

/// A third of a whole turn.
const THIRD: u16 = 21_845;

impl Giant {
    /// `fixtures` are what is on it, still where they are on the fortress itself.
    pub(crate) fn new(fixtures: &mut [Fixture], mechs: usize) -> Self {
        let along = fp_int(outskirts::FAR);
        let frame = Frame::new(Vec3Fp::new(Fp::ZERO, STANDS, along), Vec3Fp::ints(0, 1, 0));
        let mut ankles = 0;
        let seats = fixtures.iter().map(|fixture| match fixture.kind {
            FixtureKind::Ankle => {
                ankles += 1;
                Seat::Ankle(ankles - 1)
            }
            _ => Seat::Hull(fixture.position),
        });
        let seats = seats.collect();
        let spar = |_| Spar {
            foot: Vec3Fp::ZERO,
            from: Vec3Fp::ZERO,
            to: Vec3Fp::ZERO,
            swing: 0,
            broke: None,
            tip: Fp::ZERO,
            tips: Fp::ZERO,
            drop: Fp::ZERO,
            slant: Fp::ZERO,
            fell: false,
            lies: None,
            body: Hulk::new("spar", &SPAR[2..], Vec3Fp::ZERO, [0; 3]),
            shoe: Hulk::new("shoe", &SPAR[..2], Vec3Fp::ZERO, [0; 3]),
        };
        let mut giant = Self {
            frame,
            before: frame,
            gait: Gait::Walks,
            along,
            speed: fp_int(12),
            height: STANDS,
            rise: Fp::ZERO,
            lean: Vec2Fp::ZERO,
            sways: Vec2Fp::ZERO,
            beat: 0,
            spars: (0..SPARS).map(spar).collect(),
            rings: Vec::new(),
            heave: None,
            heaves_right: true,
            spin: 0,
            spins: 0,
            sunk: Fp::ZERO,
            spokes: 0,
            high: false,
            burnt: vec![0; mechs],
            maw: Maw::default(),
            hatch: false,
            gate: false,
            fuse: None,
            blown: None,
            riders: 0,
            solids: Vec::new(),
            seats,
        };
        giant.build();
        // In the middle of its walk: every spar is where it would have been planted.
        for index in 0..SPARS {
            let since = i32::from(Self::order(index)) * (ROUND as i32 / SPARS as i32);
            let ago = Fp::from_num(since) / 60;
            let at = giant.lands(index) - Vec3Fp::ZERO.with_flat(Vec2Fp::new(Fp::ZERO, mul(giant.speed, ago)));
            (giant.spars[index].foot, giant.spars[index].from, giant.spars[index].to) = (at, at, at);
        }
        giant.beat = ROUND - 90;
        giant.stand_spars();
        giant.carry_all(fixtures);
        giant
    }

    /// Its blocks as they are now.
    fn build(&mut self) {
        self.solids = HULL.to_vec();
        if !self.hatch {
            self.solids.push(HATCH);
        }
        if !self.gate {
            self.solids.push(GATE);
        }
    }

    /// How many turns before a spar's own it is its turn. Never two on one side after each other, nor two
    /// opposite each other.
    fn order(spar: usize) -> u16 {
        [0, 2, 4, 3, 5, 1][spar]
    }

    /// Where the middle of a spar's collar is, in the world.
    fn collar(&self, spar: usize) -> Vec3Fp {
        let side = COLLAR.0 * side_of(spar);
        self.frame.place(Vec3Fp::ints(side, COLLAR.1, ALONG[spar % 3]))
    }

    /// Where a spar would come down if it did now: as far ahead of its collar as it will be behind it when it is
    /// lifted again.
    fn lands(&self, spar: usize) -> Vec3Fp {
        let wide = WIDE[usize::from(self.gait != Gait::Walks)];
        let half = mul(self.speed, Fp::from_num(ROUND - u32::from(SWING)) / 120);
        let x = wide * side_of(spar);
        Vec3Fp::new(x, Fp::ZERO, self.along + fp_int(ALONG[spar % 3]) + half)
    }

    fn whole_spars(&self) -> i32 {
        self.spars.iter().filter(|spar| spar.broke.is_none()).count() as i32
    }

    /// Lines every spar that is whole up from its foot through its collar.
    fn stand_spars(&mut self) {
        for index in 0..SPARS {
            let collar = self.collar(index);
            if self.spars[index].broke.is_none() {
                self.spars[index].point_at(collar);
            }
        }
    }

    /// Puts all that is on it where it is now.
    fn carry_all(&self, fixtures: &mut [Fixture]) {
        for (fixture, seat) in fixtures.iter_mut().zip(&self.seats) {
            let at = match *seat {
                Seat::Ankle(spar) => self.spars[spar].foot + self.spars[spar].body.axes[1].scaled(fp_int(ANKLE)),
                Seat::Hull(at) => self.frame.place(at),
            };
            fixture.velocity = (at - fixture.position).scaled(fp_int(60));
            fixture.position = at;
        }
    }

    /// It is there, and solid.
    pub fn stands(&self) -> bool {
        self.blown.is_none()
    }

    /// Whether it has its bow in the city.
    pub fn arrived(&self) -> bool {
        self.left_to_go() == 0
    }

    /// How far its bow is from the city, in metres.
    pub fn left_to_go(&self) -> Fp {
        (fp_int(outskirts::LINE - 380) - self.along).max(Fp::ZERO)
    }

    /// Whether a mech with its feet here is in the hall.
    pub fn holds(&self, at: Vec3Fp) -> bool {
        let at = self.frame.own(at);
        let (wide, [stern, bow], [floor, roof]) = HALL;
        let within = |at: Fp, least: i32, most: i32| at > least && at < most;
        self.stands() && within(at.x, -wide, wide) && within(at.y, floor - 2, roof - 8) && within(at.z, stern, bow)
    }

    /// How far it still is into the hall for a mech with its feet here, or from there to where the end of the
    /// fortress does no harm.
    pub fn way_in(&self, at: Vec3Fp) -> Fp {
        let hatch = Vec3Fp::new(fp_int(HATCH.middle().x.to_num()), fp_int(HALL.2[1] - 8), HATCH.middle().z);
        if self.holds(at) { Fp::ZERO } else { (self.frame.place(hatch) - at).length().max(Fp::ONE) }
    }

    pub fn way_out(&self, at: Vec3Fp) -> Fp {
        (CLEAR - (at - self.frame.at).length()).max(Fp::ZERO)
    }

    /// Where the way in and the way out are.
    pub fn openings(&self) -> [Vec3Fp; 2] {
        [Vec3Fp::ints(0, 135, -90), Vec3Fp::ints(0, -100, 252)].map(|at| self.frame.place(at))
    }

    /// Whether this full mech stands on it.
    pub fn carries(&self, mech: usize) -> bool {
        self.riders >> mech & 1 == 1
    }

    /// What a body that is anywhere near can stand on: one of its spars that lies there, a shoe that is on the ground, or
    /// its hull.
    pub(crate) fn footing(&self, at: Vec3Fp) -> Option<Deck<'_>> {
        let near = |frame: &Frame, solids: &[Solid]| {
            let own = frame.own(at);
            let (from, to) =
                solids.iter().fold((Fp::MAX, Fp::MIN), |(from, to), solid| (from.min(solid.min.x), to.max(solid.max.x)));
            own.x > from - fp_int(12) && own.x < to + fp_int(12) && own.z.abs() < 44 && own.y.abs() < 64
        };
        let lying = self.spars.iter().filter_map(|spar| spar.lies.as_ref()).find(|(frame, solids)| near(frame, solids));
        let lying = lying.map(|(frame, solids)| Deck { frame: *frame, solids: solids.as_slice(), under: fp_int(-60) });
        let mut shoe = self.spars.iter().filter(|spar| spar.is_planted()).map(|spar| (spar.frames()[1], &spar.shoe.blocks));
        let shoe = shoe.find(|(frame, _)| {
            let own = frame.own(at);
            own.x.abs() < 40 && own.z.abs() < 40 && own.y > -10 && own.y < 34
        });
        let shoe = shoe.map(|(frame, solids)| Deck { frame, solids: solids.as_slice(), under: fp_int(-60) });
        lying.or(shoe).filter(|_| self.stands()).or_else(|| self.deck(at))
    }

    /// The deck for a body that is anywhere near.
    pub(crate) fn deck(&self, at: Vec3Fp) -> Option<Deck<'_>> {
        (self.stands() && self.is_near(at)).then(|| Deck { frame: self.frame, solids: &self.solids, under: fp_int(-118) })
    }

    /// Whether this is on its main deck, or not far over it.
    fn is_over_its_deck(&self, at: Vec3Fp) -> bool {
        let own = self.frame.own(at);
        own.x.abs() < 125 && own.z.abs() < 380 && own.y > -6 && own.y < 80
    }

    /// Everything of it that is solid: the frame of each part, and its blocks as seen from there. For whoever has to look
    /// past it or draw on it.
    pub fn bodies(&self) -> impl Iterator<Item = (Frame, &[Solid])> {
        let parts = self.spars.iter().flat_map(|spar| {
            let [body, shoe] = spar.frames();
            [(body, spar.body.blocks.as_slice()), (shoe, spar.shoe.blocks.as_slice())]
        });
        let all = parts.chain([(self.frame, self.solids.as_slice())]);
        all.filter(|_| self.stands())
    }

    /// Near enough to its hull to go along with it.
    fn is_near(&self, at: Vec3Fp) -> bool {
        let at = self.frame.own(at);
        at.x.abs() < 190 && at.z.abs() < 410 && at.y > -190 && at.y < 170
    }

    /// Before a full mech moves: carries it along with what it stands on, and has its velocity be the one over the
    /// deck. Gives what to put back after that.
    pub(crate) fn carry(&self, mech: usize, at: &mut Vec3Fp, velocity: &mut Vec3Fp) -> Vec3Fp {
        if !self.stands() || !self.is_near(*at) {
            return Vec3Fp::ZERO;
        }
        let flow = Vec3Fp::ZERO.with_flat(Vec2Fp::new(Fp::ZERO, self.speed));
        *at = if self.carries(mech) { self.frame.place(self.before.own(*at)) } else { *at + flow.per_tick() };
        *velocity = *velocity - flow;
        flow
    }

    /// Keeps a body out of the spars, and out of the plates round the furnace.
    pub(crate) fn push_out(&self, size: Size, at: &mut Vec3Fp, velocity: &mut Vec3Fp) {
        if !self.stands() {
            return;
        }
        for spar in &self.spars {
            // On the ground it is footing.
            if !spar.is_planted() {
                spar.shoe.push_out(size, at, velocity);
            }
            // One that goes over would sweep up all that is in its way, and one that lies there is footing.
            if spar.broke.is_none() {
                spar.body.push_out(size, at, velocity);
            }
        }
        // The furnace and its plates are one round thing to whoever runs into them.
        let own = self.frame.own(*at) - FURNACE;
        let reach = CAGE + size.radius;
        let off = own.flat();
        if own.y > -20 && own.y < 95 && off.length_squared() < wide_mul(reach, reach) {
            let out = if off == Vec2Fp::ZERO { Vec2Fp::new(Fp::ONE, Fp::ZERO) } else { off.normalized() };
            *at = *at + self.frame.way(Vec3Fp::ZERO.with_flat(out.scaled(reach - off.length())));
            let out = self.frame.way(Vec3Fp::ZERO.with_flat(out));
            let into = velocity.dot(out);
            if into < 0 {
                *velocity = *velocity - out.scaled(into);
            }
        }
    }

    /// How far along `way` a line from `from` first meets it, as a share of `way`.
    pub fn first_touch(&self, from: Vec3Fp, way: Vec3Fp) -> Option<Fp> {
        /// Nothing of its hull is further from the middle of its deck.
        const REACH: Fp = fp_int(430);
        if !self.stands() {
            return None;
        }
        let spars = self.spars.iter().flat_map(|spar| [&spar.body, &spar.shoe]).filter_map(|part| part.first_touch(from, way));
        let first = spars.min();
        let off = from - self.frame.at;
        let near = |off: Fp, way: Fp| off.min(off + way) < REACH && off.max(off + way) > -REACH;
        if !(near(off.x, way.x) && near(off.y, way.y) && near(off.z, way.z)) {
            return first;
        }
        let (own, way) = (self.frame.own(from), self.frame.own_way(way));
        let hull = self.solids.iter().filter_map(|solid| solid.first_touch(own, way));
        let plates = (0..3).filter_map(|plate| {
            let back = (THIRD * plate).wrapping_add(self.spin).wrapping_neg();
            PLATE.first_touch(round(own - FURNACE + Vec3Fp::up(self.sunk * 90), back), round(way, back))
        });
        hull.chain(plates).chain(first).min()
    }

    /// As it will be once the plates round its furnace have turned this much further.
    pub(crate) fn turned_on(&self, turned: i32) -> Self {
        Self { spin: self.spin.wrapping_add(turned as u16), ..self.clone() }
    }

    /// The ways of the three sheets of fire from its furnace, seen from its deck, and whether they burn. Nothing while
    /// they rest.
    pub fn beams(&self) -> Option<([Vec3Fp; 3], bool)> {
        let burns = self.spokes < SPOKES_BURN;
        let warns = self.spokes >= SPOKES_BURN + SPOKES_REST - SPOKES_WARN;
        let way = |third: u16| round(Vec3Fp::ints(0, 0, 1), (THIRD * third).wrapping_add(THIRD / 2).wrapping_add(self.spin));
        (self.spins != 0 && self.fuse.is_none() && (burns || warns)).then(|| ([way(0), way(1), way(2)], burns))
    }

    /// Where those start, seen from its deck: the lower edge, and how high they are.
    pub fn beams_from(&self) -> (Vec3Fp, Fp) {
        let [low, top] = SHEETS[usize::from(self.high)];
        (FURNACE + Vec3Fp::up(fp_int(low)), fp_int(top - low))
    }

    /// Whether a mech with its feet here is in one of those beams.
    fn in_a_beam(&self, at: Vec3Fp) -> bool {
        let Some((ways, true)) = self.beams() else { return false };
        let (from, high) = self.beams_from();
        let own = self.frame.own(at) - from;
        // From the soles to the head.
        let level = own.y < high && own.y + mech::HEIGHT > 0;
        level
            && self.holds(at)
            && ways.into_iter().any(|way| {
                let along = own.flat().dot(way.flat());
                along > 0 && (own.flat() - way.flat().scaled(along)).length() < SPOKE_RADIUS + mech::RADIUS - Fp::ONE
            })
    }

    /// The spring that brings its height and its lean back to where they belong.
    fn sway(&mut self, height: Fp, lean: Vec2Fp) {
        const PULL: Fp = fp_int(6);
        const DRAG: Fp = Fp::lit("1.7");
        let spring = |off: Fp, speed: Fp| per_tick(mul(off, PULL) - mul(speed, DRAG));
        self.sways =
            self.sways + Vec2Fp::new(spring(lean.x - self.lean.x, self.sways.x), spring(lean.z - self.lean.z, self.sways.z));
        self.lean = self.lean + Vec2Fp::new(per_tick(self.sways.x), per_tick(self.sways.z));
        self.rise += spring(height - self.height, self.rise);
        self.height += per_tick(self.rise);
    }

    /// How far it leans for the spars it has lost: toward where nothing holds it up.
    fn hangs(&self) -> Vec2Fp {
        const EACH: Fp = Fp::lit("0.012");
        if self.gait == Gait::Drags {
            return Vec2Fp::ZERO;
        }
        let gone = self.spars.iter().enumerate().filter(|(_, spar)| spar.broke.is_some());
        gone.fold(Vec2Fp::ZERO, |lean, (index, _)| lean + Vec2Fp::new(EACH * side_of(index), EACH * (1 - (index % 3) as i32) / 2))
    }

    /// Puts what it is of the last tick away, and its frame where it is now.
    fn settle(&mut self) {
        self.before = self.frame;
        let up = Vec3Fp::new(self.lean.x, Fp::ONE, self.lean.z);
        self.frame = Frame::new(Vec3Fp::new(Fp::ZERO, self.height, self.along), up);
        self.stand_spars();
    }

    pub(crate) fn add_to(&self, sum: &mut Checksum) {
        let Self {
            frame,
            before,
            gait,
            along,
            speed,
            height,
            rise,
            lean,
            sways,
            beat,
            spars,
            rings,
            heave,
            heaves_right,
            spin,
            spins,
            sunk,
            spokes,
            high,
            burnt,
            maw,
            hatch,
            gate,
            fuse,
            blown,
            riders,
            // What the hull is made of follows from the two openings, how a spar lies from how it fell, and the seats
            // never change.
            solids: _,
            seats: _,
        } = self;
        for Frame { at, axes } in [frame, before] {
            sum.vec3(*at);
            axes.iter().for_each(|axis| sum.vec3(*axis));
        }
        let gait = match gait {
            Gait::Walks => 0,
            Gait::Groans(ticks) => i64::from(*ticks),
            Gait::Falls => -1,
            Gait::Drags => -2,
        };
        sum.add(gait);
        for value in [*along, *speed, *height, *rise, lean.x, lean.z, sways.x, sways.z] {
            sum.fp(value);
        }
        for Spar { foot, from, to, swing, broke, tip, tips, drop, slant, fell, lies: _, body, shoe: _ } in spars {
            [foot, from, to, &body.middle, &body.axes[1]].into_iter().for_each(|at| sum.vec3(*at));
            [tip, tips, drop, slant].into_iter().for_each(|value| sum.fp(*value));
            sum.add(i64::from(*fell));
            sum.add(i64::from(*swing));
            sum.add(broke.map_or(-1, i64::from));
        }
        for Ring { at, ticks, reach, caught } in rings {
            sum.vec3(*at);
            sum.fp(*reach);
            sum.add(i64::from(*ticks) << 32 | i64::from(*caught));
        }
        for value in [heave, fuse] {
            sum.add(value.map_or(-1, i64::from));
        }
        sum.fp(*sunk);
        for value in [*beat, u32::from(*spin), *spins as u32, u32::from(*spokes), *riders] {
            sum.add(i64::from(value));
        }
        burnt.iter().for_each(|ticks| sum.add(i64::from(*ticks)));
        maw.add_to(sum);
        sum.add(i64::from(*high) << 3 | i64::from(*heaves_right) | i64::from(*hatch) << 1 | i64::from(*gate) << 2);
        sum.add(blown.map_or(-1, i64::from));
    }
}

/// How high a foot is, `left` ticks before it comes down, as a share of the most: up, then held there, and then down
/// ever faster.
fn lifted(left: u16) -> Fp {
    let gone = Fp::from_num(SWING - left) / i32::from(SWING);
    if gone < Fp::lit("0.4") {
        let up = gone * 5 / 2;
        // Slow at both ends.
        mul(mul(up, up), fp_int(3) - up * 2)
    } else if gone < Fp::lit("0.78") {
        Fp::ONE
    } else {
        let down = (gone - Fp::lit("0.78")) * 100 / 22;
        Fp::ONE - mul(down, mul(down, down)).min(Fp::ONE)
    }
}

/// The way out from under the deck of the fortress that walks, for whoever fell off it: up beside it, between two of
/// its spars. Seen from its deck.
pub(crate) fn from_under(here: Vec3Fp) -> Option<Vec3Fp> {
    let between = if here.z < 0 { -85 } else { 85 };
    (here.y < -10 && here.x.abs() < 172 && here.z.abs() < 260)
        .then(|| Vec3Fp::new(here.x.signum() * 182, fp_int(12), fp_int(between)))
}

impl World {
    /// The unit that what the fortress does counts as: the other side's.
    pub(crate) const ITS: usize = 1;

    /// Keeps a bot on the main deck while the hatch is what it is about, and off its feet when the hull heaves: it guards the
    /// hatch, or is after whoever does. `input` is what it wanted to do.
    pub(crate) fn keeps_to_the_deck(&self, me: usize, input: Input) -> Input {
        /// The middle of the deck, and how far from that it is at home.
        const HOME: Vec3Fp = Vec3Fp::ints(0, 14, 128);
        const NEAR: Vec2Fp = Vec2Fp { x: fp_int(96), z: fp_int(106) };
        let with = |input: Input, buttons: Buttons| Input { buttons: input.buttons.with(buttons), ..input };
        let goal = self.mission.as_ref().and_then(|mission| mission.goal());
        let guards = goal.is_some_and(|goal| matches!(goal.objective, Objective::Beat(_)));
        let (Some(giant), true) = (&self.giant, guards) else { return input };
        let mech = &self.mechs[me];
        let own = giant.frame.own(mech.position);
        let to = HOME - own;
        if to.x.abs() < NEAR.x && to.z.abs() < NEAR.z && own.y > -4 {
            if self.side(me) == 1 {
                // Down on it in time, and there they stay, whatever comes.
                let left = giant.heave.unwrap_or(u16::MAX);
                let buttons =
                    if left < WARNS * 2 { input.buttons.without(Buttons::JUMP).without(Buttons::HOVER) } else { input.buttons };
                let buttons = if left < WARNS { buttons.without(Buttons::QUICK_BOOST) } else { buttons };
                return Input { buttons, ..input };
            }
            let heaves = giant.heave.is_some_and(|left| left < 26) && giant.carries(me);
            return if heaves { with(input, Buttons::JUMP) } else { input };
        }
        // Back to it, out from under it first and up its side if it has to.
        let to = from_under(own).map_or(to, |out| out - own);
        let input = Input { buttons: input.buttons.without(Buttons::AFTERBURNER), ..steer(input, to.flat()) };
        // Not before its engines are nearly full again, or the heaviest would never get there.
        let rests = mech.grounded && (mech.energy < self.tuning_of(me).energy_max * 3 / 4 || self.tick.is_multiple_of(4));
        if to.y > 0 && !rests { with(input, Buttons::JUMP) } else { input }
    }

    /// Moves the fortress a tick on, with all that is on it, before anybody else moves.
    pub(crate) fn walk_on(&mut self) {
        let Some(mut giant) = self.giant.take() else { return };
        if !giant.stands() {
            self.giant = Some(giant);
            self.watch_it_go();
            return;
        }
        let mission = self.mission.as_mut().expect("it only walks in a mission");
        let (goal, over) = (mission.goal, mission.outcome.is_some());
        let mut told = Vec::new();
        // The joints that were shot through since.
        let ankles = mission.fixtures.iter().filter(|fixture| fixture.kind == FixtureKind::Ankle);
        for (index, ankle) in ankles.enumerate() {
            let spar = &mut giant.spars[index];
            if !ankle.standing() && spar.broke.is_none() {
                spar.snap(self.tick, side_of(index));
                // It gives way on that side.
                giant.sways = giant.sways
                    + Vec2Fp::new(Fp::from_num(side_of(index) * 9) / 100, Fp::from_num(1 - (index % 3) as i32) * 4 / 100);
                giant.rise -= fp_int(9);
                giant.maw.provoke();
                told.push(EventKind::SparBroke { spar: index });
            }
        }
        if goal >= LOCKS && giant.gait == Gait::Walks {
            giant.gait = Gait::Groans(GROANS);
            told.push(EventKind::Groans);
        }
        giant.hold_on(goal, &mut told);
        if let Some(left) = giant.fuse.as_mut().filter(|_| !over) {
            *left = left.saturating_sub(1);
        }
        let speed = giant.pace(&self.tuning);
        giant.speed = approach(giant.speed, if over { Fp::ZERO } else { speed }, per_tick(fp_int(5)));
        giant.along += per_tick(giant.speed);
        let landed = giant.step_on(&mut told);
        giant.settle();
        giant.run_furnace(mission, &self.tuning);
        giant.carry_all(&mut mission.fixtures);
        // Its joints draw in behind their plates while it fights.
        for ankle in mission.fixtures.iter_mut().filter(|fixture| fixture.kind == FixtureKind::Ankle) {
            ankle.shut = giant.maw.is_out();
        }
        if matches!(giant.gait, Gait::Falls | Gait::Drags) {
            // What hung under it is crushed.
            for (fixture, seat) in mission.fixtures.iter_mut().zip(&giant.seats) {
                if matches!(seat, Seat::Hull(at) if at.y < -130) {
                    fixture.armor = Fp::ZERO;
                }
            }
        }
        for kind in told {
            self.tell(Self::ITS, kind);
        }
        self.mind_the_maw(&mut giant);
        for spar in landed {
            self.come_down(&mut giant, spar);
        }
        for spar in 0..SPARS {
            if giant.spars[spar].broke.is_some() && giant.spars[spar].topple(side_of(spar)) {
                self.come_over(&mut giant, spar);
            }
        }
        if giant.gait == Gait::Drags {
            self.plough(&giant);
        }
        self.giant = Some(giant);
        self.spread_rings();
        self.shake_off();
    }

    /// Under a shoe that has just come down.
    fn come_down(&mut self, giant: &mut Giant, spar: usize) {
        let at = giant.spars[spar].foot;
        self.tell(Self::ITS, EventKind::Footfall { spar, at });
        giant.rings.push(Ring { at, ticks: 0, reach: self.tuning.step_reach, caught: 0 });
        self.crush(|solid| solid.under(at.flat(), CRUSHES) && solid.min.y < 60, at, 45);
        let (damage, impact) = (self.tuning.step_crush, self.tuning.gun_impact * 5);
        for victim in 0..self.first_fixture() {
            let unit = self.unit(victim);
            let off = unit.position - at;
            let room = CRUSHES + unit.size.radius;
            if unit.alive && off.y < 14 && off.flat().length_squared() < wide_mul(room, room) {
                self.tell(victim, EventKind::Blasted { damage, by: Self::ITS });
                self.hurt(victim, Self::ITS, damage, impact, off.flat().normalized().scaled(fp_int(120)));
            }
        }
    }

    /// A spar that broke falls along the ground, from its foot out to its own side.
    fn come_over(&mut self, giant: &mut Giant, spar: usize) {
        /// How far to its sides it crushes.
        const HALF: Fp = fp_int(24);
        let Spar { body, .. } = &giant.spars[spar];
        let end = |along: Fp| Vec3Fp::ZERO.with_flat((body.middle + body.axes[1].scaled(along)).flat());
        let (from, to) = (end(fp_int(outskirts::SHAFT)), end(fp_int(outskirts::LONG)));
        let long = (to - from).flat().length();
        let way = (to - from).flat().normalized();
        // How far off the middle of it a place is.
        let off = |at: Vec3Fp| {
            let along = (at - from).flat().dot(way).clamp(Fp::ZERO, long);
            (at - from).flat() - way.scaled(along)
        };
        self.tell(Self::ITS, EventKind::SparFell { from, to });
        giant.rings.push(Ring { at: to, ticks: 0, reach: self.tuning.step_reach, caught: 0 });
        self.crush(
            |solid| {
                let half = (solid.max.x - solid.min.x).max(solid.max.z - solid.min.z) / 2;
                off(solid.middle()).length() < HALF + half
            },
            from,
            45,
        );
        let (damage, impact) = (self.tuning.step_crush, self.tuning.gun_impact * 5);
        for victim in 0..self.first_fixture() {
            let unit = self.unit(victim);
            let away = off(unit.position);
            if unit.alive && unit.position.y < 34 && away.length() < HALF + unit.size.radius {
                self.tell(victim, EventKind::Blasted { damage, by: Self::ITS });
                self.hurt(victim, Self::ITS, damage, impact, away.normalized().scaled(fp_int(90)));
            }
        }
    }

    /// Breaks whatever is not as strong as its weight, and throws the pieces away from there so fast.
    pub(crate) fn crush(&mut self, on_it: impl Fn(&Solid) -> bool, at: Vec3Fp, throws: i32) {
        for index in 0..self.props.len() {
            let solid = self.arena.props()[index].solid;
            if !self.props[index].broken && on_it(&solid) {
                let out = (solid.middle() - at).flat().normalized().scaled(fp_int(throws));
                self.break_prop(index, Vec3Fp::up(fp_int(12)).with_flat(out), Self::ITS);
            }
        }
    }

    /// Down on its keel, it goes through whatever is in front of it.
    fn plough(&mut self, giant: &Giant) {
        let bow = giant.along;
        let under = |solid: &Solid| {
            solid.min.x < 125 && solid.max.x > -125 && solid.max.z > bow - fp_int(230) && solid.min.z < bow + fp_int(255)
        };
        self.crush(under, giant.frame.at, 45);
    }

    /// The rings that its steps send out over the ground. Whoever is in the air is over them.
    fn spread_rings(&mut self) {
        let Some(mut giant) = self.giant.take() else { return };
        for ring in &mut giant.rings {
            ring.ticks += 1;
            let radius = ring.radius();
            for victim in 0..self.mechs.len() {
                let mech = &self.mechs[victim];
                let off = mech.position - ring.at;
                let near = (off.flat().length() - radius).abs() < RING_THICK && off.y < RING_HIGH;
                if !mech.alive() || self.side(victim) == 1 || ring.caught >> victim & 1 == 1 || !near {
                    continue;
                }
                ring.caught |= 1 << victim;
                let left = Fp::ONE - radius / ring.reach;
                let damage = mul(self.tuning.step_damage, Fp::ONE / 3 + left * 2 / 3);
                self.tell(victim, EventKind::Blasted { damage, by: Self::ITS });
                self.hurt(victim, Self::ITS, damage, self.tuning.gun_impact * 2, off.flat().normalized().scaled(fp_int(45)));
                let mech = &mut self.mechs[victim];
                (mech.velocity.y, mech.grounded) = (fp_int(24), false);
            }
        }
        giant.rings.retain(|ring| ring.radius() < ring.reach);
        self.giant = Some(giant);
    }

    /// Throws off whoever stands on it when it heaves, and burns whoever is in the beams of its furnace.
    fn shake_off(&mut self) {
        let Some(mut giant) = self.giant.take() else { return };
        let heaves = giant.heave == Some(0);
        let right = if giant.heaves_right { Fp::NEG_ONE } else { Fp::ONE };
        if heaves {
            (giant.heave, giant.heaves_right) = (Some(HEAVES), !giant.heaves_right);
        }
        for index in 0..self.mechs.len() {
            giant.burnt[index] = giant.burnt[index].saturating_sub(1);
            let mech = &self.mechs[index];
            if mech.alive() && heaves && self.side(index) == 1 && giant.is_over_its_deck(mech.position) {
                // Whoever holds the hatch won't leave the deck for that, and can't raise a shield or a gun for a while.
                let reels = ticks(self.tuning.heave_reels);
                let mech = &mut self.mechs[index];
                mech.stagger(&self.tuning);
                mech.stagger_ticks = reels;
                self.tell(index, EventKind::Staggered);
            }
            let mech = &self.mechs[index];
            if !mech.alive() || self.side(index) == 1 {
                continue;
            }
            if heaves && giant.carries(index) && !giant.holds(mech.position) {
                let damage = self.tuning.heave_damage;
                self.tell(index, EventKind::ShakenOff);
                self.hurt(index, Self::ITS, damage, self.tuning.gun_impact * 2, Vec2Fp::ZERO);
                let mech = &mut self.mechs[index];
                let flat = mech.velocity.flat() + Vec2Fp::new(right * 95, Fp::ZERO);
                mech.velocity = Vec3Fp::up(fp_int(34)).with_flat(flat);
                (mech.grounded, mech.coasting) = (false, true);
                (mech.burn_ticks, mech.dash_ticks) = (0, 0);
                giant.riders &= !(1 << index);
            }
            let at = self.mechs[index].position;
            if giant.burnt[index] == 0 && giant.in_a_beam(at) {
                giant.burnt[index] = 40;
                let damage = self.tuning.spoke_damage;
                self.tell(index, EventKind::Burned { damage });
                self.scorch(index, damage);
            }
        }
        self.giant = Some(giant);
    }

    /// After a full mech has moved: whether it stands on the fortress now.
    pub(crate) fn note_rider(&mut self, index: usize) {
        let Some(giant) = &mut self.giant else { return };
        let mech = &self.mechs[index];
        let stands = mech.alive()
            && mech.grounded
            && giant.deck(mech.position).is_some_and(|deck| {
                let top = crate::body::deck_top(&deck, mech.position.flat(), mech.position.y + Fp::ONE, mech::RADIUS);
                top.is_some_and(|top| (top - mech.position.y).abs() < Fp::lit("0.5"))
            });
        giant.riders = giant.riders & !(1 << index) | u32::from(stands) << index;
    }

    /// The blast it went up in: its middle, the ticks since then, and how far out its front is.
    pub fn giant_goes(&self) -> Option<(Vec3Fp, u32, Fp)> {
        let giant = self.giant.as_ref()?;
        let ticks = self.tick.saturating_sub(giant.blown?);
        let (begins, least, step, most) = FRONT;
        let out = ticks.checked_sub(begins).map_or(Fp::ZERO, |ticks| least + step * ticks.min(300) as i32);
        Some((giant.frame.at, ticks, out.min(most)))
    }

    /// Whoever got away stops and hangs in the air, and the front of the blast takes them along as it goes by. It breaks
    /// what is left of the town, and does no more harm than that.
    fn watch_it_go(&mut self) {
        let Some((middle, _, out)) = self.giant_goes() else { return };
        if out > 0 && out < RAZED {
            self.crush(|solid| (solid.middle() - middle).flat().length() < out, middle, 130);
        }
        let mech = &mut self.mechs[0];
        if !mech.alive() {
            return;
        }
        let off = mech.middle() - middle;
        // The ticks since it went by.
        let since = if out > 0 { ((out - off.length()) / FRONT.2).to_num::<i32>() } else { -1 };
        (mech.burn_ticks, mech.dash_ticks, mech.coasting) = (0, 0, true);
        if (0..SWEPT.1 as i32).contains(&since) {
            let way = off.flat().normalized().scaled(SWEPT.0 * (SWEPT.1 as i32 - since) / SWEPT.1 as i32);
            mech.velocity = Vec3Fp::up(fp_int(6)).with_flat(way);
        } else {
            let climbs = ((WATCHES - mech.position.y) * 2).clamp(fp_int(-60), fp_int(60));
            mech.velocity = mech.velocity.scaled(BRAKES);
            mech.velocity.y = climbs;
        }
        mech.grounded = false;
        if since == 0 {
            self.tell(0, EventKind::Engulfed);
        }
    }

    /// Lets the fortress go up, and whoever is too near with it.
    pub(crate) fn blow_the_giant(&mut self) {
        let tick = self.tick;
        let Some(giant) = &mut self.giant else { return };
        giant.blown = Some(tick);
        giant.rings.clear();
        let at = giant.frame.at;
        if let Some(mission) = &mut self.mission {
            mission.fixtures.iter_mut().for_each(|fixture| fixture.armor = Fp::ZERO);
        }
        self.tell(Self::ITS, EventKind::GiantBlew { at });
        for victim in 0..self.first_fixture() {
            let unit = self.unit(victim);
            if unit.alive && (unit.position - at).length() < CLEAR - fp_int(100) {
                self.hurt(victim, Self::ITS, fp_int(30_000), Fp::ZERO, Vec2Fp::ZERO);
            }
        }
    }

    /// How far along `way` a line from `from` first meets anything solid, the fortress too, and which prop that is if it
    /// is one.
    pub(crate) fn first_touch(&self, from: Vec3Fp, way: Vec3Fp) -> Option<Touch> {
        self.or_the_giant(self.arena.first_touch(&self.props, from, way), from, way)
    }

    /// The same for a line no longer than a square of the arena's grid, and much faster.
    pub(crate) fn first_touch_nearby(&self, from: Vec3Fp, way: Vec3Fp) -> Option<Touch> {
        self.or_the_giant(self.arena.first_touch_nearby(&self.props, from, way), from, way)
    }

    fn or_the_giant(&self, first: Option<Touch>, from: Vec3Fp, way: Vec3Fp) -> Option<Touch> {
        let giant = self.giant.as_ref().and_then(|giant| giant.first_touch(from, way));
        let stand = self.stand.as_ref().and_then(|stand| stand.first_touch(from, way));
        let tower = self.tower().and_then(|tower| tower.first_touch(from, way));
        let shield = self.whiteout().and_then(|storm| storm.first_touch(from, way));
        let hunter = self.deep().and_then(|deep| deep.hunter.first_touch(from, way));
        first
            .into_iter()
            .chain(giant.into_iter().chain(tower).chain(stand).chain(shield).chain(hunter).map(|share| (share, None)))
            .min()
    }
}

impl Giant {
    /// How fast it wants to go.
    fn pace(&self, tuning: &crate::Tuning) -> Fp {
        let left = self.whole_spars();
        match self.gait {
            Gait::Walks if self.maw.is_out() => Fp::ZERO,
            Gait::Walks => tuning.giant_speed * (left + 2) / (SPARS as i32 + 2),
            Gait::Groans(_) | Gait::Falls => Fp::ZERO,
            Gait::Drags => tuning.giant_drags * left / 3,
        }
    }

    /// Its height and its lean: a walk, a fall or a heave.
    fn hold_on(&mut self, goal: usize, told: &mut Vec<EventKind>) {
        let hangs = self.hangs();
        match self.gait {
            Gait::Walks => {
                let sag = fp_int(5) * (SPARS as i32 - self.whole_spars());
                self.sway(STANDS - sag, hangs);
            }
            Gait::Groans(0) => {
                self.gait = Gait::Falls;
                self.rise = Fp::ZERO;
            }
            Gait::Groans(left) => {
                self.gait = Gait::Groans(left - 1);
                self.sway(STANDS - fp_int(24), hangs + hangs);
            }
            Gait::Falls => {
                self.rise -= per_tick(fp_int(34));
                self.height += per_tick(self.rise);
                // It rights itself on the way.
                self.sways = self.sways.scaled(Fp::lit("0.95"));
                self.lean = self.lean.scaled(Fp::lit("0.985"));
                if self.height <= KNEELS {
                    let speed = -self.rise;
                    (self.height, self.rise) = (KNEELS, speed / 5);
                    self.gait = Gait::Drags;
                    self.heave = Some(HEAVES);
                    let at = Vec3Fp::new(Fp::ZERO, Fp::ZERO, self.along);
                    self.rings.push(Ring { at, ticks: 60, reach: fp_int(420), caught: 0 });
                    told.push(EventKind::GiantDown { at });
                }
            }
            Gait::Drags => {
                self.sway(KNEELS, hangs);
                self.height = self.height.max(KNEELS - fp_int(2));
            }
        }
        // Only while there is somebody to shake off, and not once it is dying.
        if !(LOCKS..=WAY_IN).contains(&goal) {
            self.heave = None;
        }
        if let Some(left) = &mut self.heave {
            *left = left.saturating_sub(1);
            let right = if self.heaves_right { Fp::NEG_ONE } else { Fp::ONE };
            if *left == WARNS {
                told.push(EventKind::HeaveComes);
            }
            if *left < WARNS && *left > 0 {
                // It winds up the other way first.
                self.sways.x -= per_tick(right * 4 / 100);
            }
            if *left == 0 {
                self.sways.x += right * 42 / 100;
                self.rise += fp_int(16);
                told.push(EventKind::Heaves);
            }
        }
        if goal >= WAY_IN && !self.hatch {
            self.hatch = true;
            self.build();
        }
        if goal >= WAY_OUT && !self.gate {
            self.gate = true;
            self.build();
        }
    }

    /// Moves the spars on, and says which came down.
    fn step_on(&mut self, told: &mut Vec<EventKind>) -> Vec<usize> {
        let mut landed = Vec::new();
        let walks = matches!(self.gait, Gait::Walks | Gait::Drags) && self.speed > 0;
        if walks {
            self.beat += 1;
        }
        for index in 0..SPARS {
            let turn = ROUND / SPARS as u32 * (SPARS as u32 - u32::from(Self::order(index)));
            let lands = self.lands(index);
            let ahead = mul(self.speed, Fp::from_num(SWING) / 60);
            let spar = &mut self.spars[index];
            if spar.broke.is_some() {
                continue;
            }
            if walks && spar.swing == 0 && self.beat % ROUND == turn % ROUND {
                (spar.swing, spar.from) = (SWING, spar.foot);
                // Where the hull will be by then.
                spar.to = Vec3Fp { z: lands.z + ahead, ..lands };
                told.push(EventKind::SparLifts { spar: index });
            }
            if spar.swing > 0 {
                spar.swing -= 1;
                let gone = Fp::from_num(SWING - spar.swing) / i32::from(SWING);
                // It is over its place before it comes down.
                let share = (gone * 10 / 8).min(Fp::ONE);
                let share = mul(mul(share, share), fp_int(3) - share * 2);
                let low = self.gait != Gait::Walks;
                let lift = if low { LIFT / 2 } else { LIFT };
                spar.foot = spar.from + (spar.to - spar.from).scaled(share) + Vec3Fp::up(mul(lift, lifted(spar.swing)));
                if spar.swing == 0 {
                    spar.foot = spar.to;
                    self.rise -= fp_int(4);
                    self.sways.x += Fp::from_num(side_of(index) * 13) / 1_000;
                    landed.push(index);
                }
            }
        }
        landed
    }

    /// The furnace has been struck hard: from here it goes on to the warning of its next fire.
    pub(crate) fn flare_up(&mut self) {
        let warns = SPOKES_BURN + SPOKES_REST - SPOKES_WARN;
        if self.spokes < warns {
            (self.spokes, self.high) = (warns, !self.high);
        }
    }

    /// Burns and rests by turns. While its fire is out the plates round it sink into the floor, and it can be struck.
    /// While it burns they go round fast, the other way every time, and it is shut.
    fn run_furnace(&mut self, mission: &mut Mission, tuning: &crate::Tuning) {
        let furnace = mission.fixtures.iter_mut().find(|fixture| fixture.kind == FixtureKind::Furnace);
        let Some(furnace) = furnace.filter(|_| mission.goal == HEART) else {
            // It begins with a rest.
            self.spokes = SPOKES_BURN;
            self.spins = if mission.goal > HEART { 0 } else { 1 };
            self.sunk = Fp::ZERO;
            return;
        };
        let warns = SPOKES_BURN + SPOKES_REST - SPOKES_WARN;
        self.spokes = (self.spokes + 1) % (SPOKES_BURN + SPOKES_REST);
        // The next one's turn begins with its warning.
        self.high ^= self.spokes == warns;
        furnace.shut = self.spokes < SPOKES_BURN || self.spokes >= warns;
        let to = if furnace.shut { Fp::ZERO } else { Fp::ONE };
        self.sunk = approach(self.sunk, to, Fp::ONE / 40);
        let left = furnace.armor / furnace.kind.armor(tuning);
        let fast: i32 = if left > Fp::lit("0.7") {
            36
        } else if left > Fp::lit("0.35") {
            -44
        } else {
            54
        };
        let degrees = if furnace.shut { fast } else { fast.signum() * 9 };
        let wants = degrees * 65_536 / 360 / 60;
        self.spins += (wants - self.spins).clamp(-4, 4);
        self.spin = self.spin.wrapping_add(self.spins as u16);
    }
}

/// How long there is to get away once the furnace is broken.
pub(crate) fn fuse(tuning: &crate::Tuning) -> u16 {
    ticks(tuning.giant_fuse)
}
