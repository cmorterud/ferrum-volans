//! The last stand at the foot of a cable to orbit: what the other side brings against it, and what the cable has to say
//! about that.
//!
//! The cable earths itself over the flooded plain, as in any fight there (`surge.rs`). Here that is the best weapon there
//! is: the other side's light mechs don't know the tide and stay in the water. What wades in on tracks doesn't mind it as
//! long as the mast on its back leads the current away, and is blown to pieces by the next surge once somebody has broken
//! that. Siege guns stay on dry ground, and take nothing but a tower on their heads, or a shot into the breech while it is open.
//!
//! What has to be done is one [`Part`] after another. All that they share is here, and the goals are in
//! `mission/rearguard.rs`.

use crate::arena::Solid;
use crate::fixtures::{Fixture, FixtureKind};
use crate::giant::{Deck, Frame};
use crate::loadout::{Loadout, Slot};
use crate::math::{Fp, Vec2Fp, Vec3Fp, fp_int, mul, per_tick, ticks, turn_toward, wide_mul, yaw_of};
use crate::mech::{Input, Mech, forward};
use crate::mission::{Mission, Objective, Outcome};
use crate::surge::{Current, Surge};
use crate::topple::{Fate, Footing};
use crate::tuning::Tuning;
use crate::world::{Checksum, EventKind, World};
use std::sync::Arc;

/// What it asks for, in this order.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Part {
    /// Two armies run at each other, and the player is in the front row.
    Charge,
    /// Keep them on the water until the cable earths itself.
    Tide,
    /// Break the masts of what wades in.
    Crawlers,
    /// Bring something down on the siege guns.
    Guns,
    /// The line breaks, whatever anybody does.
    Line,
    /// Somebody comes back. Beat the two who broke it.
    Friend,
    /// Get on the lift.
    Lift,
}

/// A machine as large as a block of houses, which wades in on tracks to cut the cable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Crawler {
    /// The middle of it, on the ground.
    pub at: Vec3Fp,
    pub velocity: Vec3Fp,
    pub yaw: u16,
    /// How far along its lane it is, in metres.
    along: Fp,
    /// It is at the cable, and cuts it.
    pub cuts: bool,
    /// The tick in which a surge blew it up. What is left of it lies there.
    pub blown: Option<u32>,
}

/// How a last stand is going.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stand {
    pub part: Part,
    /// The tick that began in.
    pub since: u32,
    /// How much of the cable is left, of 100.
    pub cable: Fp,
    pub crawlers: Vec<Crawler>,
    /// How far along their roads the siege guns are.
    rolls: [Fp; GUNS],
    /// The middle of the lift's platform, where somebody stands on it.
    pub lift: Vec3Fp,
    /// How fast that rises.
    rises: Fp,
    /// The one who came back is down.
    pub landed: Option<u32>,
    /// The first surge that is still to come, and from each to the next, as the arena has them.
    tide: (u32, u32),
}

/// The full mechs, by their place in [`World::mechs`].
pub const FRIEND: usize = 1;
pub const HEAVIES: [usize; 2] = [2, 3];

/// What there is of each in [`World::fixtures`], in this order: masts, a gun at each bow, siege guns, and what holds up
/// the great thing over each of those.
pub const CRAWLERS: usize = 3;
const GUNS: usize = 2;
const FIRST_BOW: usize = CRAWLERS;
pub const FIRST_GUN: usize = CRAWLERS * 2;
pub const FIRST_STAY: usize = FIRST_GUN + GUNS;

/// Where the player starts, in the front row, and where those start who are with them and against them.
pub(crate) const START: Vec3Fp = Vec3Fp::ints(12, 0, -286);
const HOME: Vec3Fp = Vec3Fp::ints(0, 0, -240);
const THEIRS: i32 = -1_190;

/// The lane of each crawler, clear of everything that it couldn't go over.
const LANES: [[(i32, i32); 5]; CRAWLERS] = [
    [(0, -1_620), (0, -1_130), (0, -800), (0, -500), (0, -190)],
    [(-340, -1_690), (-318, -1_200), (-299, -690), (-235, -415), (-130, -190)],
    [(380, -1_740), (330, -1_250), (262, -700), (250, -460), (98, -196)],
];
/// Which of the places in its lane it waits at until its time comes.
const WAITS: usize = 1;
/// The road of each siege gun, which ends where something can be brought down on it.
const ROADS: [[(i32, i32); 7]; GUNS] = [
    [(-600, -1_700), (-600, -780), (-640, -640), (-640, -550), (-586, -426), (-546, -376), (-552, -246)],
    [(700, -1_760), (692, -1_300), (690, -900), (684, -700), (680, -600), (660, -500), (640, -420)],
];
/// How high on the cable they aim.
const MARK: Fp = fp_int(330);
/// The great thing that stands over each: which of the arena's landmarks, by a place in it.
const OVER: [(i32, i32); GUNS] = [(-480, -180), (640, -420)];

/// What a crawler is made of, as it stands: ahead of it is -z.
const HULL: [Solid; 5] = [
    Solid { min: Vec3Fp::ints(-34, 0, -56), max: Vec3Fp::ints(-14, 15, 56) },
    Solid { min: Vec3Fp::ints(14, 0, -56), max: Vec3Fp::ints(34, 15, 56) },
    Solid { min: Vec3Fp::ints(-30, 11, -60), max: Vec3Fp::ints(30, 34, 52) },
    // The bridge, at its stern.
    Solid { min: Vec3Fp::ints(-18, 34, 22), max: Vec3Fp::ints(18, 54, 46) },
    // The foot of the mast.
    Solid { min: Vec3Fp::ints(-9, 34, -15), max: Vec3Fp::ints(9, 40, 3) },
];
/// And what is left of it.
const WRECK: [Solid; 3] = [
    Solid { min: Vec3Fp::ints(-34, 0, -56), max: Vec3Fp::ints(-14, 11, 50) },
    Solid { min: Vec3Fp::ints(14, 0, -48), max: Vec3Fp::ints(34, 11, 56) },
    Solid { min: Vec3Fp::ints(-26, 0, -34), max: Vec3Fp::ints(26, 20, 44) },
];
/// Where its mast and its gun stand on it.
const MAST: Vec3Fp = Vec3Fp::ints(0, 38, -6);
const BOW: Vec3Fp = Vec3Fp::ints(0, 34, -46);
/// Half its width, half its length and its height, for whoever is in its way.
const WIDE: (i32, i32, i32) = (34, 60, 34);

/// The platform waits here, on the deck at the foot of the cable, on the side away from the front.
const PLATFORM: Vec3Fp = Vec3Fp::ints(0, 90, 88);
/// Half its width.
const PLATE: i32 = 16;
/// So far in from there it runs up along the cable, once it is over the works round that.
const ALONGSIDE: Fp = fp_int(40);
/// How fast it gets, and how much faster in a second.
const TOP_SPEED: Fp = fp_int(700);
const LIFTS: Fp = fp_int(44);
/// And how high.
const UP_THERE: Fp = fp_int(9_000);

/// So far away until they are called that nobody comes.
const AWAY: u16 = 600;
/// Nothing is left of whoever has been down for so long, and nobody comes back either.
const GONE: u16 = 2;
/// Ticks from breaking a mast to the surge that gets in there, at most.
const ANSWERS: u32 = 5 * 60;
/// For so many ticks the charge carries the player along, if they don't do anything themselves.
pub(crate) const SWEPT: u32 = 280;

impl Part {
    /// How many light mechs a side may have there at once.
    fn most(self, side: u8) -> usize {
        match (self, side) {
            (Self::Charge | Self::Tide, _) => usize::MAX,
            (Self::Crawlers | Self::Guns, 0) => 20,
            (_, 0) => 0,
            (Self::Crawlers | Self::Guns, _) => 15,
            (Self::Line, _) => 30,
            (Self::Friend, _) => 5,
            (Self::Lift, _) => 24,
        }
    }

    /// Where the other side's light mechs come down, from its own end of the plain to the foot of the cable.
    fn front(self) -> i32 {
        match self {
            Self::Charge => THEIRS,
            Self::Tide => -900,
            Self::Crawlers => -880,
            Self::Guns => -760,
            Self::Line => -640,
            Self::Friend => -620,
            Self::Lift => -560,
        }
    }

    /// When a surge comes, in ticks from its beginning, and how long it is to the next. Nothing where the cable has
    /// nothing left to give.
    fn tide(self) -> Option<(u32, u32)> {
        /// So long that there is only one.
        const ONCE: u32 = 1_000_000;
        match self {
            Self::Charge => None,
            Self::Tide => Some((11 * 60, ONCE)),
            Self::Crawlers => Some((16 * 60, 17 * 60)),
            Self::Guns => Some((12 * 60, 24 * 60)),
            Self::Line | Self::Friend | Self::Lift => None,
        }
    }
}

/// How far a lane goes.
fn long(lane: &[(i32, i32)]) -> Fp {
    lane.windows(2).fold(Fp::ZERO, |sum, two| sum + (at(two[1]) - at(two[0])).length())
}

fn at((x, z): (i32, i32)) -> Vec2Fp {
    Vec2Fp::new(fp_int(x), fp_int(z))
}

/// The place so far along a lane, and the way it goes there.
fn on(lane: &[(i32, i32)], along: Fp) -> (Vec2Fp, Vec2Fp) {
    let mut left = along;
    for two in lane.windows(2) {
        let way = at(two[1]) - at(two[0]);
        let far = way.length();
        if left <= far {
            let way = way.normalized();
            return (at(two[0]) + way.scaled(left), way);
        }
        left -= far;
    }
    let [.., before, last] = lane else { unreachable!("a lane has two ends") };
    (at(*last), (at(*last) - at(*before)).normalized())
}

impl Crawler {
    fn new(lane: usize) -> Self {
        let (at, way) = on(&LANES[lane], Fp::ZERO);
        let at = Vec3Fp::ZERO.with_flat(at);
        Self { at, velocity: Vec3Fp::ZERO, yaw: yaw_of(way), along: Fp::ZERO, cuts: false, blown: None }
    }

    /// Where it is and how it is turned.
    pub fn frame(&self) -> Frame {
        let ahead = forward(self.yaw);
        let flat = |way: Vec2Fp| Vec3Fp::ZERO.with_flat(way);
        Frame { at: self.at, axes: [flat(Vec2Fp::new(-ahead.z, ahead.x)), Vec3Fp::up(Fp::ONE), flat(-ahead)] }
    }

    /// What of it is solid, as seen from there.
    pub fn solids(&self) -> &'static [Solid] {
        if self.blown.is_some() { &WRECK } else { &HULL }
    }

    fn is_near(&self, own: Vec3Fp, room: i32) -> bool {
        let (wide, long, high) = WIDE;
        own.x.abs() < wide + room && own.z.abs() < long + room && own.y < high + 60 && own.y > -20
    }
}

impl Stand {
    pub(crate) fn new() -> Self {
        Self {
            part: Part::Charge,
            since: 0,
            cable: fp_int(100),
            crawlers: (0..CRAWLERS).map(Crawler::new).collect(),
            rolls: [Fp::ZERO; GUNS],
            lift: PLATFORM,
            rises: Fp::ZERO,
            landed: None,
            tide: (0, 0),
        }
    }

    /// The lift's platform as seen from its middle: a plate, and what it hangs on.
    const PLATFORM: [Solid; 1] = [Solid { min: Vec3Fp::ints(-PLATE, -4, -PLATE), max: Vec3Fp::ints(PLATE, 0, PLATE) }];

    /// What moves along with it, and how fast, for a body that is near.
    fn deck_near(&self, at: Vec3Fp) -> Option<(Deck<'_>, Vec3Fp)> {
        if (at - self.lift).flat().length() < 40 && (at.y - self.lift.y).abs() < 30 {
            let axes = [Vec3Fp::ints(1, 0, 0), Vec3Fp::ints(0, 1, 0), Vec3Fp::ints(0, 0, 1)];
            let deck = Deck { frame: Frame { at: self.lift, axes }, solids: &Self::PLATFORM, under: fp_int(-60) };
            return Some((deck, Vec3Fp::ZERO));
        }
        self.crawlers.iter().find_map(|crawler| {
            let frame = crawler.frame();
            crawler
                .is_near(frame.own(at), 14)
                .then(|| (Deck { frame, solids: crawler.solids(), under: fp_int(-60) }, crawler.velocity))
        })
    }

    pub(crate) fn footing(&self, at: Vec3Fp) -> Option<Deck<'_>> {
        self.deck_near(at).map(|(deck, _)| deck)
    }

    /// Before a full mech moves: carries it along with what it is on, and has its velocity be the one over that. Gives what
    /// to put back after it has.
    pub(crate) fn carry(&self, at: &mut Vec3Fp, velocity: &mut Vec3Fp) -> Vec3Fp {
        let flow = self.deck_near(*at).map_or(Vec3Fp::ZERO, |(_, flow)| flow);
        *at = *at + flow.per_tick();
        *velocity = *velocity - flow;
        flow
    }

    /// The first of what moves here that a line meets.
    pub(crate) fn first_touch(&self, from: Vec3Fp, way: Vec3Fp) -> Option<Fp> {
        /// Nothing of a crawler is further from its middle.
        const REACH: Fp = fp_int(75);
        let near = |off: Fp, way: Fp| off.min(off + way) < REACH && off.max(off + way) > -REACH;
        let crawlers = self.crawlers.iter().filter(|crawler| {
            let off = from - crawler.at;
            near(off.x, way.x) && near(off.z, way.z)
        });
        crawlers
            .filter_map(|crawler| {
                let frame = crawler.frame();
                let (own, way) = (frame.own(from), frame.own_way(way));
                crawler.solids().iter().filter_map(|solid| solid.first_touch(own, way)).min()
            })
            .min()
    }

    /// How much faster than usual light mechs run, and from how much nearer they fight, in percent.
    fn hurry(&self) -> (i32, i32) {
        match self.part {
            Part::Charge => (180, 20),
            Part::Tide => (170, 60),
            Part::Lift => (170, 80),
            _ => (125, 100),
        }
    }

    /// Where the light mechs of a side come down.
    pub(crate) fn comes_from(&self, side: usize) -> (Vec3Fp, u16) {
        if side == 0 { (HOME, 0) } else { (Vec3Fp::ints(0, 0, self.part.front()), 0x8000) }
    }

    /// Adds everything that can change a later step. Taken apart by name, so that a new field does not
    /// compile until it is added here.
    pub(crate) fn add_to(&self, sum: &mut Checksum) {
        let Self { part, since, cable, crawlers, rolls, lift, rises, landed, tide } = self;
        sum.add((*part as i64) << 32 | i64::from(*since));
        for value in [*cable, *rises].iter().chain(rolls) {
            sum.fp(*value);
        }
        for Crawler { at, velocity, yaw, along, cuts, blown } in crawlers {
            sum.vec3(*at);
            sum.vec3(*velocity);
            sum.fp(*along);
            sum.add(i64::from(*yaw) << 1 | i64::from(*cuts));
            sum.add(blown.map_or(-1, i64::from));
        }
        sum.vec3(*lift);
        sum.add(landed.map_or(-1, i64::from));
        sum.add(i64::from(tide.0) << 32 | i64::from(tide.1));
    }
}

/// Everything that stands on something here, at first where it is out of the way: they are put where they belong at once.
pub(crate) fn fixtures() -> Vec<(FixtureKind, Vec3Fp, u16)> {
    let each = |kind, count| std::iter::repeat_n((kind, Vec3Fp::ints(0, 0, THEIRS), 0x8000), count);
    each(FixtureKind::Mast, CRAWLERS)
        .chain(each(FixtureKind::Scythe, CRAWLERS))
        .chain(each(FixtureKind::Breaker, GUNS))
        .chain(each(FixtureKind::Stay, GUNS))
        .collect()
}

/// Two of the same make: slow and heavy.
fn heavy() -> Loadout {
    let mut made = Loadout::default();
    let items = [(Slot::Torso, "rampart"), (Slot::Arms, "stonemason"), (Slot::Legs, "buttress")];
    items.into_iter().for_each(|(slot, id)| made.set(slot, id).expect("there is such an item"));
    made
}

impl World {
    /// Sets up the last stand on a plain like any other fight there has.
    pub(crate) fn begin_the_stand(&mut self) {
        for heavy_one in HEAVIES {
            let Mech { position, aim_yaw, .. } = self.mechs[heavy_one];
            self.mechs[heavy_one] = Mech::with_loadout(position, aim_yaw, &self.tuning, heavy());
        }
        self.stand = Some(Stand::new());
        self.roll_on();
    }

    /// Everything that a goal of it begins with.
    pub(crate) fn begin_part(&mut self, part: Part) {
        let tick = self.tick;
        let Some(stand) = &mut self.stand else { return };
        (stand.part, stand.since) = (part, tick);
        self.set_tide(part.tide().map(|(first, every)| (tick + first, every)));
        // The other side's next wave is on its way, one after the other.
        if let Some(battle) = &mut self.battle {
            let each = battle.troops.len() / 2;
            for (index, troop) in battle.troops.iter_mut().enumerate().filter(|(_, troop)| troop.down_ticks > 0) {
                let place = index % each.max(1);
                if place < part.most(troop.side) {
                    troop.down_ticks = 20 + place as u16 * 5;
                }
            }
        }
        if let Some(mission) = &mut self.mission {
            // The rest open by themselves when it is time.
            mission.fixtures[..FIRST_GUN].iter_mut().for_each(|fixture| fixture.shut = part != Part::Crawlers);
        }
        match part {
            Part::Line => {
                // Ahead of where the player will be by the time that they are there.
                let me = &self.mechs[0];
                let ahead = (me.position.z + me.velocity.z.min(Fp::ZERO) - fp_int(330)).max(fp_int(-900));
                for (heavy, side) in HEAVIES.into_iter().zip([-1, 1]) {
                    // Not on top of what lies about there.
                    let places = [70, 120, 170, 220, 270].map(|out| Vec3Fp { x: fp_int(side * out), y: Fp::ZERO, z: ahead });
                    let start = places.into_iter().find(|start| self.is_open_water(*start)).unwrap_or(places[0]);
                    let battle = self.battle.as_mut().expect("a mission is a battle");
                    battle.starts[heavy] = (start, 0x8000);
                    self.mechs[heavy].down_ticks = 1;
                }
                // It holds no longer, and nobody comes to help.
                let ours = self.battle.iter_mut().flat_map(|battle| &mut battle.troops).filter(|troop| troop.side == 0);
                ours.for_each(|troop| troop.armor = troop.armor.min(fp_int(10)));
            }
            Part::Friend => self.send_the_friend(),
            _ => {}
        }
    }

    /// Whether nothing at all is over a place on the ground, or near enough to be in a full mech's way there.
    fn is_open_water(&self, at: Vec3Fp) -> bool {
        const ROOM: i32 = 24;
        let near = |solid: &Solid| {
            let (min, max) = (solid.min - Vec3Fp::ints(ROOM, 0, ROOM), solid.max + Vec3Fp::ints(ROOM, 0, ROOM));
            at.x > min.x && at.x < max.x && at.z > min.z && at.z < max.z
        };
        let waders = self.stand.iter().flat_map(|stand| &stand.crawlers);
        !self.arena.solids.iter().any(near) && !waders.into_iter().any(|crawler| crawler.is_near(crawler.frame().own(at), ROOM))
    }

    /// When the next surge comes, and how long it is from each to the next. Nothing is never.
    fn set_tide(&mut self, tide: Option<(u32, u32)>) {
        let Some(stand) = &mut self.stand else { return };
        stand.tide = tide.unwrap_or_default();
        Arc::make_mut(&mut self.arena).surge = tide.map(|(first, every)| Surge { first, every });
    }

    /// Has the next surge come so many ticks from now at most.
    fn hasten_the_tide(&mut self, within: u32) {
        let (tick, Some(surge)) = (self.tick, self.arena.surge) else { return };
        // Not while one is still running out.
        if surge.current(tick) == Current::Quiet && surge.next(tick) > tick + within {
            self.set_tide(Some((tick + within, surge.every)));
        }
    }

    fn landmark_at(&self, place: (i32, i32)) -> Option<usize> {
        self.arena.landmarks.iter().position(|landmark| landmark.blocks[0].middle().flat() == at(place))
    }

    /// What holds up the landmark that a siege gun rolls under, and whether that still stands. It is on the side of a tower
    /// that is away from the gun, so that whoever shoots at it has the gun behind it, and on top of a bridge.
    pub fn over_the_gun(&self, gun: usize) -> Option<(Vec3Fp, bool)> {
        let landmark = self.landmark_at(OVER[gun])?;
        let mark = &self.arena.landmarks[landmark];
        let base = &mark.blocks[0];
        let stands = matches!(self.wear(landmark).footing, Footing::Stands | Footing::Cracked);
        let from = Vec3Fp::ZERO.with_flat(base.middle().flat());
        let place = if mark.fate == Fate::Drops {
            from + Vec3Fp::up(base.max.y)
        } else {
            let away = (from.flat() - on(&ROADS[gun], long(&ROADS[gun])).0).normalized();
            from + Vec3Fp::up(base.min.y + mark.height() * 2 / 5).with_flat(away.scaled(fp_int(22)))
        };
        Some((place, stands))
    }

    /// How a last stand goes, if this is one.
    pub fn last_stand(&self) -> Option<&Stand> {
        self.stand.as_ref()
    }

    /// The numbers that light mechs go by.
    pub(crate) fn drill(&self) -> Tuning {
        let Some(stand) = &self.stand else { return self.tuning };
        let (speed, range) = stand.hurry();
        let tuning = &self.tuning;
        let troop_speed = tuning.troop_speed * speed / 100;
        // In a charge whoever carries a drum runs as fast as the rest, and a Stoker doesn't run at all.
        let charges = stand.part <= Part::Tide;
        let drum_speed = if charges { troop_speed } else { tuning.drum_speed * speed / 100 };
        Tuning {
            troop_speed,
            troop_range: tuning.troop_range * range / 100,
            drum_speed,
            drum_range: tuning.drum_range * range / 100,
            stoke_speed: if charges { tuning.stoke_speed } else { tuning.stoke_speed * speed / 100 },
            ..*tuning
        }
    }

    /// Whoever has just come down on them stays there with both hammers in the ground, for all to see.
    pub(crate) fn has_just_landed(&self) -> bool {
        const STANDS: u32 = 90;
        self.stand.as_ref().and_then(|stand| stand.landed).is_some_and(|landed| self.tick < landed + STANDS)
    }

    /// What the player does if they do nothing: they run along with everybody else.
    pub(crate) fn swept_along(&self, input: Input) -> Input {
        let idle = input.move_forward == 0 && input.move_right == 0 && input.buttons.0 == 0;
        let swept = self.stand.is_some() && self.tick < SWEPT && idle;
        if swept { Input { move_forward: 127, ..input } } else { input }
    }

    /// Whether light mechs of this side jump over the ring.
    pub(crate) fn knows_the_tide(&self, side: u8) -> bool {
        self.stand.is_none() || side == 0
    }

    /// One tick of all that a last stand has and other fights haven't, before anybody moves.
    pub(crate) fn roll_on(&mut self) {
        let Some(mut stand) = self.stand.take() else { return };
        let mut mission = self.mission.take().expect("a stand is a mission's");
        let decided = mission.outcome.is_some();
        self.drive_crawlers(&mut stand, &mut mission);
        self.roll_guns(&mut stand, &mut mission);
        if !decided {
            stand.cable = (stand.cable - self.bitten_off(&stand, &mission)).max(Fp::ZERO);
        }
        self.mission = Some(mission);
        self.stand = Some(stand);
        self.keep_to_their_time();
        self.push_out_of_the_way();
    }

    /// What the cable lost in the last tick.
    fn bitten_off(&self, stand: &Stand, mission: &Mission) -> Fp {
        /// How far from the middle of it a beam still counts.
        const NEAR: Fp = fp_int(34);
        let tuning = &self.tuning;
        let first = self.first_fixture();
        let cutting = stand.crawlers.iter().filter(|crawler| crawler.cuts && crawler.blown.is_none()).count();
        let burns = mission.rays.iter().filter(|ray| {
            let siege = mission.fixtures[ray.gun - first].kind == FixtureKind::Breaker;
            siege && ray.warning.is_none() && ray.to.x.abs().max(ray.to.z.abs()) < NEAR
        });
        let burnt = tuning.stand_bite / i32::from(FixtureKind::BREAKER_BURNS) * burns.count() as i32;
        let late = stand.part == Part::Lift && self.tick - stand.since > u32::from(ticks(tuning.stand_waits));
        per_tick(tuning.stand_cuts * cutting as i32) + burnt + if late { per_tick(tuning.stand_frays) } else { Fp::ZERO }
    }

    fn drive_crawlers(&self, stand: &mut Stand, mission: &mut Mission) {
        /// How fast they come up to where they wait.
        const CREEPS: Fp = fp_int(12);
        /// Ticks from one setting out to the next.
        const APART: u32 = 9 * 60;
        let since = self.tick - stand.since;
        for (index, crawler) in stand.crawlers.iter_mut().enumerate() {
            let (lane, whole) = (&LANES[index], long(&LANES[index]));
            let waits = long(&lane[..=WAITS]);
            let goes = stand.part > Part::Crawlers || (stand.part == Part::Crawlers && since >= index as u32 * APART);
            let speed = match () {
                () if crawler.blown.is_some() || crawler.along >= whole => Fp::ZERO,
                () if goes => self.tuning.stand_crawl,
                () if crawler.along < waits => CREEPS,
                () => Fp::ZERO,
            };
            crawler.along = (crawler.along + per_tick(speed)).min(whole);
            crawler.cuts = crawler.along >= whole;
            let (at, way) = on(lane, crawler.along);
            crawler.yaw = if self.tick == 0 { yaw_of(way) } else { turn_toward(crawler.yaw, yaw_of(way), 30) };
            let to = Vec3Fp::ZERO.with_flat(at);
            crawler.velocity = way_of(to - crawler.at);
            crawler.at = to;
            let frame = crawler.frame();
            for (fixture, place) in [(index, MAST), (FIRST_BOW + index, BOW)] {
                let fixture = &mut mission.fixtures[fixture];
                (fixture.position, fixture.velocity, fixture.yaw) = (frame.place(place), crawler.velocity, crawler.yaw);
            }
        }
    }

    fn roll_guns(&self, stand: &mut Stand, mission: &mut Mission) {
        const CREEPS: Fp = fp_int(9);
        const ROLLS: Fp = fp_int(62);
        /// Ticks from the first to the second.
        const APART: u32 = 9 * 60;
        for (index, road) in ROADS.iter().enumerate() {
            let gun: &mut Fixture = &mut mission.fixtures[FIRST_GUN + index];
            if !gun.standing() {
                gun.velocity = Vec3Fp::ZERO;
                // Nothing has to come down on it any more.
                mission.fixtures[FIRST_STAY + index].shut = true;
                continue;
            }
            let (whole, waits) = (long(road), long(&road[..=WAITS]));
            let goes = stand.part == Part::Guns && self.tick - stand.since >= index as u32 * APART;
            let along = &mut stand.rolls[index];
            let speed = if goes { ROLLS.min(whole - *along + fp_int(6)) } else { CREEPS };
            *along = (*along + per_tick(speed)).min(if goes || *along > waits { whole } else { waits });
            let (at, _) = on(road, *along);
            let high = self.arena.deck_under(at, fp_int(16)).unwrap_or(Fp::ZERO);
            let to = Vec3Fp::up(high).with_flat(at);
            gun.velocity = way_of(to - gun.position);
            gun.position = to;
            gun.yaw = yaw_of(-at);
            let there = goes && *along >= whole;
            // From behind its shield.
            gun.shut = false;
            if there {
                gun.shoot_at(Vec3Fp::up(MARK), &self.tuning);
            }
            // Its breech is the only thing about it that can be hurt.
            gun.shut = !gun.is_open();
            let stay = &mut mission.fixtures[FIRST_STAY + index];
            if let Some((mark, stands)) = self.over_the_gun(index) {
                stay.position = mark;
                stay.shut = !(there && stands);
            }
        }
    }

    /// Nobody is there before their time, or after it.
    fn keep_to_their_time(&mut self) {
        let Some(part) = self.stand.as_ref().map(|stand| stand.part) else { return };
        for heavy in HEAVIES {
            let mech = &mut self.mechs[heavy];
            // They come once.
            if part >= Part::Line && mech.alive() || part == Part::Line {
                continue;
            }
            // Whoever is still seen getting away takes longer than anybody else to come back, but nobody takes as long as that.
            let falls = part == Part::Friend && mech.down_ticks < AWAY - 1;
            mech.down_ticks = AWAY;
            if falls && self.mechs[0].alive() {
                let whole = self.rigs[0].body.armor_max;
                self.mechs[0].armor = (self.mechs[0].armor + self.tuning.target_repair).min(whole);
            }
        }
        let decided = self.mission.as_ref().is_some_and(|mission| mission.outcome.is_some());
        let Some(battle) = &mut self.battle else { return };
        let each = (battle.troops.len() / 2).max(1);
        for (index, troop) in battle.troops.iter_mut().enumerate().filter(|(_, troop)| troop.down_ticks > 0) {
            let late = part == Part::Charge || decided || index % each >= part.most(troop.side);
            if late {
                // The wrecks of the charge lie there until it is over. Later there is more to draw, and each is gone
                // after a while.
                let least = if part == Part::Charge || decided { AWAY } else { GONE };
                troop.down_ticks = troop.down_ticks.max(least);
            }
        }
    }

    /// Light mechs go round what is as large as a house and moves, and nobody goes through a siege gun.
    fn push_out_of_the_way(&mut self) {
        /// Metres in a tick at most: whoever comes down on top of one slides off it.
        const SLIDES: Fp = fp_int(6);
        self.keep_off_the_guns();
        let Some(stand) = &self.stand else { return };
        let Some(battle) = &mut self.battle else { return };
        let (wide, long, high) = WIDE;
        for troop in battle.troops.iter_mut().filter(|troop| troop.alive() && troop.position.y < high) {
            for crawler in &stand.crawlers {
                let frame = crawler.frame();
                let own = frame.own(troop.position);
                let room = troop.kind.size().radius;
                let (deep, far) = (fp_int(wide) + room - own.x.abs(), fp_int(long) + room - own.z.abs());
                if deep <= 0 || far <= 0 {
                    continue;
                }
                let side = |of: Fp| if of < 0 { Fp::NEG_ONE } else { Fp::ONE };
                let out = if deep < far {
                    Vec3Fp { x: side(own.x) * deep.min(SLIDES), ..Vec3Fp::ZERO }
                } else {
                    Vec3Fp { z: side(own.z) * far.min(SLIDES), ..Vec3Fp::ZERO }
                };
                troop.position = troop.position + frame.way(out);
            }
        }
    }

    /// What a surge does here besides striking full mechs: `front` is how far its ring has got, and `before` where
    /// everybody was a tick ago.
    pub(crate) fn drown(&mut self, front: Fp, before: &[Vec3Fp]) {
        if self.stand.is_none() {
            return;
        }
        let behind = front - fp_int(Surge::PACE);
        let light = self.mechs.len()..self.first_fixture();
        for (unit, was) in light.clone().zip(&before[light]) {
            let there = self.unit(unit);
            if !there.alive || there.side == 0 || there.position.y >= Surge::CLEAR || self.arrives(unit) {
                continue;
            }
            // Those at a run can cross it the other way within a tick.
            let (now, was) = (there.position.flat().length(), was.flat().length());
            if now.max(was) >= behind && now.min(was) < front {
                self.tell(unit, EventKind::Shocked { damage: self.tuning.troop_armor });
                self.hurt(unit, unit, Fp::MAX, Fp::ZERO, Vec2Fp::ZERO);
            }
        }
        for index in 0..CRAWLERS {
            let mast = self.fixtures().get(index).is_some_and(Fixture::standing);
            let Some(crawler) = self.stand.as_ref().map(|stand| &stand.crawlers[index]) else { return };
            let far = crawler.at.flat().length();
            // Even one that has just been driven over it.
            if !mast && crawler.blown.is_none() && far < front && far > front - fp_int(Surge::PACE * 4) {
                self.blow_the_crawler(index);
            }
        }
    }

    fn blow_the_crawler(&mut self, index: usize) {
        const REACH: Fp = fp_int(130);
        let (tick, bow) = (self.tick, self.first_fixture() + FIRST_BOW + index);
        let Some(stand) = &mut self.stand else { return };
        let crawler = &mut stand.crawlers[index];
        (crawler.blown, crawler.velocity) = (Some(tick), Vec3Fp::ZERO);
        let at = crawler.at + Vec3Fp::up(fp_int(24));
        self.tell(0, EventKind::CrawlerBlew { crawler: index, at });
        self.hurt(bow, bow, Fp::MAX, Fp::ZERO, Vec2Fp::ZERO);
        let (damage, impact) = (self.tuning.stand_blast, self.tuning.stagger_limit);
        self.blast_units(at, REACH, damage, impact, fp_int(90), 0, None);
        // It counts as one of the things that had to be destroyed.
        let whole = self.rigs[0].body.armor_max;
        if self.mechs[0].alive() {
            self.mechs[0].armor = (self.mechs[0].armor + self.tuning.stand_repair).min(whole);
        }
    }

    /// After everybody has moved: what falls on the siege guns, who has landed, and where the lift is.
    pub(crate) fn stand_fast(&mut self) {
        let Some(stand) = &self.stand else { return };
        let (part, landed) = (stand.part, stand.landed);
        self.drop_it_on_them();
        self.crush_the_guns();
        // The cable answers as soon as there is a way in.
        let open = |index: usize| self.stand.as_ref().is_some_and(|stand| stand.crawlers[index].blown.is_none());
        if part == Part::Crawlers && (0..CRAWLERS).any(|index| !self.fixtures()[index].standing() && open(index)) {
            self.hasten_the_tide(ANSWERS);
        }
        if part == Part::Friend && landed.is_none() && !self.arrives(FRIEND) && self.mechs[FRIEND].alive() {
            self.come_down_hard();
        }
        self.go_up_the_cable();
    }

    /// What has lost its stays goes down, and right on what stands beside it or under it.
    fn drop_it_on_them(&mut self) {
        for (index, over) in OVER.into_iter().enumerate() {
            let fixtures = self.fixtures();
            let (gun, holds) = (fixtures[FIRST_GUN + index].position.flat(), fixtures[FIRST_STAY + index].standing());
            let Some(landmark) = self.landmark_at(over).filter(|_| !holds && self.over_the_gun(index).is_some_and(|(_, up)| up))
            else {
                continue;
            };
            let way = gun - at(over);
            // The bridge goes straight down, whatever the way.
            self.fell(0, landmark, if way.length() < 1 { Vec2Fp::new(Fp::ZERO, Fp::NEG_ONE) } else { way.normalized() });
        }
    }

    /// Nothing gets out from under a tower that weighs a thousand tons, and least of all a gun.
    fn crush_the_guns(&mut self) {
        let landing: Vec<_> = self.ruins.toppling.iter().filter(|one| one.left <= 1).map(|one| (one.lane, one.by)).collect();
        for (lane, by) in landing {
            for index in 0..GUNS {
                let gun = &self.fixtures()[FIRST_GUN + index];
                let (own, wide) = (lane.own(gun.position.flat()), gun.unit().size.radius);
                let under = own.x > -wide && own.x < lane.long + wide && own.z.abs() < lane.half + wide;
                if gun.standing() && under {
                    self.break_the_gun(index, by.into());
                }
            }
        }
    }

    fn break_the_gun(&mut self, index: usize, by: usize) {
        let unit = self.first_fixture() + FIRST_GUN + index;
        let Some(mission) = &mut self.mission else { return };
        mission.fixtures[FIRST_GUN + index].break_open();
        self.hurt(unit, by, Fp::MAX, Fp::ZERO, Vec2Fp::ZERO);
    }

    /// He comes down between the player and the nearer of the two.
    fn send_the_friend(&mut self) {
        let me = self.mechs[0].position;
        let foes = HEAVIES.map(|heavy| self.mechs[heavy].position);
        let near = foes.into_iter().min_by_key(|foe| (*foe - me).length()).expect("there are two");
        let way = (near - me).flat();
        let way = if way.length() < 1 { forward(self.mechs[0].aim_yaw) } else { way.normalized() };
        let far = (near - me).flat().length();
        // Beside them, not on top of them, and in front of the player.
        let spot = me.flat() + way.scaled((far - fp_int(26)).clamp(fp_int(40), fp_int(150)));
        let inside = self.arena.half - fp_int(60);
        let yaw = yaw_of(way);
        let aside = |off: i32| {
            let spot = spot + Vec2Fp::new(-way.z, way.x).scaled(fp_int(off));
            let spot = Vec2Fp::new(spot.x.clamp(-inside, inside), spot.z.clamp(-inside, inside));
            let high = self.arena.deck_under(spot, me.y + fp_int(40)).unwrap_or(Fp::ZERO);
            Vec3Fp::up(high).with_flat(spot)
        };
        // Or a little beside that, where something stands over it and there is no way down.
        let spots = [0, 40, -40, 80, -80, 120, -120, 160, -160].map(aside);
        let speed = Vec3Fp::up(fp_int(-140));
        let (to, from) = spots
            .into_iter()
            .find_map(|to| self.come_flying(FRIEND, to, yaw, speed).map(|from| (to, Some(from))))
            .unwrap_or((spots[0], None));
        // Whoever is expected, or else whoever was put there.
        let loadout = self.replacement(FRIEND).map_or(self.mechs[FRIEND].loadout, |(loadout, _)| loadout);
        self.mechs[FRIEND] = Mech::with_loadout(to, yaw, &self.tuning, loadout);
        // It stayed in the ship that burned.
        self.mechs[FRIEND].lost.left = true;
        // Out of the sky behind the player.
        if let Some(from) = from {
            (self.mechs[FRIEND].position, self.mechs[FRIEND].grounded) = (from, false);
        }
        self.tell(FRIEND, EventKind::Respawned);
    }

    /// Both hammers into the ground: light mechs near it are gone, and the two who broke the line reel.
    fn come_down_hard(&mut self) {
        const REACH: Fp = fp_int(120);
        let (tick, at) = (self.tick, self.mechs[FRIEND].position);
        if let Some(stand) = &mut self.stand {
            stand.landed = Some(tick);
        }
        self.tell(FRIEND, EventKind::Slams { at });
        for unit in self.mechs.len()..self.first_fixture() {
            let there = self.unit(unit);
            let off = there.position - at;
            if there.alive && there.side == 1 && off.length_squared() < wide_mul(REACH, REACH) {
                self.hurt(unit, FRIEND, Fp::MAX, Fp::ZERO, off.flat().normalized().scaled(fp_int(60)));
            }
        }
        for heavy in HEAVIES {
            // However far off they are: the whole plain shakes.
            let off = self.mechs[heavy].position - at;
            if self.mechs[heavy].alive() {
                let (damage, limit) = (self.tuning.stand_slam, self.rigs[heavy].body.stagger_limit);
                self.hurt(heavy, FRIEND, damage, limit, off.flat().normalized().scaled(fp_int(70)));
            }
        }
    }

    /// Whether this is whoever leads the other side, on the way in. What is left of the line shoots at them from all sides,
    /// and nobody would see them for that.
    pub(crate) fn leads_them_in(&self, mech: usize) -> bool {
        self.stand.is_some() && self.comes_in(mech).is_some()
    }

    /// What gets through to a full mech here, and what it keeps of its armor whatever comes: nobody falls before their
    /// time.
    pub(crate) fn holds_on(&self, victim: usize, damage: Fp) -> Option<(Fp, Fp)> {
        let stand = self.stand.as_ref()?;
        let share = match (victim, stand.part) {
            (FRIEND, _) => 30,
            (0, Part::Line) => 30,
            (0, Part::Friend) if stand.landed.is_none() => 30,
            (0, _) => 0,
            (_, Part::Line) => 55,
            _ => 0,
        };
        let kept = self.rigs[victim].body.armor_max / 100 * share;
        // The two of them have somebody else to think of by then.
        let gets = if (victim, stand.part) == (0, Part::Friend) { mul(damage, self.tuning.stand_shared / 100) } else { damage };
        Some((gets, kept.min(self.mechs[victim].armor)))
    }

    /// Whether what a goal of it asks for is done.
    pub(crate) fn stood(&self, part: Part) -> bool {
        let (Some(stand), me) = (&self.stand, &self.mechs[0]) else { return false };
        let since = self.tick - stand.since;
        let ran = |seconds: Fp| since >= u32::from(ticks(seconds));
        let tuning = &self.tuning;
        match part {
            Part::Charge => since > SWEPT && fp_int(me.kills.into()) >= tuning.stand_breaks || ran(tuning.stand_charge),
            // Once the ring is past the last of them.
            Part::Tide => since > Part::Tide.tide().map_or(0, |(first, _)| first) + 200,
            Part::Crawlers => stand.crawlers.iter().all(|crawler| crawler.blown.is_some_and(|blown| self.tick > blown + 50)),
            Part::Guns => {
                self.fixtures()[FIRST_GUN..FIRST_STAY].iter().all(|gun| !gun.standing()) && self.ruins.toppling.is_empty()
            }
            Part::Line => {
                let low = me.armor < self.rigs[0].body.armor_max / 100 * 45;
                low && since > 7 * 60 || ran(tuning.stand_line)
            }
            Part::Friend => stand.landed.is_some() && HEAVIES.iter().all(|heavy| !self.mechs[*heavy].alive()),
            Part::Lift => me.grounded && self.is_on_the_lift(),
        }
    }

    fn is_on_the_lift(&self) -> bool {
        let Some(stand) = &self.stand else { return false };
        let off = self.mechs[0].position - stand.lift;
        off.x.abs() < PLATE && off.z.abs() < PLATE && off.y > -1 && off.y < 6
    }

    /// Whether the cable is gone.
    pub(crate) fn is_cut_down(&self) -> bool {
        self.stand.as_ref().is_some_and(|stand| stand.cable == 0)
    }

    /// All the cable has left runs out over the plain at once, and the lift goes.
    pub(crate) fn give_all(&mut self) {
        let tick = self.tick;
        self.set_tide(Some((tick + 75, 1_000_000)));
    }

    /// The lift on its way up, with whoever is on it.
    fn go_up_the_cable(&mut self) {
        let won = self.mission.as_ref().is_some_and(|mission| mission.outcome == Some(Outcome::Won));
        let Some(stand) = self.stand.as_mut().filter(|_| won) else { return };
        let ended = self.mission.as_ref().map_or(0, |mission| mission.ended);
        if self.tick < ended + 40 || stand.lift.y > UP_THERE {
            return;
        }
        stand.rises = (stand.rises + per_tick(LIFTS)).min(TOP_SPEED);
        let rises = per_tick(stand.rises);
        stand.lift.y += rises;
        // In to the cable once it is over the works.
        if stand.lift.y > 150 && stand.lift.z > ALONGSIDE {
            stand.lift.z = (stand.lift.z - rises / 2).max(ALONGSIDE);
        }
        let (lift, speed) = (stand.lift, stand.rises);
        let mech = &mut self.mechs[0];
        if mech.alive() {
            mech.position = lift;
            (mech.velocity, mech.grounded) = (Vec3Fp::ZERO, true);
            mech.burn_ticks = 0;
        }
        let _ = speed;
    }

    /// Whether the player is on the way up, and nothing that happens down there is theirs any more.
    pub(crate) fn rides_the_lift(&self) -> bool {
        self.stand.is_some() && self.mission.as_ref().is_some_and(|mission| mission.outcome == Some(Outcome::Won))
    }

    /// What of a last stand is the one to do now.
    pub fn stand_part(&self) -> Option<Part> {
        match self.mission.as_ref()?.goal()?.objective {
            Objective::Stand(part) => Some(part),
            _ => None,
        }
    }
}

/// The speed that goes so far in a tick.
fn way_of(step: Vec3Fp) -> Vec3Fp {
    // The first time it is put there, and that is no speed.
    if step.length() > 20 { Vec3Fp::ZERO } else { step.scaled(fp_int(60)) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mission::MissionKind;

    /// Nothing that a crawler or a siege gun couldn't go over stands in its way.
    #[test]
    fn every_lane_is_clear() {
        let arena = crate::Place::Moorings.arena();
        let check = |lane: &[(i32, i32)], half: i32, high: i32, name: &str| {
            let whole = long(lane).to_num::<i32>();
            for along in (0..=whole).step_by(10) {
                let (at, _) = on(lane, fp_int(along));
                for solid in arena.solids.iter().filter(|solid| solid.max.y > high && solid.min.y < 60) {
                    let gap = solid.nearest(at) - at;
                    assert!(gap.length() >= half - 4, "{name} at {at:?} runs into {solid:?}");
                }
            }
        };
        LANES.iter().enumerate().for_each(|(index, lane)| check(lane, 34, 16, &format!("crawler {index}")));
        ROADS.iter().enumerate().for_each(|(index, road)| check(road, 32, 8, &format!("gun {index}")));
    }

    /// Nothing is between where they come to stand and the cable, or they would be no danger to it.
    #[test]
    fn siege_guns_see_the_cable() {
        let mut world = World::for_mission(MissionKind::Rearguard, Tuning::default(), Loadout::default(), Loadout::default());
        world.mission.as_mut().unwrap().goal = Part::Guns as usize;
        world.begin_part(Part::Guns);
        while world.last_stand().unwrap().cable == 100 {
            world.mechs[0].armor = fp_int(2_000);
            world.step(&[Input::default(); 4]);
            assert!(world.tick < 60 * 60, "{:?}", world.mission.unwrap().rays);
        }
        let hit = world.mission.as_ref().unwrap().rays.iter().map(|ray| (ray.gun, ray.to)).collect::<Vec<_>>();
        println!("{hit:?}");
        for (index, road) in ROADS.iter().enumerate() {
            let gun = Vec3Fp::up(fp_int(46)).with_flat(on(road, long(road)).0);
            let touch =
                world.first_touch(gun, Vec3Fp::up(MARK) - gun).map(|(share, _)| gun + (Vec3Fp::up(MARK) - gun).scaled(share));
            assert!(touch.is_some_and(|at| at.x.abs() < 30 && at.z.abs() < 30), "gun {index} hits {touch:?}");
        }
    }

    #[test]
    fn a_lane_leads_from_one_end_to_the_other() {
        for lane in &LANES {
            assert_eq!(on(lane, Fp::ZERO).0, at(lane[0]));
            assert!((on(lane, long(lane)).0 - at(lane[4])).length() < 1);
        }
    }
}
