//! The harbour on the floor of a sea, and the submarine that hunts over it: mines on their chains, sonar, torpedoes, and
//! three mines that have to meet a keel.
//!
//! The submarine has no armor to wear down: no weapon a mech carries gets through it. But mines lie in cradles all over the
//! basin. A shot at a cradle frees the one in it, which rises, and steel over it draws it in. It takes three of them, and the
//! submarine learns from each:
//! - At first it goes round and round with its lamps lit, and looks for the player with its sonar. Whoever has rock between
//!   them and it when the ring comes by isn't found.
//! - Then it puts out its lamps and keeps quiet. Only what lives in the water glows where it goes by. It hears an
//!   afterburner.
//! - At last it comes for the player, straight, low and fast, with charges falling from its belly along that line. So it goes
//!   over whatever the player stood behind. It shoots what rises ahead of its bow, so that has to be over the mine first.
//!
//! It is steered like a ship: it turns slowly and never jumps from one place to another.

use crate::arena::Solid;
use crate::combat::touch;
use crate::fixtures::{Fixture, FixtureKind};
use crate::giant::{Deck, Frame};
use crate::level::Level;
use crate::math::{Fp, Vec2Fp, Vec3Fp, approach, fp_int, mul, per_tick, ticks, turn_per_tick, turn_toward, wide_mul, yaw_of};
use crate::mech::{self, forward};
use crate::mission::AWAY;
use crate::places::keelrest::{self, ABOARD, BASIN, CIRCLE, CLIFF, ON_THE_ROAD};
use crate::tuning::Tuning;
use crate::units::{Size, Unit};
use crate::world::{Checksum, EventKind, World};

/// What it asks for, in this order.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Part {
    /// Down through the dark.
    Sink,
    /// Along the lamps, under the mines.
    Road,
    /// Somebody still has the watch in the pens.
    Guard,
    /// The three mines.
    Hunt,
    Dark,
    Runs,
    /// It is on its way down.
    Over,
}

/// What the submarine is about.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Course {
    /// Round a place, to the left of it or to the right, with this far between them.
    Rounds {
        middle: Vec2Fp,
        out: Fp,
        left: bool,
    },
    /// On to a place.
    Makes {
        to: Vec2Fp,
    },
    /// Away from the player, far enough to come back at them, and then round.
    Swings,
    Turns,
    /// Straight at where the player was, which is `at`. It has come so far since it began to.
    Comes {
        from: Vec2Fp,
        at: Vec2Fp,
        dropped: u16,
    },
    /// Down into the trench.
    Sinks,
}

/// A ring of sound on its way out from where the submarine was.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Ping {
    pub at: Vec3Fp,
    pub ticks: u16,
    /// Whether torpedoes come after it if it finds somebody.
    pub armed: bool,
    /// It has gone by the player.
    passed: bool,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Torpedo {
    pub id: u16,
    pub at: Vec3Fp,
    /// Where it goes, of length 1.
    pub way: Vec3Fp,
    pub ticks: u16,
    /// Something got it.
    spent: bool,
}

/// Something that goes off in so many ticks, and falls until then.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Charge {
    pub at: Vec3Fp,
    pub fuse: u16,
}

/// A mine that was let out of its cradle and is on its way up.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Riser {
    pub at: Vec3Fp,
    pub ticks: u16,
}

/// The submarine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hunter {
    pub course: Course,
    /// The middle of its hull, and the way its bow points.
    pub at: Vec3Fp,
    pub yaw: u16,
    pub speed: Fp,
    /// How fast it goes up.
    pub rises: Fp,
    /// It and where it was one tick ago, for whoever draws it.
    pub frame: Frame,
    pub before: Frame,
    /// Its lamps are lit.
    pub lit: bool,
    /// How many mines have hit it, when the last one did, and where that was as seen from its middle.
    pub hits: u8,
    pub hit: Option<u32>,
    pub holes: [Vec3Fp; 3],
}

/// How it is going down there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Deep {
    pub part: Part,
    /// The tick that began in.
    pub since: u32,
    pub hunter: Hunter,
    pub pings: Vec<Ping>,
    /// Ticks until the next one.
    pub listens: u16,
    pub torpedoes: Vec<Torpedo>,
    /// Torpedoes that are still to come out, and ticks until the next.
    salvo: (u8, u16),
    launched: u16,
    pub charges: Vec<Charge>,
    pub risers: Vec<Riser>,
    /// For each of the mines and cradles: ticks until it goes off because another one did, or until there is another mine in
    /// it. 0 is neither.
    pub waits: Vec<u16>,
    /// Ticks until the submarine can hear the player again, and until it can run into them again.
    hears: u16,
    rams: u16,
    /// How often it has gone over the road.
    crossed: u8,
}

/// What happens down there that can be seen or heard.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Undersea {
    /// This light mech starts up.
    Wakes,
    /// A mine goes off, on its chain or wherever it got to.
    MineGoes {
        at: Vec3Fp,
    },
    /// A mine leaves its cradle, and there is another one in it.
    Freed {
        at: Vec3Fp,
    },
    Filled {
        at: Vec3Fp,
    },
    /// A ring of sound goes out.
    Pings {
        at: Vec3Fp,
        armed: bool,
    },
    /// It went by the player with nothing in between, or with rock in between.
    Found,
    Missed,
    /// A mine rose ahead of its bow as it came, and was shot.
    ShootsIt {
        from: Vec3Fp,
        at: Vec3Fp,
    },
    /// It heard an afterburner.
    Heard,
    Launches {
        at: Vec3Fp,
    },
    TorpedoGoes {
        at: Vec3Fp,
    },
    /// A charge leaves the belly of the submarine, and goes off.
    Drops {
        at: Vec3Fp,
    },
    ChargeGoes {
        at: Vec3Fp,
    },
    /// A mine has met the keel. The third is the last.
    Strikes {
        nth: u8,
        at: Vec3Fp,
    },
    /// It has turned round and comes straight at the player.
    Comes,
    /// Its bow ran into the player.
    Rams,
}

/// From the middle of its hull to bow and stern, to each side, and down to its keel.
pub const LONG: i32 = 170;
pub const WIDE: i32 = 20;
pub const KEEL: i32 = 17;
/// What of it is solid, as seen from its middle with the bow toward -z.
pub const HULL: [Solid; 7] = {
    const fn part(from: (i32, i32, i32), to: (i32, i32, i32)) -> Solid {
        Solid { min: Vec3Fp::ints(from.0, from.1, from.2), max: Vec3Fp::ints(to.0, to.1, to.2) }
    }
    [
        part((-WIDE, -KEEL, -132), (WIDE, KEEL, 112)),
        part((-14, -12, -LONG), (14, 12, -132)),
        part((-11, -11, 112), (11, 11, LONG)),
        // The tower, and what sticks out of that.
        part((-6, KEEL, -70), (6, 42, -24)),
        part((-22, 28, -58), (22, 31, -44)),
        // The fins at its stern.
        part((-38, -2, 132), (38, 2, 152)),
        part((-2, -34, 132), (2, 34, 152)),
    ]
};

/// How fast a ring goes out, and how far it is heard.
pub const SPREADS: Fp = fp_int(250);
const FAR: Fp = fp_int(950);
/// For so many ticks before each it can be heard coming.
pub const DRAWS_BREATH: u16 = 75;
/// Mines are this big, rise this fast, and are drawn in from this far to either side.
const MINE: Fp = fp_int(5);
const RISES: Fp = fp_int(48);
const DRAWN: Fp = fp_int(18);
const FROM: Fp = fp_int(62);
/// One that met nothing goes off by itself up here.
const TOO_HIGH: Fp = fp_int(330);
/// Ticks from one mine on a chain to the next when they set each other off.
const CHAIN: u16 = 7;
/// Ticks until there is another mine in a cradle.
pub const REFILL: u16 = 420;
/// How long a torpedo runs, and how far it turns, in degrees a second.
const RUNS_FOR: u16 = 560;
const STEERS: i32 = 34;
/// Ticks between two of them, and until the first after it has found somebody.
const APART: u16 = 20;
const LOADS: u16 = 40;
/// Ticks after which a charge goes off, and the metres from one to the next.
pub const FUSE: u16 = 66;
const SPACED: i32 = 42;
/// How high the middle of its hull is over the road and the rock, over the basin, and where it comes over the player.
const OVER_ROCK: i32 = CLIFF + 62;
const OVER_BASIN: i32 = 112;
const LOW: i32 = 66;
/// Ticks for which it only staggers on after a mine has hit it.
pub const REELS: u32 = 300;
/// And after the first it stays away for so long.
const SLIPS_AWAY: u32 = 420;
/// Whatever rises so near to the tip of its bow, or ahead of it, is in sight of its guns.
const BLIND: i32 = 26;

fn flat(x: i32, z: i32) -> Vec2Fp {
    Vec2Fp::new(fp_int(x), fp_int(z))
}

/// Where something is that looks this way and goes up by so much for each metre on.
fn pose(at: Vec3Fp, yaw: u16, slope: Fp) -> Frame {
    let ahead = (Vec3Fp::ZERO.with_flat(forward(yaw)) + Vec3Fp::up(slope)).normalized();
    let right = {
        let way = forward(yaw);
        Vec3Fp::new(-way.z, Fp::ZERO, way.x)
    };
    let up = Vec3Fp::new(
        mul(right.y, ahead.z) - mul(right.z, ahead.y),
        mul(right.z, ahead.x) - mul(right.x, ahead.z),
        mul(right.x, ahead.y) - mul(right.y, ahead.x),
    );
    Frame { at, axes: [right, up, Vec3Fp::ZERO - ahead] }
}

impl Hunter {
    fn new() -> Self {
        let (at, yaw) = (Vec3Fp::ints(-330, 200, 1_318), 0xC000);
        let frame = pose(at, yaw, Fp::ZERO);
        Self {
            course: Course::Makes { to: flat(560, 1_300) },
            at,
            yaw,
            speed: fp_int(58),
            rises: Fp::ZERO,
            frame,
            before: frame,
            lit: true,
            hits: 0,
            hit: None,
            holes: [Vec3Fp::ZERO; 3],
        }
    }

    pub fn velocity(&self) -> Vec3Fp {
        Vec3Fp::up(self.rises).with_flat(forward(self.yaw).scaled(self.speed))
    }

    /// The tip of its bow.
    pub fn bow(&self) -> Vec3Fp {
        self.frame.place(Vec3Fp::ints(0, 0, -LONG))
    }

    /// Whether a body of this size is in it, or touches it.
    fn meets(&self, at: Vec3Fp, room: Fp) -> bool {
        let own = self.frame.own(at);
        HULL.iter().any(|part| {
            let off = own - part.closest(own);
            off.length_squared() < wide_mul(room, room)
        })
    }

    /// One tick of coming straight at somebody: down to where they were, and up again behind that. It is so heavy that it has to begin
    /// with both long before.
    fn comes_on(&mut self, tuning: &Tuning) {
        const BEFORE: Fp = fp_int(120);
        const LEVEL: Fp = fp_int(50);
        let Course::Comes { from, at, .. } = self.course else { return };
        let gone = (self.at.flat() - at).dot((at - from).normalized()) + BEFORE;
        let share = ((gone.abs() - LEVEL) / 420).clamp(Fp::ZERO, Fp::ONE);
        let height = fp_int(LOW) + mul(share, share) * (OVER_ROCK - LOW);
        self.steer(None, 0, height, 62, tuning.deep_run_speed);
    }

    /// One tick of a mine's way up, which is drawn in by all that steel.
    fn draws_up(&self, mine: &mut Vec3Fp) {
        *mine = *mine + Vec3Fp::up(RISES).per_tick();
        let own = self.frame.own(*mine);
        if own.z.abs() < LONG && own.x.abs() < FROM && own.y < 0 {
            // It can't be drawn into what it has to go up past.
            let side = self.frame.axes[0].scaled(-own.x.clamp(-DRAWN, DRAWN));
            *mine = *mine + side.per_tick();
        }
    }

    /// Whether its guns see a mine: ahead of its bow.
    fn has_in_sight(&self, mine: Vec3Fp) -> bool {
        let own = self.frame.own(mine);
        own.z < -fp_int(LONG - BLIND) && own.z > -fp_int(560) && own.x.abs() < 90
    }

    fn is_near(&self, at: Vec3Fp, room: i32) -> bool {
        let own = self.frame.own(at);
        own.x.abs() < 38 + room && own.z.abs() < LONG + room && own.y > -60 - room && own.y < 60 + room
    }

    pub(crate) fn deck(&self, at: Vec3Fp) -> Option<Deck<'static>> {
        self.is_near(at, 14).then(|| Deck { frame: self.frame, solids: &HULL, under: fp_int(-KEEL - 12) })
    }

    /// Before a full mech moves: whoever is on its back goes along. Gives what to put back after that.
    pub(crate) fn carry(&self, at: &mut Vec3Fp, velocity: &mut Vec3Fp) -> Vec3Fp {
        let own = self.frame.own(*at);
        if !self.is_near(*at, 0) || own.y < 10 {
            return Vec3Fp::ZERO;
        }
        let flow = self.velocity();
        *at = self.frame.place(self.before.own(*at));
        *velocity = *velocity - flow;
        flow
    }

    pub(crate) fn first_touch(&self, from: Vec3Fp, way: Vec3Fp) -> Option<Fp> {
        const REACH: Fp = fp_int(LONG + 12);
        let off = from - self.at;
        let near = |off: Fp, way: Fp| off.min(off + way) < REACH && off.max(off + way) > -REACH;
        if !(near(off.x, way.x) && near(off.y, way.y) && near(off.z, way.z)) {
            return None;
        }
        let (own, way) = (self.frame.own(from), self.frame.own_way(way));
        HULL.iter().filter_map(|part| part.first_touch(own, way)).min()
    }

    /// Steers on by one tick: toward `to`, no faster round than `turns` degrees a second, up or down to this height, and up to
    /// this speed.
    fn steer(&mut self, toward: Option<Vec2Fp>, turns: i32, height: Fp, climbs: i32, speed: Fp) {
        self.before = self.frame;
        if let Some(way) = toward.filter(|way| *way != Vec2Fp::ZERO) {
            self.yaw = turn_toward(self.yaw, yaw_of(way), turn_per_tick(fp_int(turns)));
        }
        self.speed = approach(self.speed, speed, per_tick(fp_int(26)));
        let most = fp_int(climbs);
        let wanted = ((height - self.at.y) / 2).clamp(-most, most);
        self.rises = approach(self.rises, wanted, per_tick(fp_int(climbs)));
        self.at = self.at + self.velocity().per_tick();
        let slope = (self.rises / self.speed.max(fp_int(20))).clamp(-Fp::ONE, Fp::ONE);
        self.frame = pose(self.at, self.yaw, slope);
    }
}

impl Deep {
    fn new() -> Self {
        Self {
            part: Part::Sink,
            since: 0,
            hunter: Hunter::new(),
            pings: Vec::new(),
            listens: 0,
            torpedoes: Vec::new(),
            salvo: (0, 0),
            launched: 0,
            charges: Vec::new(),
            risers: Vec::new(),
            waits: Vec::new(),
            hears: 0,
            rams: 0,
            crossed: 0,
        }
    }

    /// How long ago a mine hit the submarine, as long as it reels from that.
    pub fn reels(&self, tick: u32) -> Option<u32> {
        self.hunter.hit.map(|hit| tick - hit).filter(|since| *since < REELS)
    }

    /// Adds everything that can change a later step. Taken apart by name, so that a new field does not
    /// compile until it is added here.
    pub(crate) fn add_to(&self, sum: &mut Checksum) {
        let Self {
            part,
            since,
            hunter,
            pings,
            listens,
            torpedoes,
            salvo,
            launched,
            charges,
            risers,
            waits,
            hears,
            rams,
            crossed,
        } = self;
        let Hunter { course, at, yaw, speed, rises, frame: _, before: _, lit, hits, hit, holes } = hunter;
        sum.add((*part as i64) << 32 | i64::from(*since));
        sum.add(i64::from(*yaw) << 16 | i64::from(*hits) << 1 | i64::from(*lit));
        sum.add(hit.map_or(-1, i64::from));
        sum.vec3(*at);
        sum.vec3(Vec3Fp::new(*speed, *rises, Fp::ZERO));
        holes.iter().for_each(|hole| sum.vec3(*hole));
        let (kind, from, to, more) = match *course {
            Course::Rounds { middle, out, left } => (0 + i64::from(left), middle, Vec2Fp::new(out, Fp::ZERO), 0),
            Course::Makes { to } => (2, to, Vec2Fp::ZERO, 0),
            Course::Swings => (3, Vec2Fp::ZERO, Vec2Fp::ZERO, 0),
            Course::Turns => (4, Vec2Fp::ZERO, Vec2Fp::ZERO, 0),
            Course::Comes { from, at, dropped } => (5, from, at, i64::from(dropped)),
            Course::Sinks => (6, Vec2Fp::ZERO, Vec2Fp::ZERO, 0),
        };
        sum.add(kind << 32 | more);
        sum.vec3(Vec3Fp::ZERO.with_flat(from));
        sum.vec3(Vec3Fp::ZERO.with_flat(to));
        for Ping { at, ticks, armed, passed } in pings {
            sum.vec3(*at);
            sum.add(i64::from(*ticks) << 2 | i64::from(*armed) << 1 | i64::from(*passed));
        }
        for Torpedo { id, at, way, ticks, spent } in torpedoes {
            sum.vec3(*at);
            sum.vec3(*way);
            sum.add(i64::from(*id) << 32 | i64::from(*ticks) << 1 | i64::from(*spent));
        }
        for Charge { at, fuse } in charges {
            sum.vec3(*at);
            sum.add(i64::from(*fuse));
        }
        for Riser { at, ticks } in risers {
            sum.vec3(*at);
            sum.add(i64::from(*ticks));
        }
        for value in waits.iter().chain([listens, launched, hears, rams, &salvo.1]) {
            sum.add(i64::from(*value));
        }
        sum.add(i64::from(*crossed) << 8 | i64::from(salvo.0));
    }
}

impl Ping {
    /// Whether it is past the player.
    pub fn goes_by(&self) -> bool {
        self.passed
    }

    /// How far out it is.
    pub fn radius(&self) -> Fp {
        per_tick(SPREADS) * i32::from(self.ticks)
    }
}

/// What goes off in a step, once everything has moved.
struct Burst {
    at: Vec3Fp,
    reach: Fp,
    damage: Fp,
    push: Fp,
    kind: Undersea,
}

impl World {
    /// How it is going on the floor of the sea, if the mission is there.
    pub fn deep(&self) -> Option<&Deep> {
        self.mission.as_ref()?.deep.as_ref()
    }

    /// How many metres of water are over the player.
    pub fn water_over(&self) -> Option<Fp> {
        self.deep().map(|_| fp_int(keelrest::SURFACE) - self.mechs[0].position.y)
    }

    /// The cradles that have a mine in them, as units.
    pub fn loaded_cradles(&self) -> impl Iterator<Item = (usize, Vec3Fp)> {
        let first = self.first_fixture();
        let loaded = self.fixtures().iter().enumerate();
        let loaded = loaded.filter(|(_, fixture)| fixture.kind == FixtureKind::Cradle && fixture.standing() && !fixture.shut);
        loaded.map(move |(index, fixture)| (first + index, fixture.position))
    }

    /// Whether a mine from this cradle would meet the submarine if it was let go in so many ticks.
    pub fn would_meet(&self, cradle: Vec3Fp, later: u16) -> bool {
        // While it still staggers from the last one, another does nothing to it.
        let Some(deep) = self.deep().filter(|deep| deep.reels(self.tick).is_none()) else { return false };
        let hunter = &deep.hunter;
        if matches!(hunter.course, Course::Comes { .. }) {
            return self.would_run_onto(hunter.clone(), cradle, later);
        }
        let up = hunter.at.y - fp_int(KEEL) - cradle.y - fp_int(12);
        if up <= 0 {
            return false;
        }
        let waits = Fp::from_num(later) / crate::TICKS_PER_SECOND;
        let seconds = up / RISES + waits;
        // It goes round as it goes on.
        let turn = match hunter.course {
            Course::Rounds { out, left, .. } => {
                let angle = wide_mul(mul(hunter.speed, seconds) / out, fp_int(10_430)).to_num::<i32>();
                if left { angle } else { -angle }
            }
            _ => 0,
        };
        let half = hunter.yaw.wrapping_add((turn / 2) as u16);
        let at = hunter.at + Vec3Fp::ZERO.with_flat(forward(half).scaled(mul(hunter.speed, seconds)));
        let own = pose(at, hunter.yaw.wrapping_add(turn as u16), Fp::ZERO).own(cradle);
        own.x.abs() < 24 && own.z > -fp_int(110) && own.z < fp_int(95)
    }

    /// The same while it comes at somebody, when it goes down and up again on its way: both are followed until they meet.
    fn would_run_onto(&self, mut hunter: Hunter, cradle: Vec3Fp, later: u16) -> bool {
        /// Ticks after which the mine is over the submarine, wherever that was.
        const AT_MOST: u16 = 190;
        let mut mine = cradle + Vec3Fp::up(fp_int(12));
        for tick in 0..later + AT_MOST {
            hunter.comes_on(&self.tuning);
            if tick < later {
                continue;
            }
            hunter.draws_up(&mut mine);
            if tick > later + 14 && hunter.has_in_sight(mine) {
                return false;
            }
            if hunter.meets(mine, MINE) {
                return true;
            }
        }
        false
    }

    /// Whether this part of it is done.
    pub(crate) fn surfaced(&self, part: Part) -> bool {
        let Some(deep) = self.deep() else { return false };
        match part {
            Part::Sink => self.mechs[0].position.y < 14,
            Part::Hunt => deep.hunter.hits >= 1,
            Part::Dark => deep.hunter.hits >= 2,
            Part::Runs => deep.hunter.hits >= 3,
            _ => false,
        }
    }

    /// Puts everybody where they were left, and the player high over the road.
    pub(crate) fn begin_the_dive(&mut self) {
        let mission = self.mission.as_mut().expect("just made");
        let mut deep = Deep::new();
        deep.waits = vec![0; mission.fixtures.len()];
        mission.deep = Some(deep);
        for fixture in &mut mission.fixtures {
            fixture.shut = fixture.kind == FixtureKind::Cradle;
        }
        if let Some(battle) = &mut self.battle {
            for (index, troop) in battle.troops.iter_mut().filter(|troop| troop.side == 1).enumerate() {
                if index < ON_THE_ROAD {
                    let (at, yaw) = keelrest::posts(index);
                    troop.park(at, yaw);
                } else {
                    troop.down_ticks = AWAY;
                }
            }
            battle.troops.iter_mut().filter(|troop| troop.side == 0).for_each(|troop| troop.down_ticks = AWAY);
        }
        let player = &mut self.mechs[0];
        (player.velocity.y, player.grounded) = (fp_int(-20), false);
    }

    /// The next part of it begins.
    pub(crate) fn go_on_below(&mut self, part: Part) {
        let tick = self.tick;
        if part == Part::Hunt {
            // Whoever had the watch has held it long enough.
            self.withdraw(1);
        }
        let Some(mission) = &mut self.mission else { return };
        let Some(deep) = &mut mission.deep else { return };
        (deep.part, deep.since) = (part, tick);
        deep.hunter.lit = matches!(part, Part::Sink | Part::Road | Part::Guard | Part::Hunt | Part::Runs);
        deep.listens = 200;
        for fixture in mission.fixtures.iter_mut().filter(|fixture| fixture.kind == FixtureKind::Cradle) {
            fixture.shut = !matches!(part, Part::Hunt | Part::Dark | Part::Runs);
        }
    }

    /// It is hit for the last time and goes down. Everybody who came out of it goes dark.
    pub(crate) fn sink_it(&mut self) {
        self.go_on_below(Part::Over);
        let Some(deep) = self.mission.as_mut().and_then(|mission| mission.deep.as_mut()) else { return };
        deep.hunter.course = Course::Sinks;
        (deep.salvo, deep.hunter.lit) = ((0, 0), true);
        deep.torpedoes.iter_mut().for_each(|torpedo| torpedo.spent = true);
        if let Some(battle) = &mut self.battle {
            for troop in battle.troops.iter_mut().filter(|troop| troop.side == 1 && troop.alive()) {
                troop.park(troop.position, troop.yaw);
            }
        }
    }

    /// One tick of all that this mission has and others haven't, before anybody moves.
    pub(crate) fn dive_on(&mut self) {
        let Some(mut mission) = self.mission.take() else { return };
        let Some(mut deep) = mission.deep.take() else {
            self.mission = Some(mission);
            return;
        };
        let decided = mission.outcome.is_some();
        self.send_out(&deep, mission.level, decided);
        let mut bursts = self.mind_the_mines(&mut deep, &mut mission.fixtures);
        self.steer_it(&mut deep);
        if deep.part == Part::Sink {
            self.hang_on_the_ballast();
        }
        if !decided {
            self.listen(&mut deep, mission.level);
            self.launch_torpedoes(&mut deep);
        }
        self.let_it_rise(&mut deep, &mut bursts, decided);
        self.run_torpedoes(&mut deep, &mut bursts);
        self.drop_charges(&mut deep, &mut bursts);
        let rammed = self.runs_into_them(&mut deep).filter(|_| !decided);
        mission.deep = Some(deep);
        self.mission = Some(mission);
        for Burst { at, reach, damage, push, kind } in bursts {
            self.tell(0, EventKind::InTheDeep(kind));
            let damage = if decided { Fp::ZERO } else { damage };
            for victim in 0..self.first_fixture() {
                self.blast_unit(victim, at, (reach, damage, self.tuning.stagger_limit / 2, push), 0, None);
            }
        }
        if let Some(push) = rammed {
            self.tell(0, EventKind::InTheDeep(Undersea::Rams));
            self.hurt(0, 0, self.tuning.deep_ram, self.tuning.stagger_limit, push);
        }
    }

    /// On the way down there is a weight at its feet, which goes straight down.
    fn hang_on_the_ballast(&mut self) {
        /// How fast it gets anywhere else with that.
        const DRIFTS: Fp = fp_int(13);
        let mech = &mut self.mechs[0];
        let way = mech.velocity.flat();
        if way.length() > DRIFTS {
            mech.velocity = mech.velocity.with_flat(way.normalized().scaled(DRIFTS));
        }
        mech.velocity.y = mech.velocity.y.min(-fp_int(20));
    }

    /// Those at the road start up when somebody comes by, and those aboard the submarine come out of it.
    fn send_out(&mut self, deep: &Deep, level: Level, decided: bool) {
        /// How near somebody gets, and how long it takes them to start up.
        const HEARS: Fp = fp_int(150);
        const STARTS: u16 = 40;
        let (tick, me, first) = (self.tick, self.mechs[0].position, self.mechs.len());
        let swept = deep.pings.iter().any(|ping| ping.ticks == 40);
        let hunter = &deep.hunter;
        let Some(battle) = &mut self.battle else { return };
        battle.troops.iter_mut().filter(|troop| troop.side == 0).for_each(|troop| troop.down_ticks = AWAY);
        let mut woken = Vec::new();
        let troops = battle.troops.iter_mut().enumerate().filter(|(_, troop)| troop.side == 1);
        for (place, (index, troop)) in troops.enumerate() {
            let since = tick - deep.since;
            if let Some(nth) = place.checked_sub(ON_THE_ROAD) {
                // One after another out of its back. On hard there are two while it still has its lamps.
                let most = match (deep.part, level) {
                    (Part::Hunt, Level::Easy) => 0,
                    (Part::Hunt, Level::Normal) => 0,
                    (Part::Hunt, Level::Hard) => 2,
                    (Part::Dark, Level::Easy) => 2,
                    (Part::Dark, Level::Normal) => 3,
                    (Part::Dark, Level::Hard) => ABOARD,
                    _ => 0,
                };
                // In the dark there is nobody at first, so that it is quiet and one listens. They are for those who take long.
                let out = if deep.part == Part::Dark { 1_500 } else { 600 } + nth as u32 * 150;
                let waits = troop.down_ticks > 0 && troop.armor > 0;
                if !decided && waits && nth < most && since == out {
                    let at = hunter.frame.place(Vec3Fp::ints(0, 46, 20 + nth as i32 * 9));
                    troop.jump_in(at, hunter.velocity() + Vec3Fp::up(fp_int(20)), hunter.yaw, troop.armor);
                    woken.push(first + index);
                } else if waits || !troop.alive() {
                    troop.down_ticks = AWAY;
                }
                continue;
            }
            // Nobody else comes here. Those at the road stop with Vigil, whose they were.
            troop.down_ticks = if troop.alive() { 0 } else { AWAY };
            if deep.part >= Part::Hunt {
                if troop.alive() && !troop.sleeps() {
                    troop.park(troop.position, troop.yaw);
                }
                continue;
            }
            let near = (troop.position - me).length() < HEARS;
            let shown = swept && (troop.position - me).length() < HEARS * 2;
            if !decided && troop.alive() && troop.sleeps() && (near || shown) {
                troop.wake(STARTS + (place % 3) as u16 * 12);
                troop.stays = place % 3 != 0;
                woken.push(first + index);
            }
        }
        woken.into_iter().for_each(|mech| self.tell(mech, EventKind::InTheDeep(Undersea::Wakes)));
    }

    /// The mines on their chains go off when they were shot at, when somebody is too near, or when another one does. A cradle
    /// that was shot at lets go of its own.
    fn mind_the_mines(&mut self, deep: &mut Deep, fixtures: &mut [Fixture]) -> Vec<Burst> {
        /// As near as this, from the middle of a body.
        const NEAR: Fp = fp_int(13);
        let tuning = self.tuning;
        let mut gone = Vec::new();
        let bodies: Vec<Unit> = self.units().take(self.first_fixture()).map(|(_, unit)| unit).filter(|unit| unit.alive).collect();
        for (fixture, wait) in fixtures.iter_mut().zip(&mut deep.waits) {
            let broken = !fixture.standing();
            match fixture.kind {
                FixtureKind::Mine if !fixture.shut => {
                    let at = fixture.position + Vec3Fp::up(fp_int(4));
                    // Those that stand under them are used to them.
                    let brushed = bodies.iter().any(|unit| unit.side == 0 && (unit.middle() - at).length() < NEAR);
                    let set_off = *wait == 1;
                    *wait = wait.saturating_sub(1);
                    if broken || brushed || set_off {
                        (fixture.armor, fixture.shut, *wait) = (Fp::ZERO, true, 0);
                        gone.push(at);
                    }
                }
                FixtureKind::Cradle if broken && *wait == 0 => {
                    *wait = REFILL;
                    let at = fixture.position + Vec3Fp::up(fp_int(12));
                    deep.risers.push(Riser { at, ticks: 0 });
                    self.tell(0, EventKind::InTheDeep(Undersea::Freed { at }));
                }
                FixtureKind::Cradle if broken => {
                    *wait -= 1;
                    if *wait == 0 {
                        fixture.armor = FixtureKind::Cradle.armor(&tuning);
                        self.tell(0, EventKind::InTheDeep(Undersea::Filled { at: fixture.position }));
                    }
                }
                _ => {}
            }
        }
        for at in &gone {
            for (fixture, wait) in fixtures.iter().zip(&mut deep.waits) {
                let near = (fixture.position - *at).length() < tuning.deep_mine_reach;
                if fixture.kind == FixtureKind::Mine && fixture.standing() && near && *wait == 0 {
                    *wait = CHAIN;
                }
            }
        }
        let (reach, damage) = (tuning.deep_mine_reach, tuning.deep_mine);
        gone.into_iter().map(|at| Burst { at, reach, damage, push: fp_int(70), kind: Undersea::MineGoes { at } }).collect()
    }

    /// Steers the submarine on.
    fn steer_it(&mut self, deep: &mut Deep) {
        let (tick, tuning) = (self.tick, &self.tuning);
        let me = self.mechs[0].position;
        let reels = deep.reels(tick).is_some();
        let hunter = &mut deep.hunter;
        let off = me.flat() - hunter.at.flat();
        let round = |middle: Vec2Fp, out: i32, left: bool| Course::Rounds { middle, out: fp_int(out), left };
        // What it is about next.
        hunter.course = match (deep.part, hunter.course) {
            (Part::Over, _) => Course::Sinks,
            _ if reels => Course::Makes { to: flat(0, -2_400) },
            (Part::Sink, course) => course,
            (Part::Road, course) => {
                // Over the road ahead of whoever comes along it, and later back again.
                let crosses = [(1_290, -900, 980), (850, 900, 700)];
                match crosses.get(usize::from(deep.crossed)) {
                    Some((z, x, to)) if me.z < *z => {
                        deep.crossed += 1;
                        Course::Makes { to: flat(*x, *to) }
                    }
                    Some((_, x, to)) if matches!(course, Course::Makes { .. }) && hunter.at.x * x.signum() < -300 => {
                        round(flat(-x.signum() * 560, *to), 230, *x < 0)
                    }
                    None if hunter.at.x > 420 => round(flat(0, -900), CIRCLE, true),
                    _ => course,
                }
            }
            (Part::Guard, _) => round(flat(0, -900), CIRCLE, true),
            (Part::Hunt, _) => round(BASIN.flat(), CIRCLE, true),
            // It slips away first, and comes back the other way round.
            (Part::Dark, _) if tick < deep.since + SLIPS_AWAY => Course::Makes { to: flat(0, -2_400) },
            (Part::Dark, _) => round(BASIN.flat(), CIRCLE, false),
            (Part::Runs, Course::Turns) => {
                let ahead = forward(hunter.yaw).dot(off.normalized());
                if ahead > Fp::lit("0.9985") && off.length() > 380 {
                    self.events.push(crate::world::Event { mech: 0, kind: EventKind::InTheDeep(Undersea::Comes) });
                    Course::Comes { from: hunter.at.flat(), at: me.flat(), dropped: 0 }
                } else if off.length() < 330 && ahead < 0 {
                    Course::Swings
                } else {
                    Course::Turns
                }
            }
            (Part::Runs, Course::Swings) if off.length() > 560 => Course::Turns,
            (Part::Runs, Course::Comes { from, at, dropped }) => {
                // On until it is well past.
                let way = (at - from).normalized();
                let gone = (hunter.at.flat() - at).dot(way);
                if gone > 330 { Course::Swings } else { Course::Comes { from, at, dropped } }
            }
            (Part::Runs, _) => Course::Swings,
        };
        let over_basin = (hunter.at - BASIN).flat().length() < 620 && matches!(deep.part, Part::Hunt | Part::Dark);
        let height = fp_int(if over_basin { OVER_BASIN } else { OVER_ROCK });
        match hunter.course {
            Course::Rounds { middle, out, left } => {
                let from = hunter.at.flat() - middle;
                let away = from.length();
                let radial = if away == 0 { Vec2Fp::new(Fp::ONE, Fp::ZERO) } else { from.normalized() };
                // Counterclockwise as seen from above is to the left.
                let along = if left { Vec2Fp::new(radial.z, -radial.x) } else { Vec2Fp::new(-radial.z, radial.x) };
                let astray = ((away - out) / 90).clamp(Fp::NEG_ONE * 3, Fp::ONE * 3);
                let speed = match deep.part {
                    Part::Dark => tuning.deep_dark_speed,
                    _ => tuning.deep_speed,
                };
                // From far off it hurries.
                let speed = if away > out + fp_int(260) { speed.max(fp_int(85)) } else { speed };
                hunter.steer(Some(along - radial.scaled(astray)), 15, height, 18, speed);
            }
            Course::Makes { to } => {
                let (speed, turns) = match deep.part {
                    Part::Dark => (88, 19),
                    _ if reels => (64, 9),
                    _ => (58, 13),
                };
                hunter.steer(Some(to - hunter.at.flat()), turns, height, 16, fp_int(speed));
            }
            Course::Swings => hunter.steer(Some(Vec2Fp::ZERO - off), 20, height, 34, fp_int(90)),
            Course::Turns => hunter.steer(Some(off), 24, height, 18, fp_int(62)),
            Course::Comes { .. } => hunter.comes_on(tuning),
            Course::Sinks => {
                let since = tick - deep.since;
                let to = flat(0, -1_640) - hunter.at.flat();
                let over = hunter.at.z < keelrest::TRENCH;
                let (height, climbs) = if over { (-1_400, 46) } else { (70, 12) };
                let (speed, turns) = if over { (26, 6) } else { (74, 22) };
                hunter.steer(Some(to).filter(|_| since > 30 && !over), turns, fp_int(height), climbs, fp_int(speed));
            }
        }
    }

    /// The submarine's ears: sends out a ring now and then, and sees what that finds.
    fn listen(&mut self, deep: &mut Deep, level: Level) {
        let reels = deep.reels(self.tick).is_some();
        let hunter = &deep.hunter;
        let over_the_road = deep.part == Part::Road && matches!(hunter.course, Course::Makes { .. }) && hunter.at.x.abs() < 130;
        let pings = match deep.part {
            // Once each time that it goes over the road.
            Part::Road => over_the_road && deep.listens == 0,
            Part::Guard | Part::Hunt | Part::Dark => {
                deep.listens = deep.listens.saturating_sub(u16::from(!reels));
                deep.listens == 0
            }
            _ => false,
        };
        if deep.part == Part::Road && !over_the_road {
            deep.listens = 0;
        }
        if pings {
            let share = match level {
                Level::Easy => 130,
                Level::Normal => 100,
                Level::Hard => 80,
            };
            deep.listens = match deep.part {
                // It has gone by before that.
                Part::Road => u16::MAX,
                Part::Guard => 700,
                // Whoever finds nothing in the dark gets to see it once in a while.
                Part::Dark => 1_500,
                _ => ticks(self.tuning.deep_listens * share / 100),
            };
            let armed = deep.part == Part::Hunt || deep.part == Part::Road && deep.crossed > 1;
            let at = hunter.at - Vec3Fp::up(fp_int(KEEL + 2));
            deep.pings.push(Ping { at, ticks: 0, armed, passed: false });
            self.tell(0, EventKind::InTheDeep(Undersea::Pings { at, armed }));
        }
        let middle = self.mechs[0].middle();
        let mut found = false;
        for ping in &mut deep.pings {
            ping.ticks += 1;
            let way = middle - ping.at;
            if !ping.passed && way.length() < ping.radius() {
                ping.passed = true;
                let hidden = self.arena.first_touch(&self.props, ping.at, way).is_some();
                if ping.armed && self.mechs[0].alive() {
                    found |= !hidden;
                    let told = if hidden { Undersea::Missed } else { Undersea::Found };
                    self.events.push(crate::world::Event { mech: 0, kind: EventKind::InTheDeep(told) });
                }
            }
        }
        deep.pings.retain(|ping| ping.radius() < FAR);
        // In the dark it listens for whoever is loud.
        deep.hears = deep.hears.saturating_sub(1);
        let near = (middle - hunter.at).length() < 620;
        if deep.part == Part::Dark && !reels && deep.hears == 0 && self.mechs[0].burn_ticks > 20 && near {
            deep.hears = 420;
            found = true;
            self.tell(0, EventKind::InTheDeep(Undersea::Heard));
        }
        if found && deep.salvo.0 == 0 {
            let count = match level {
                Level::Easy => 2,
                Level::Normal => 3,
                Level::Hard => 4,
            };
            deep.salvo = (count, LOADS);
        }
    }

    fn launch_torpedoes(&mut self, deep: &mut Deep) {
        let (left, wait) = &mut deep.salvo;
        *wait = wait.saturating_sub(1);
        if *left == 0 || *wait > 0 {
            return;
        }
        (*left, *wait) = (*left - 1, APART);
        let side = if *left % 2 == 0 { -9 } else { 9 };
        let frame = &deep.hunter.frame;
        let at = frame.place(Vec3Fp::ints(side, -4, -LONG - 4));
        // Out ahead and to one side, and then round.
        let way = frame.way(Vec3Fp::ints(side, -2, -22)).normalized();
        deep.launched = deep.launched.wrapping_add(1);
        deep.torpedoes.push(Torpedo { id: deep.launched, at, way, ticks: 0, spent: false });
        self.tell(0, EventKind::InTheDeep(Undersea::Launches { at }));
    }

    /// Mines that are on their way up: drawn in by steel, and gone off when they meet it.
    fn let_it_rise(&mut self, deep: &mut Deep, bursts: &mut Vec<Burst>, decided: bool) {
        let (tick, tuning) = (self.tick, &self.tuning);
        let fresh = deep.reels(tick).is_none() && deep.part >= Part::Hunt && !decided;
        let hunter = &mut deep.hunter;
        let (mut struck, mut shot) = (None, None);
        deep.risers.retain_mut(|riser| {
            riser.ticks += 1;
            hunter.draws_up(&mut riser.at);
            if riser.ticks > 14 && matches!(hunter.course, Course::Comes { .. }) && hunter.has_in_sight(riser.at) {
                shot = Some(riser.at);
                return false;
            }
            if hunter.meets(riser.at, MINE) {
                if fresh && struck.is_none() {
                    struck = Some(riser.at);
                } else {
                    bursts.push(Burst {
                        at: riser.at,
                        reach: tuning.deep_mine_reach,
                        damage: tuning.deep_mine,
                        push: fp_int(70),
                        kind: Undersea::MineGoes { at: riser.at },
                    });
                }
                return false;
            }
            if riser.at.y > TOO_HIGH {
                bursts.push(Burst {
                    at: riser.at,
                    reach: tuning.deep_mine_reach,
                    damage: tuning.deep_mine,
                    push: fp_int(70),
                    kind: Undersea::MineGoes { at: riser.at },
                });
                return false;
            }
            true
        });
        if let Some(at) = shot {
            let from = hunter.frame.place(Vec3Fp::ints(0, -12, -LONG + 20));
            self.events.push(crate::world::Event { mech: 0, kind: EventKind::InTheDeep(Undersea::ShootsIt { from, at }) });
            let (reach, damage) = (tuning.deep_mine_reach, tuning.deep_mine);
            bursts.push(Burst { at, reach, damage, push: fp_int(70), kind: Undersea::MineGoes { at } });
        }
        if let Some(at) = struck {
            hunter.holes[usize::from(hunter.hits).min(2)] = hunter.frame.own(at);
            (hunter.hits, hunter.hit) = (hunter.hits + 1, Some(tick));
            deep.salvo = (0, 0);
            let kind = Undersea::Strikes { nth: hunter.hits, at };
            bursts.push(Burst { at, reach: tuning.deep_mine_reach, damage: tuning.deep_mine / 2, push: fp_int(70), kind });
        }
    }

    /// Torpedoes run after the player until they meet something.
    fn run_torpedoes(&mut self, deep: &mut Deep, bursts: &mut Vec<Burst>) {
        /// As near to a body as this they go off.
        const NEAR: Fp = fp_int(7);
        /// For so many ticks they only go straight on, so that they get clear of what fired them.
        const STRAIGHT: u16 = 34;
        let tuning = &self.tuning;
        let target = self.unit(0);
        let speed = tuning.deep_torpedo_speed;
        deep.torpedoes.retain_mut(|torpedo| {
            torpedo.ticks += 1;
            let to = target.middle() - torpedo.at;
            if torpedo.ticks > STRAIGHT && target.alive && to.dot(torpedo.way) > -fp_int(30) {
                // What it may turn in one tick, as a part of its way.
                let most = Fp::from_num(STEERS) / 57 / crate::TICKS_PER_SECOND;
                let off = to.normalized() - torpedo.way;
                let off = if off.length() > most { off.normalized().scaled(most) } else { off };
                torpedo.way = (torpedo.way + off).normalized();
            }
            let step = torpedo.way.scaled(per_tick(speed));
            let wall = self.arena.first_touch(&self.props, torpedo.at, step).is_some();
            torpedo.at = torpedo.at + step;
            let size = Size { radius: target.size.radius, ..target.size };
            let hits = target.alive && touch(torpedo.at - step - target.position, step, size, NEAR).is_some();
            let ends = wall || hits || torpedo.spent || torpedo.ticks > RUNS_FOR || torpedo.at.y < 1;
            if ends {
                let at = torpedo.at;
                let (reach, damage) = (tuning.deep_torpedo_reach, tuning.deep_torpedo);
                bursts.push(Burst { at, reach, damage, push: fp_int(55), kind: Undersea::TorpedoGoes { at } });
            }
            !ends
        });
    }

    /// What falls from the submarine's belly as it comes over the player.
    fn drop_charges(&mut self, deep: &mut Deep, bursts: &mut Vec<Burst>) {
        const FALL: Fp = fp_int(34);
        /// The first of them comes down this far before where the player was, and there are so many.
        const BEFORE: i32 = 250;
        const COUNT: u16 = 11;
        let hunter = &mut deep.hunter;
        if let Course::Comes { from, at, dropped } = &mut hunter.course
            && *dropped < COUNT
            && deep.part == Part::Runs
        {
            let way = (*at - *from).normalized();
            let gone = (hunter.at.flat() - *at).dot(way);
            if gone > i32::from(*dropped) * SPACED - BEFORE {
                *dropped += 1;
                let at = hunter.at - Vec3Fp::up(fp_int(KEEL + 3));
                deep.charges.push(Charge { at, fuse: FUSE });
                self.events.push(crate::world::Event { mech: 0, kind: EventKind::InTheDeep(Undersea::Drops { at }) });
            }
        }
        let (reach, damage) = (self.tuning.deep_charge_reach, self.tuning.deep_charge);
        deep.charges.retain_mut(|charge| {
            charge.fuse = charge.fuse.saturating_sub(1);
            charge.at.y = (charge.at.y - per_tick(FALL)).max(fp_int(5));
            if charge.fuse == 0 {
                let at = charge.at;
                bursts.push(Burst { at, reach, damage, push: fp_int(60), kind: Undersea::ChargeGoes { at } });
            }
            charge.fuse > 0
        });
    }

    /// The push that the player gets from the bow, if it runs into them in this tick.
    fn runs_into_them(&mut self, deep: &mut Deep) -> Option<Vec2Fp> {
        deep.rams = deep.rams.saturating_sub(1);
        let (mech, hunter) = (&self.mechs[0], &deep.hunter);
        let own = hunter.frame.own(mech.middle());
        let ahead = own.z < -100 && own.z > -LONG - 14 && hunter.meets(mech.middle(), fp_int(13));
        if !ahead || hunter.speed < 70 || deep.rams > 0 || !mech.alive() {
            return None;
        }
        deep.rams = 90;
        let side = if own.x < 0 { -Fp::ONE } else { Fp::ONE };
        let way = forward(hunter.yaw) + hunter.frame.axes[0].flat().scaled(side);
        Some(way.normalized().scaled(fp_int(120)))
    }

    /// Sees which torpedoes a shot of the player's gets. After everybody has fired.
    pub(crate) fn see_what_gets_them(&mut self) {
        const WIDE: Fp = fp_int(8);
        let Some(deep) = self.deep().filter(|deep| !deep.torpedoes.is_empty()) else { return };
        let passes = |at: Vec3Fp| {
            let size = Size { radius: WIDE, height: WIDE * 2, middle: WIDE };
            let foot = at - Vec3Fp::up(WIDE);
            self.projectiles.iter().filter(|shot| shot.owner == 0).any(|shot| {
                let step = shot.velocity.per_tick();
                touch(shot.position - step - foot, step, size, Fp::ONE).is_some()
            })
        };
        let hit: Vec<bool> =
            deep.torpedoes.iter().map(|torpedo| passes(torpedo.at) || self.where_shots_ended(torpedo.at, WIDE)).collect();
        let Some(deep) = self.mission.as_mut().and_then(|mission| mission.deep.as_mut()) else { return };
        for (torpedo, hit) in deep.torpedoes.iter_mut().zip(hit) {
            torpedo.spent |= hit;
        }
    }

    /// What the weight of the water does to whoever gets down into the trench.
    pub(crate) fn press(&mut self) {
        /// From here on down armor gives, and so often.
        const GIVES: i32 = -60;
        const OFTEN: u32 = 20;
        if self.deep().is_some() && self.tick.is_multiple_of(OFTEN) && self.mechs[0].position.y < GIVES && !self.flight_is_over()
        {
            self.hurt(0, 0, self.tuning.deep_crush, Fp::ZERO, Vec2Fp::ZERO);
        }
    }

    /// Whether the player stands where nothing finds them from where the submarine is.
    pub(crate) fn is_hidden_at(&self, at: Vec3Fp, from: Vec3Fp) -> bool {
        let middle = at + Vec3Fp::up(Size::MECH.middle);
        self.arena.first_touch(&self.props, from, middle - from).is_some()
    }

    /// The place behind one of the rocks that is nearest to here and out of sight of the submarine as it is now.
    pub(crate) fn behind_a_rock(&self, near: Vec3Fp) -> Option<Vec3Fp> {
        let from = self.deep()?.hunter.at - Vec3Fp::up(fp_int(KEEL + 2));
        let places = keelrest::ROCKS.iter().map(|rock| {
            let middle = Vec3Fp::ZERO.with_flat(rock.middle().flat());
            let away = (middle - from).flat().normalized();
            let half = (rock.max.x - rock.min.x).max(rock.max.z - rock.min.z) / 2;
            middle + Vec3Fp::ZERO.with_flat(away.scaled(half + mech::RADIUS + fp_int(4)))
        });
        places.filter(|at| self.is_hidden_at(*at, from)).min_by_key(|at| (*at - near).length())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::cos_sin;

    #[test]
    fn the_frame_of_the_hull_has_its_bow_where_it_looks() {
        for step in 0..16_u16 {
            let yaw = step * 0x1000;
            let frame = pose(Vec3Fp::ints(10, 20, 30), yaw, Fp::lit("0.2"));
            let bow = frame.place(Vec3Fp::ints(0, 0, -100)) - frame.at;
            let (cos, _) = cos_sin(yaw);
            assert!((bow.flat().normalized().z + cos).abs() < Fp::lit("0.02"), "{yaw}: {bow:?}");
            assert!(bow.y > 15 && frame.axes[1].y > Fp::lit("0.9"), "{yaw}");
            // And there and back again.
            let place = Vec3Fp::ints(-40, 60, 7);
            assert!((frame.place(frame.own(place)) - place).length() < Fp::lit("0.2"));
        }
    }
}
