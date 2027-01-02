//! A rocket that has to get into space: what its hull can still take, where it is on its way up, and what comes
//! for it.
//!
//! On its pad it stands in an arena like any other. When it lifts off, the ground is taken out of that arena and only
//! the rocket is left: the world goes by, and it stays where it is. So whoever isn't on it sinks as fast as it climbs,
//! and the ground with them, until they catch it on their afterburner. Its thrust holds whoever is on its decks there as
//! weight does, until the engines go out. Then everybody floats.
//!
//! All four arenas are made when the mission is, so that going from one to the next takes no time at all.

use crate::arena::Arena;
use crate::fixtures::{Fixture, FixtureKind};
use crate::math::{Fp, Vec2Fp, Vec3Fp, cos_sin, fp_int, mul, per_tick, ticks, yaw_of};
use crate::mech::{self, Mech};
use crate::mission::{Mission, Objective, Outcome};
use crate::places::spaceport::{self, ABOARD, DECKS, GUNSHIPS, Of, RAIDERS, Stage, TRACKS};
use crate::props::PropKind;
use crate::troops::TroopKind::{self, Garfish, Grouper, Skate};
use crate::tuning::Tuning;
use crate::world::{Checksum, EventKind, World};
use std::sync::Arc;

/// What a goal of such a mission begins with.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Step {
    /// A flight of raiders comes in over the desert.
    Raids,
    /// A ship far up in space burns its way to the rocket, and its engines light.
    Torches,
    /// It goes, and burns whatever is left on the ground. Nobody waits for the player.
    LiftsOff,
    /// The player is on it.
    Caught,
    /// Its boosters are spent and fall away.
    DropsBoosters,
    /// The first stage goes as well, and with its engines out nothing has any weight. The ship is right ahead.
    Floats,
}

/// How a launch is going.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Launch {
    /// What the rocket still takes, and what it took at first.
    pub hull: Fp,
    pub whole: Fp,
    /// The ticks that all of this happened in.
    pub raided: Option<u32>,
    pub torched: Option<u32>,
    pub ignited: Option<u32>,
    pub lifted: Option<u32>,
    /// The player was too slow for it, and it throttled back.
    pub missed: Option<u32>,
    pub caught: Option<u32>,
    pub staged: Option<u32>,
    pub floats: Option<u32>,
    /// How fast it climbs, in metres a second, and how far it has come, in metres of which 65,536 are one.
    pub speed: Fp,
    way: i64,
    /// Where the beam from space meets the ground, and since when it goes astray, if it does.
    pub torch: Option<Vec3Fp>,
    pub astray: Option<u32>,
    /// What the player stood on as it lifted off, which is as high over the ground as it was.
    stood: Vec3Fp,
    pub(crate) stage: Stage,
    /// The place on the ground, in the chase, on the way and in space. They never change.
    arenas: [Arc<Arena>; 4],
}

/// How many of the fixtures stand for the rocket. They are the first.
const PARTS: usize = 3;
const FIRST_RAIDER: usize = PARTS + TRACKS.len();
const SPOTTER: usize = FIRST_RAIDER + RAIDERS;
const FIRST_GUNSHIP: usize = SPOTTER + 1;
/// The first of those that are on the ship.
const FIRST_ABOARD: usize = FIRST_GUNSHIP + GUNSHIPS;
/// Ticks from one siege gun's start to the next.
const APART: u32 = 4 * 60;
/// How fast they crawl.
const CRAWLS: Fp = fp_int(44);
/// How far from the rocket's middle gunships stay, and those whose turn it is to fire, and how fast they get there.
const OFF: Fp = fp_int(240);
const NEAR: Fp = fp_int(168);
/// Ticks from one beam of a gunship to its next.
const TURN: u32 = 380;
const GUNSHIP_SPEED: Fp = fp_int(170);
/// Feet this low, and the exhaust has whoever that is: under the lowest deck, and then under the next.
const CAUGHT: [i32; 2] = [70, 400];
/// Where the beam from space comes down, and how fast it goes from there to the rocket.
const COMES_DOWN: Vec3Fp = Vec3Fp::ints(-820, 0, -760);
const TORCH_SPEED: Fp = fp_int(92);
/// How far from it everything burns, and ticks from its first glow to that.
const TORCH_REACH: Fp = fp_int(48);
pub const TORCH_WARNS: u32 = 75;
/// Ticks in which it goes out over the desert once nobody shows it the way.
pub const TORCH_FADES: u32 = 110;
/// How far under the lowest deck whoever chases it has lost it.
const LOST_IT: i32 = 1_900;
/// How fast the front of its blast goes over the desert as it leaves, and what that does to somebody close by.
const FRONT: Fp = fp_int(330);
const THROWS: Fp = fp_int(150);
/// This near the middle of the rocket and over its lowest deck they have caught it.
const WITHIN: i32 = 250;
/// So long after the last one who could have stopped it is gone, it lights its engines.
const AT_EASE: u32 = 90;
/// Light mechs on each side, by five to a squad, and the first of the other side's that goes for the rocket all the way.
pub(crate) const FOES: usize = 15;
const HUNTERS: usize = FOES + 10;
/// Who comes out of the ship in space: two squads for the player, and one for what is left of the rocket.
#[rustfmt::skip]
const FROM_THE_SHIP: [TroopKind; FOES] = [
    Garfish, Garfish, Grouper, Garfish, Garfish,
    Garfish, Garfish, Grouper, Garfish, Garfish,
    Garfish, Garfish, Grouper, Garfish, Garfish,
];
/// This far from its middle nothing of that deck is over anybody's head, at its corners either.
const CLEAR_OF_IT: i32 = 184;

impl Launch {
    pub(crate) fn new(tuning: &Tuning) -> Self {
        Self {
            hull: tuning.rocket_armor,
            whole: tuning.rocket_armor,
            raided: None,
            torched: None,
            ignited: None,
            lifted: None,
            missed: None,
            caught: None,
            staged: None,
            floats: None,
            speed: Fp::ZERO,
            way: 0,
            torch: None,
            astray: None,
            stood: Vec3Fp::ZERO,
            stage: Stage::Ground,
            arenas: [Stage::Ground, Stage::Chase, Stage::Climb, Stage::Orbit].map(|stage| Arc::new(spaceport::arena(stage))),
        }
    }

    /// Kilometres from the ground.
    pub fn height(&self) -> Fp {
        Fp::from_bits((self.way / 1_000) as i32)
    }

    /// Metres from the ground, for as long as that is a number that fits.
    fn metres(&self) -> Fp {
        Fp::from_bits(self.way.min(i64::from(fp_int(30_000).to_bits())) as i32)
    }

    /// How fast it is a tick later. It rises slowly at first, and then faster and faster.
    fn next_speed(&self, tick: u32, tuning: &Tuning) -> Fp {
        /// It is nearly in orbit by then, and gets no faster.
        const MOST: Fp = fp_int(2_300);
        let since = |tick_of: Option<u32>| tick_of.map(|then| Fp::from_num(tick.saturating_sub(then).min(200 * 60)) / 60);
        let Some(up) = since(self.lifted) else { return Fp::ZERO };
        if self.floats.is_some() {
            return self.speed;
        }
        if let Some(caught) = since(self.caught) {
            return (self.speed + per_tick(fp_int(12) + caught * 4 / 5)).min(MOST);
        }
        if self.missed.is_some() && !self.has_left_for_good(tick, tuning) {
            return (self.speed - per_tick(fp_int(100))).max(tuning.chase_slow);
        }
        let up = up.min(fp_int(60));
        mul(up * 11 / 2, up).min(tuning.chase_speed).max(self.speed)
    }

    /// Whether it has waited for the player for as long as it can.
    fn has_left_for_good(&self, tick: u32, tuning: &Tuning) -> bool {
        self.missed.is_some_and(|missed| tick - missed > u32::from(ticks(tuning.chase_again)))
    }

    /// How far it is from here onto its lowest deck.
    pub(crate) fn away(&self, at: Vec3Fp) -> Fp {
        let off = Vec3Fp::up(fp_int(DECKS[0])).with_flat(at.flat().normalized().scaled(fp_int(ABOARD))) - at;
        off.length()
    }

    /// Whether everybody flies: in space, and beside the rocket on its way.
    pub(crate) fn flies(&self) -> bool {
        self.stage != Stage::Ground
    }

    /// The lowest deck that is still there.
    fn lowest(&self) -> i32 {
        DECKS[usize::from(self.staged.is_some())]
    }

    /// Whether a place is on the rocket, at this height or higher.
    pub fn aboard(&self, at: Vec3Fp, height: i32) -> bool {
        at.x.abs().max(at.z.abs()) < ABOARD && at.y > height - 3
    }

    /// Adds everything that can change a later step. Taken apart by name, so that a new field does not
    /// compile until it is added here.
    pub(crate) fn add_to(&self, sum: &mut Checksum) {
        let Self {
            hull,
            whole,
            raided,
            torched,
            ignited,
            lifted,
            missed,
            caught,
            staged,
            floats,
            speed,
            way,
            torch,
            astray,
            stood,
            stage,
            arenas: _,
        } = self;
        sum.fp(*hull);
        sum.fp(*whole);
        sum.add(*stage as i64);
        for tick in [raided, torched, ignited, lifted, missed, caught, staged, floats, astray] {
            sum.add(tick.map_or(-1, i64::from));
        }
        sum.fp(*speed);
        sum.add(*way);
        sum.vec3(*stood);
        if let Some(torch) = torch {
            sum.vec3(*torch);
        }
    }
}

impl World {
    /// How the launch is going, if the mission is one.
    pub fn rocket(&self) -> Option<&Launch> {
        self.mission.as_ref()?.launch.as_ref()
    }

    /// Whether nothing on the ground stands between this place and the pad with the rocket on it.
    pub fn sees_the_pad(&self, from: Vec3Fp) -> bool {
        let Some(launch) = self.rocket() else { return false };
        let site = &launch.arenas[Stage::Ground as usize];
        let out = from.flat().normalized();
        let sees = |(side, high): (i32, i32)| {
            let to = Vec3Fp::up(fp_int(high)).with_flat(Vec2Fp::new(-out.z, out.x).scaled(fp_int(side)));
            // As far as the tower beside it.
            site.in_sight(&self.props, from, to + (from - to).normalized().scaled(fp_int(220)))
        };
        [(-150, 90), (0, 90), (150, 90), (0, 300)].into_iter().all(sees)
    }

    /// Ticks until the rocket leaves, from the first attack on it on.
    pub fn until_liftoff(&self) -> u32 {
        let Some(mission) = &self.mission else { return 0 };
        let goals = mission.kind.goals().iter().enumerate().skip(mission.goal);
        let still = goals.take_while(|(_, goal)| goal.step != Some(Step::LiftsOff));
        let whole: u32 = still.filter_map(|(_, goal)| Some(u32::from(ticks((goal.lasts?)(&self.tuning))))).sum();
        whole.saturating_sub(self.tick - mission.since)
    }

    /// Whether light mechs fly here instead of walking.
    pub(crate) fn light_ones_fly(&self) -> bool {
        self.arena.space.is_some() || self.rocket().is_some_and(Launch::flies)
    }

    /// The units that light mechs may go for: everybody but what stands fixed, and the rocket, which is the first of that.
    pub(crate) fn sought(&self) -> usize {
        if self.contest.is_some() {
            return self.crowd();
        }
        self.first_fixture() + if self.rocket().is_some() { PARTS } else { 0 }
    }

    /// Where the light mechs of a side come from, and which way they face.
    pub(crate) fn comes_from(&self, side: usize, flies: bool) -> (Vec3Fp, u16) {
        /// So much nearer to the rocket those come down that fly over the desert to it.
        const NEARER: Fp = fp_int(470);
        if let Some(stand) = &self.stand {
            return stand.comes_from(side);
        }
        let (from, yaw) = self.posts_of_the_light_ones(side).unwrap_or(self.arena.spawns[side]);
        if flies && side == 1 && self.rocket().is_some_and(|launch| launch.stage == Stage::Ground) {
            return (from.with_flat(from.flat() + mech::forward(yaw).scaled(NEARER)), yaw);
        }
        if self.rocket().is_none_or(|launch| !matches!(launch.stage, Stage::Chase | Stage::Climb)) || side == 0 {
            return (from, yaw);
        }
        // Another side of the rocket for every wave, a little lower than whoever defends it.
        let (cos, sin) = cos_sin((self.tick / 480).wrapping_mul(0x5A00) as u16);
        let out = Vec2Fp::new(sin, -cos);
        let low = fp_int(self.rocket().map_or(0, Launch::lowest));
        (Vec3Fp::up(self.mechs[0].position.y.max(low) - fp_int(30)).with_flat(out.scaled(fp_int(330))), yaw_of(-out))
    }

    /// Where whoever is to be at `to` comes from, if a launch has a place for that: up from below along with the
    /// rocket, and later out of the gate under the ship.
    pub(crate) fn door(&self, to: Vec3Fp) -> Option<Vec3Fp> {
        match self.rocket()?.stage {
            Stage::Ground | Stage::Chase => None,
            Stage::Climb => Some(to + Vec3Fp::up(fp_int(-820)).with_flat(to.flat().normalized().scaled(fp_int(260)))),
            Stage::Orbit => Some(spaceport::GATE),
        }
    }

    /// Whether a launch is over, one way or the other: nobody is hurt any more, as the fire has them all.
    pub(crate) fn flight_is_over(&self) -> bool {
        self.mission.as_ref().is_some_and(|mission| mission.launch.is_some() && mission.outcome.is_some())
    }

    /// Takes something off the rocket's hull, unless the player is still after it and can't do anything about that.
    /// On an easier level it counts less. The player's own share isn't used here: that one goes up to make a fight harder,
    /// and a rocket that breaks sooner would only make it shorter.
    pub(crate) fn hurt_rocket(&mut self, damage: Fp) {
        let share = self.mission.as_ref().map_or(100, |mission| [50, 75, 100][mission.level as usize]);
        let damage = mul(damage, fp_int(share) / 100);
        if let Some(mission) = &mut self.mission
            && mission.outcome.is_none()
            && let Some(launch) = &mut mission.launch
            && launch.stage != Stage::Chase
        {
            launch.hull = (launch.hull - damage).max(Fp::ZERO);
        }
    }

    /// Whether this prop is a piece of the rocket or of what holds it.
    pub(crate) fn is_rocket(&self, prop: usize) -> bool {
        self.rocket().is_some()
            && self
                .standing_sections()
                .take_while(|(first, ..)| *first <= prop)
                .last()
                .is_some_and(|(first, section, _)| prop < first + section.count() && Of::section(section) != Of::Ship)
    }

    /// What comes with a goal that has just begun.
    pub(crate) fn take_step(&mut self, step: Step) {
        let tick = self.tick;
        // What nothing else holds up from now on.
        let me = &self.mechs[0];
        let stood = if me.grounded { me.position } else { me.position.with_flat(me.position.flat()) - Vec3Fp::up(me.position.y) };
        if step == Step::LiftsOff {
            self.leave_the_ground();
        }
        let Some(mut mission) = self.mission.take() else { return };
        let Some(launch) = &mut mission.launch else {
            self.mission = Some(mission);
            return;
        };
        if step != Step::LiftsOff {
            launch.hull = (launch.hull + self.tuning.rocket_repair).min(launch.whole);
        }
        let before = launch.stage;
        match step {
            Step::Raids => launch.raided = Some(tick),
            Step::Torches => (launch.torched, launch.torch) = (Some(tick), Some(COMES_DOWN)),
            Step::LiftsOff => {
                (launch.lifted, launch.stage) = (Some(tick), Stage::Chase);
                (launch.torch, launch.stood) = (None, stood);
            }
            Step::Caught => launch.stage = Stage::Climb,
            Step::DropsBoosters => launch.staged = Some(tick),
            Step::Floats => (launch.floats, launch.stage) = (Some(tick), Stage::Orbit),
        }
        let launch = &*launch;
        if launch.stage != before {
            // What was cut or fell is left behind with the site.
            (self.arena, self.ruins) = (launch.arenas[launch.stage as usize].clone(), Default::default());
        }
        for (index, fixture) in mission.fixtures.iter_mut().enumerate() {
            fixture.shut = !is_open(index, launch) && index != 0;
        }
        self.mission = Some(mission);
        match step {
            Step::Raids | Step::Torches | Step::Caught => {}
            Step::LiftsOff => self.break_off(Of::Tower),
            Step::DropsBoosters => {
                self.break_off(Of::Boosters);
                if self.rocket().is_some_and(|launch| launch.aboard(self.mechs[0].position, DECKS[1])) {
                    self.land_on_it();
                }
            }
            Step::Floats => {
                self.break_off(Of::Core);
                self.put_up_the_ship();
            }
        }
    }

    /// The fire takes everybody who is still down there, and nothing of that comes along.
    fn leave_the_ground(&mut self) {
        for (prop, state) in self.arena.props().iter().zip(&mut self.props) {
            state.broken |= prop.kind != PropKind::Section;
        }
        for unit in self.mechs.len()..self.first_fixture() + FIRST_GUNSHIP {
            let there = self.unit(unit);
            if there.alive && there.side == 1 {
                self.hurt(unit, unit, Fp::MAX, Fp::ZERO, Vec2Fp::ZERO);
            }
        }
        // More of those that fly go for it as it climbs, and are there before the player is.
        for hunter in HUNTERS..FOES * 2 {
            self.enlist(hunter, Skate);
            self.calls_up(hunter, 150 + (hunter - HUNTERS) as u16 * 20);
        }
        self.projectiles.clear();
        self.marked.clear();
    }

    /// Has a light mech come so many ticks from now, wherever it is.
    pub(crate) fn calls_up(&mut self, troop: usize, wait: u16) {
        if let Some(battle) = &mut self.battle {
            battle.troops[troop].down_ticks = wait;
        }
    }

    fn break_off(&mut self, of: Of) {
        let gone: Vec<_> = self
            .standing_sections()
            .enumerate()
            .filter(|(_, (_, section, whole))| *whole && Of::section(section) == of)
            .map(|(index, (first, section, _))| (index, first..first + section.count()))
            .collect();
        for (section, blocks) in gone {
            self.props[blocks].iter_mut().for_each(|block| block.broken = true);
            self.tell(0, EventKind::BrokeAway { section });
        }
    }

    /// The ship isn't there until everybody else is.
    fn put_up_the_ship(&mut self) {
        self.set_ship(false);
        // Those that came up beside the rocket stay behind with its fire. More of them come from the ship.
        for (place, kind) in FROM_THE_SHIP.into_iter().enumerate() {
            self.enlist(FOES + place, kind);
            self.calls_up(FOES + place, 90 + place as u16 * 24);
        }
        // What was just standing on a deck now floats off it a little.
        for mech in &mut self.mechs {
            mech.velocity.y = mech.velocity.y.max(fp_int(9));
            mech.grounded = false;
        }
    }

    pub(crate) fn set_ship(&mut self, broken: bool) {
        let ship: Vec<_> = self
            .standing_sections()
            .filter(|(_, section, _)| Of::section(section) == Of::Ship)
            .map(|(first, section, _)| first..first + section.count())
            .collect();
        for blocks in ship {
            self.props[blocks].iter_mut().for_each(|block| block.broken = broken);
        }
    }

    /// One tick of all that a launch has and other missions haven't.
    pub(crate) fn go_up(&mut self) {
        let Some(mut mission) = self.mission.take() else { return };
        let Some(launch) = mission.launch.clone() else {
            self.mission = Some(mission);
            return;
        };
        if matches!(mission.goal().map(|goal| goal.objective), Some(Objective::Climb(_))) {
            // Up along the hull from one deck to the next without a rest. Everybody would run dry on the way.
            self.mechs[0].energy = self.tuning_of(0).energy_max;
        }
        let burnt = self.burnt_on_the_rocket(&mission);
        if mission.outcome.is_none() {
            self.bring_up_siege_guns(&mut mission, &launch);
            self.bring_up_raiders(&mut mission, &launch);
            self.bring_up_gunships(&mut mission, &launch);
        }
        // In the chase and on the way from one deck to the next nobody new comes for the player.
        let breather = match mission.goal().map(|goal| goal.objective) {
            Some(Objective::Climb(_)) => FOES..FOES * 2,
            Some(Objective::Catch) => FOES..HUNTERS,
            _ => 0..0,
        };
        self.mission = Some(mission);
        self.hurt_rocket(burnt);
        if let Some(battle) = &mut self.battle {
            let down = battle.troops[breather].iter_mut().filter(|troop| troop.down_ticks > 0);
            down.for_each(|troop| troop.down_ticks = troop.down_ticks.max(90));
        }
        self.keep_off_the_guns();
        if launch.flies() {
            // Whoever fights for the player stayed behind.
            if let Some(battle) = &mut self.battle {
                battle.troops.iter_mut().filter(|troop| troop.side == 0).for_each(|troop| troop.down_ticks = 600);
            }
        }
        self.light_its_engines(&launch);
        self.burn_toward_it(&launch);
        self.rise();
        match launch.stage {
            Stage::Chase => self.chase(),
            Stage::Climb => self.throw_back_up(&launch),
            Stage::Ground | Stage::Orbit => {}
        }
        if self.rocket().is_some_and(|launch| launch.hull == 0) {
            self.lose_the_rocket();
        }
    }

    fn launch_mut(&mut self) -> &mut Launch {
        self.mission.as_mut().and_then(|mission| mission.launch.as_mut()).expect("only a launch gets here")
    }

    /// They burn for a while before the clamps let go of it.
    fn light_its_engines(&mut self, launch: &Launch) {
        if launch.ignited.is_some() || launch.torched.is_none() || launch.stage != Stage::Ground {
            return;
        }
        let burns = u32::from(ticks(self.tuning.light_time));
        // Nobody waits for the clock once there is nothing left to stop.
        if launch.astray.is_some_and(|then| self.tick - then == AT_EASE)
            && let Some(early) = self.until_liftoff().checked_sub(burns)
            && let Some(mission) = &mut self.mission
        {
            mission.since = mission.since.saturating_sub(early);
        }
        if self.until_liftoff() <= burns {
            self.launch_mut().ignited = Some(self.tick);
            self.tell(0, EventKind::Ignited);
        }
    }

    /// The beam of the ship in space burns its way across the desert to the rocket, for as long as somebody shows it the
    /// way. Without them it wanders off, and goes out.
    fn burn_toward_it(&mut self, launch: &Launch) {
        let Some(since) = launch.torched.filter(|_| launch.stage == Stage::Ground).map(|then| self.tick - then) else { return };
        if self.mission.as_ref().is_some_and(|mission| mission.outcome.is_some()) {
            return;
        }
        let Some(at) = launch.torch.filter(|_| since > TORCH_WARNS) else { return };
        let shown = self.fixtures()[SPOTTER].standing();
        let way = -at.flat();
        let (heading, speed) = match launch.astray {
            // Round, and back over those who came with it.
            Some(then) => {
                let turned = cos_sin(((self.tick - then).min(60) * 0x180) as u16);
                let ahead = way.normalized();
                (Vec2Fp::new(ahead.x * turned.0 - ahead.z * turned.1, ahead.z * turned.0 + ahead.x * turned.1), TORCH_SPEED * 3)
            }
            None => (way.normalized(), TORCH_SPEED),
        };
        let at = at.with_flat(at.flat() + heading.scaled(per_tick(speed)));
        let tick = self.tick;
        let own = self.launch_mut();
        own.torch = own.astray.is_none_or(|then| tick - then < TORCH_FADES).then_some(at);
        if own.astray.is_none() && !shown {
            own.astray = Some(tick);
        }
        if own.astray.is_none() && way.length() < ABOARD {
            // It is there. The crew of the ship don't get another chance.
            own.torch = None;
            self.hurt_rocket(self.tuning.torch_bite);
            self.tell(self.first_fixture() + SPOTTER, EventKind::BeamFired);
            return;
        }
        let burns = per_tick(self.tuning.torch_damage);
        for unit in 0..self.first_fixture() {
            let there = self.unit(unit);
            if there.alive && (there.position.flat() - at.flat()).length() < TORCH_REACH {
                let damage = if self.is_mech(unit) { burns } else { Fp::MAX };
                self.hurt(unit, unit, damage, Fp::ZERO, Vec2Fp::ZERO);
            }
        }
    }

    /// The rocket goes up, a tick's worth.
    fn rise(&mut self) {
        /// How fast it gets until it is caught, for each that the player's own afterburner does.
        const SHARE: Fp = Fp::lit("0.825");
        // A slow mech has a slower one to catch. Without that some never would.
        let chase_speed = self.tuning.chase_speed.min(mul(self.tuning_of(0).burn_speed, SHARE));
        let (tick, tuning) = (self.tick, Tuning { chase_speed, ..self.tuning });
        let launch = self.launch_mut();
        launch.speed = launch.next_speed(tick, &tuning);
        launch.way += i64::from(launch.speed.to_bits()) / 60;
    }

    /// How high the ground is under a player who has to catch the rocket, as seen from that. It sinks.
    pub(crate) fn sunk_ground(&self) -> Option<Fp> {
        let launch = self.rocket().filter(|launch| launch.stage == Stage::Chase)?;
        // Off what they stood on they fall the rest of the way.
        let off = (self.mechs[0].position.flat() - launch.stood.flat()).length();
        Some(if off < 70 { launch.stood.y } else { Fp::ZERO } - launch.metres())
    }

    /// Which way to fly to catch the rocket: ahead of it, to where it will be on a full afterburner.
    pub fn way_to_the_rocket(&self) -> Option<Vec3Fp> {
        let launch = self.rocket().filter(|launch| launch.stage == Stage::Chase)?;
        let me = &self.mechs[0];
        // Over the edge of its deck, on this side of it.
        let edge = Vec3Fp::up(fp_int(DECKS[0] + 45)).with_flat(me.position.flat().normalized().scaled(fp_int(150)));
        let way = (edge - me.position).normalized();
        // In hundreds of metres a second, so that their squares are numbers that fit.
        let (rises, fast) = ((launch.speed + fp_int(30)) / 100, self.tuning_of(0).burn_speed / 100);
        let along = mul(rises, way.y);
        let closes = (mul(along, along) + mul(fast, fast) - mul(rises, rises)).max(Fp::ZERO).sqrt() - along;
        Some((way.scaled(closes) + Vec3Fp::up(rises)).normalized())
    }

    /// Everybody who isn't on it falls behind by as much as it climbs. The player has it once they are over its lowest
    /// deck, and gets one more chance if they are too slow for it.
    fn chase(&mut self) {
        let launch = self.rocket().expect("asked before").clone();
        if self.mission.as_ref().is_some_and(|mission| mission.outcome.is_some()) || launch.caught.is_some() {
            return;
        }
        let ground = self.sunk_ground().expect("they chase it");
        let falls = per_tick(launch.speed);
        let tick = self.tick;
        let deck = fp_int(DECKS[0]);
        let since = tick - launch.lifted.expect("it has left");
        let mech = &mut self.mechs[0];
        if mech.burn_ticks > 0 && mech.tanks.is_some() {
            // However short they held it: the tanks do the rest.
            mech.charge = Fp::ONE;
        }
        let far = mech.position.flat().length();
        let front = |ticks: u32| FRONT / 60 * ticks.min(600) as i32;
        if (front(since)..front(since + 1)).contains(&far) && far < 1_200 {
            let out = mech.position.flat().normalized().scaled(THROWS - THROWS * (far / 100).to_num::<i32>() / 12);
            mech.velocity = mech.velocity + Vec3Fp::up(fp_int(24)).with_flat(out);
            mech.grounded = false;
        }
        let near = far < WITHIN;
        let aboard = mech.grounded && launch.aboard(mech.position, DECKS[0]);
        if !aboard {
            mech.position.y = (mech.position.y - falls).max(ground);
        }
        if aboard || (near && mech.position.y > deck + fp_int(6)) {
            self.launch_mut().caught = Some(tick);
            self.land_on_it();
            return;
        }
        // Its fire is no place to be.
        let out = mech.position.flat();
        if out.length() < 90 && mech.position.y < 40 && mech.position.y > -900 && launch.speed > 20 {
            let away = if out.length() < 1 { Vec2Fp::new(Fp::ONE, Fp::ZERO) } else { out.normalized() };
            mech.position = mech.position.with_flat(away.scaled(fp_int(90)));
            self.hurt(0, 0, self.tuning.backwash_damage / 20, Fp::ZERO, Vec2Fp::ZERO);
        }
        // Nor is it any use to get in under the deck. The air that comes round that takes them out from there.
        let mech = &mut self.mechs[0];
        let out = mech.position.flat();
        if (90..CLEAR_OF_IT).contains(&out.length().to_num::<i32>()) && mech.position.y > -600 && launch.speed > 20 {
            mech.position = mech.position.with_flat(out + out.normalized().scaled(per_tick(fp_int(120))));
        }
        let below = deck - self.mechs[0].position.y;
        if launch.missed.is_none() && below > LOST_IT {
            self.launch_mut().missed = Some(tick);
            self.mechs[0].tanks = Some(ticks(self.tuning.tank_burn));
            self.tell(0, EventKind::HeldBack);
        } else if launch.has_left_for_good(tick, &self.tuning) {
            self.lose_the_rocket();
        }
    }

    /// The last of the way, onto the nearest side of its deck. Whoever catches a rocket lands on it.
    fn land_on_it(&mut self) {
        let mech = &mut self.mechs[0];
        (mech.burn_ticks, mech.charging, mech.tanks) = (0, false, None);
        if mech.grounded {
            return;
        }
        let from = mech.position;
        let deck = DECKS[usize::from(from.y > DECKS[1] - 5)];
        let out = if from.flat().length() < 1 { mech::forward(mech.body_yaw) } else { from.flat().normalized() };
        let to = if deck == DECKS[0] { between_the_boosters(out) } else { out.scaled(fp_int(90)) };
        self.set_down(0, Vec3Fp::up(fp_int(deck)).with_flat(to), fp_int(120));
    }

    /// What the beams that burned in the last step take off its hull.
    fn burnt_on_the_rocket(&self, mission: &Mission) -> Fp {
        let first = self.first_fixture();
        let burns = mission.rays.iter().filter(|ray| ray.warning.is_none() && ray.lands);
        burns.fold(Fp::ZERO, |sum, ray| {
            let on_it = ray.to.x.abs().max(ray.to.z.abs()) < ABOARD;
            let bite = match mission.fixtures[ray.gun - first].kind {
                FixtureKind::Raider => self.tuning.raider_bite / i32::from(FixtureKind::RAIDER_BURNS),
                FixtureKind::Breaker => self.tuning.breaker_bite / i32::from(FixtureKind::BREAKER_BURNS),
                FixtureKind::Gunship => self.tuning.gunship_bite / i32::from(FixtureKind::GUNSHIP_BURNS),
                _ => Fp::ZERO,
            };
            if on_it { sum + bite } else { sum }
        })
    }

    /// Each crawls in along its track, one after the other, and begins to shoot at the rocket once it is there.
    fn bring_up_siege_guns(&self, mission: &mut Mission, launch: &Launch) {
        /// Where on the rocket each of them aims.
        const MARKS: [i32; 2] = [250, 330];
        if matches!(launch.stage, Stage::Chase | Stage::Climb) {
            return;
        }
        let on_ground = launch.stage == Stage::Ground;
        for (index, gun) in mission.fixtures.iter_mut().enumerate().filter(|(_, gun)| gun.kind == FixtureKind::Breaker) {
            if !gun.standing() || gun.shut {
                continue;
            }
            let mark = if index >= FIRST_ABOARD {
                // The one on the ship gives everybody a while to look round.
                if launch.floats.is_none_or(|since| self.tick - since < 10 * 60) {
                    continue;
                }
                800
            } else if on_ground {
                let track = index - PARTS;
                let (_, to) = TRACKS[track];
                let way = to - gun.position;
                let left = way.length();
                let goes = self.tick >= track as u32 * APART && left > 1;
                gun.velocity = if goes { way.normalized().scaled(CRAWLS) } else { Vec3Fp::ZERO };
                gun.position = if goes && left <= per_tick(CRAWLS) { to } else { gun.position + per_tick_of(gun.velocity) };
                gun.yaw = yaw_of(-gun.position.flat());
                if left > 1 {
                    continue;
                }
                MARKS[track]
            } else {
                continue;
            };
            gun.shoot_at(Vec3Fp::up(fp_int(mark)), &self.tuning);
        }
    }

    /// Side by side over the desert at the rocket, with a beam each, and past it. The one that shows the ship in space the
    /// way hangs off to the side meanwhile, and shoots at the player.
    fn bring_up_raiders(&self, mission: &mut Mission, launch: &Launch) {
        /// Where they come from, seen from the rocket, how far apart they are, and how fast.
        const FROM: Vec3Fp = Vec3Fp::ints(-1_050, 330, -1_800);
        const BESIDE: i32 = 140;
        const FAST: Fp = fp_int(185);
        /// This near they open up, and this near they turn away from it.
        const SHOOTS: i32 = 1_150;
        const TURNS: i32 = 520;
        if launch.stage != Stage::Ground {
            return;
        }
        if let Some(since) = launch.raided {
            let ahead = -FROM.flat().normalized();
            let right = Vec2Fp::new(-ahead.z, ahead.x);
            for (index, ship) in mission.fixtures[FIRST_RAIDER..SPOTTER].iter_mut().enumerate() {
                let beside = right.scaled(fp_int((index as i32 * 2 - (RAIDERS as i32 - 1)) * BESIDE / 2));
                if ship.shut {
                    continue;
                }
                if !ship.standing() {
                    // It comes down where it was going.
                    if ship.position.y > -40 {
                        ship.velocity.y -= per_tick(fp_int(90));
                        ship.position = ship.position + per_tick_of(ship.velocity);
                    }
                    continue;
                }
                if self.tick - since < 2 {
                    let back = ahead.scaled(fp_int(-60 * (index as i32 % 2)));
                    ship.position = FROM + Vec3Fp::up(fp_int(index as i32 * 24)).with_flat(beside + back);
                    ship.velocity = Vec3Fp::ZERO.with_flat(ahead.scaled(FAST));
                    ship.yaw = yaw_of(ahead);
                    continue;
                }
                // How far it still is to the rocket, along the way that they came.
                let left = -ship.position.flat().dot(ahead);
                if left < SHOOTS && left > TURNS {
                    ship.shoot_at(Vec3Fp::up(fp_int(300 + index as i32 * 60)), &self.tuning);
                }
                let side = if index * 2 < RAIDERS { Fp::NEG_ONE } else { Fp::ONE };
                let to = if left > TURNS {
                    Vec3Fp::ZERO.with_flat(ahead)
                } else {
                    Vec3Fp::up(Fp::lit("0.35")).with_flat(ahead + right.scaled(side)).normalized()
                };
                let turned = to.scaled(FAST) - ship.velocity;
                let most = per_tick(fp_int(150));
                ship.velocity = ship.velocity + if turned.length() > most { turned.normalized().scaled(most) } else { turned };
                ship.position = ship.position + per_tick_of(ship.velocity);
                ship.yaw = yaw_of(ship.velocity.flat());
                // Out of the picture, and out of the mission.
                ship.shut = left < TURNS && ship.position.flat().length() > 2_000;
            }
        }
        if let Some(since) = launch.torched {
            let ship = &mut mission.fixtures[SPOTTER];
            if !ship.standing() {
                if ship.position.y > -40 {
                    ship.velocity.y -= per_tick(fp_int(90));
                    ship.position = ship.position + per_tick_of(ship.velocity);
                }
                return;
            }
            let (cos, sin) = cos_sin(((self.tick - since) * 90) as u16);
            // It comes up from behind the cliffs, and is there when the beam is.
            let comes = (Fp::ONE - Fp::from_num((self.tick - since).min(100)) / 100).max(Fp::ZERO);
            let post = spaceport::SPOTTER + Vec3Fp::new(cos * 46, sin * 18, sin * 46);
            let at = post + Vec3Fp::new(fp_int(700), fp_int(300), fp_int(-900)).scaled(mul(comes, comes));
            ship.velocity = if self.tick - since < 2 { Vec3Fp::ZERO } else { (at - ship.position).scaled(fp_int(60)) };
            ship.position = at;
            ship.yaw = yaw_of((self.mechs[0].position - at).flat());
            ship.shoot_on(&self.unit(0), &self.tuning);
        }
    }

    /// They come up from below, spread out round the side of the rocket that the player is on, and rise and sink
    /// there. A destroyed one falls behind.
    fn bring_up_gunships(&self, mission: &mut Mission, launch: &Launch) {
        let me = self.mechs[0].position;
        let Some(since) = launch.staged.filter(|_| launch.stage == Stage::Climb) else { return };
        let level = me.y.clamp(fp_int(DECKS[1]), fp_int(DECKS[2] + 40));
        let middle = i32::from(yaw_of(if me.flat().length() < 4 { Vec2Fp::new(Fp::ZERO, Fp::NEG_ONE) } else { me.flat() }));
        let ships = &mut mission.fixtures[FIRST_GUNSHIP..FIRST_ABOARD];
        let left = ships.iter().filter(|ship| ship.standing()).count() as i32;
        let mut place = -1;
        for (index, ship) in ships.iter_mut().enumerate() {
            if !ship.standing() {
                ship.velocity.y = (ship.velocity.y - per_tick(fp_int(90))).max(fp_int(-420));
                // Long out of sight by then, and before its height is no number any more.
                if ship.position.y < -20_000 {
                    ship.velocity = Vec3Fp::ZERO;
                }
                ship.position = ship.position + per_tick_of(ship.velocity);
                continue;
            }
            let index = index as i32;
            // They take turns. Whose turn it is comes in close to the deck for it, where every weapon reaches them.
            let turn = (self.tick + index as u32 * (TURN / 4)) % TURN;
            let near = !(TURN / 4..=TURN * 3 / 4).contains(&turn);
            let (off, high) = if near { (NEAR, fp_int(20)) } else { (OFF, fp_int([18, 74, 48, 6][index as usize % 4])) };
            // From left to right, no two at the same height, and never quite still. Those that are left close the gaps.
            place += 1;
            let sway = cos_sin(((self.tick * 70) as i32 + index * 17_000) as u16);
            let aside = (place * 2 - left + 1) * if near { 0x800 } else { 0x1700 };
            let out = mech::forward((middle + aside + (sway.0 * 1_400).to_num::<i32>()) as u16);
            let post = Vec3Fp::up(level + high + sway.1 * 16).with_flat(out.scaled(off));
            if self.tick - since < 2 {
                ship.position = Vec3Fp::up(level - fp_int(620)).with_flat(out.scaled(OFF + fp_int(60)));
            }
            let way = post - ship.position;
            let far = way.length();
            let fast = (far * 3 / 2).min(GUNSHIP_SPEED);
            ship.velocity = way.normalized().scaled(fast);
            ship.position = ship.position + per_tick_of(ship.velocity);
            ship.yaw = yaw_of((me - ship.position).flat());
            if far < 60 && turn == 0 {
                ship.sweep_at(&self.unit(0), index % 2 == 0, &self.tuning);
            }
        }
    }

    /// Nobody walks through a gun as large as a house, or an engine.
    pub(crate) fn keep_off_the_guns(&mut self) {
        let guns: Vec<_> =
            self.fixtures().iter().filter(|gun| gun.standing() && !gun.shut && is_large(gun.kind)).map(Fixture::unit).collect();
        for mech in self.mechs.iter_mut().filter(|mech| mech.alive()) {
            for gun in &guns {
                let off = mech.position - gun.position;
                let reach = gun.size.radius + mech::RADIUS;
                let level = off.y < gun.size.height && -off.y < mech::HEIGHT;
                if !level || off.x.abs().max(off.z.abs()) >= reach || off.flat().length() >= reach {
                    continue;
                }
                let out = if off.flat() == Vec2Fp::ZERO { Vec2Fp::new(Fp::ONE, Fp::ZERO) } else { off.flat().normalized() };
                mech.position = mech.position.with_flat(gun.position.flat() + out.scaled(reach));
                let inward = mech.velocity.flat().dot(out).min(Fp::ZERO);
                mech.velocity = mech.velocity.with_flat(mech.velocity.flat() - out.scaled(inward));
            }
        }
    }

    /// Whoever falls behind gets into the exhaust, which burns them and blows them back up to the lowest deck.
    fn throw_back_up(&mut self, launch: &Launch) {
        let low = fp_int(CAUGHT[usize::from(launch.staged.is_some())]);
        let deck = fp_int(launch.lowest());
        for index in 0..self.mechs.len() {
            if self.arrives(index) {
                continue;
            }
            let gravity = self.rigs[index].body.gravity;
            let mech = &mut self.mechs[index];
            if !mech.alive() {
                continue;
            }
            if mech.position.y > low {
                draw_in(mech, deck);
                continue;
            }
            // Out from under the deck, or it would only be thrown against that.
            let out = mech.position.flat();
            let out = if out.length() < 1 { Vec2Fp::new(Fp::ONE, Fp::ZERO) } else { out.normalized() };
            let far = mech.position.flat().length().clamp(fp_int(ABOARD + 14), fp_int(300));
            mech.position = Vec3Fp::up(low).with_flat(out.scaled(far));
            let speed = (gravity * 2 / 100 * (deck + fp_int(70) - low)).sqrt() * 10;
            // Back over the deck by the time it is up there.
            let in_time = speed / gravity;
            let inward = ((far - fp_int(100)) / in_time).min(fp_int(90));
            mech.velocity = Vec3Fp::up(speed).with_flat(out.scaled(-inward));
            (mech.grounded, mech.burn_ticks, mech.charging) = (false, 0, false);
            mech.energy = self.rigs[index].body.energy_max;
            let damage = self.tuning.backwash_damage;
            self.tell(index, EventKind::Backwash { damage });
            self.hurt(index, index, damage, Fp::ZERO, Vec2Fp::ZERO);
        }
        for unit in self.mechs.len()..self.first_fixture() {
            let there = self.unit(unit);
            if there.alive && there.position.y < low && !self.arrives(unit) {
                self.hurt(unit, unit, Fp::MAX, Fp::ZERO, Vec2Fp::ZERO);
            }
        }
    }
}

/// The air that streams past the rocket takes whoever sinks beside a deck back in over it.
fn draw_in(mech: &mut Mech, deck: Fp) {
    /// How fast that is, and how much faster it gets in a tick.
    const FAST: Fp = fp_int(34);
    const GAINS: Fp = Fp::lit("1.9");
    let flat = mech.position.flat();
    let beside = flat.length() > 122 && flat.length() < 320 && !mech.grounded;
    if !beside || mech.velocity.y > 0 || mech.position.y < deck + fp_int(2) || mech.position.y > deck + fp_int(130) {
        return;
    }
    let inward = -flat.normalized();
    let more = (FAST - mech.velocity.flat().dot(inward)).clamp(Fp::ZERO, GAINS);
    mech.velocity = mech.velocity + Vec3Fp::ZERO.with_flat(inward.scaled(more));
}

/// Whether something can be shot at, and shoots, as things are. Gunships have a goal of their own.
fn is_open(index: usize, launch: &Launch) -> bool {
    match launch.stage {
        Stage::Ground if index == SPOTTER => launch.torched.is_some(),
        Stage::Ground if (FIRST_RAIDER..SPOTTER).contains(&index) => launch.raided.is_some(),
        Stage::Ground => index == 0 || (PARTS..FIRST_RAIDER).contains(&index),
        Stage::Chase => false,
        Stage::Climb => index == 1 || index == 2,
        Stage::Orbit => index == 2 || index >= FIRST_ABOARD,
    }
}

/// Shuts all that has no part in how it begins.
pub(crate) fn shut_the_rest(fixtures: &mut [Fixture], launch: &Launch) {
    fixtures.iter_mut().enumerate().for_each(|(index, fixture)| fixture.shut = !is_open(index, launch));
}

/// Where to come down on the lowest deck on about this side. A booster stands at each of its corners.
fn between_the_boosters(out: Vec2Fp) -> Vec2Fp {
    const OUT: Fp = fp_int(115);
    const ASIDE: Fp = fp_int(34);
    let aside = |part: Fp| mul(part, OUT).clamp(-ASIDE, ASIDE);
    if out.x.abs() > out.z.abs() {
        Vec2Fp::new(OUT * out.x.signum(), aside(out.z))
    } else {
        Vec2Fp::new(aside(out.x), OUT * out.z.signum())
    }
}

fn is_large(kind: FixtureKind) -> bool {
    matches!(kind, FixtureKind::Breaker | FixtureKind::Gunship | FixtureKind::Lifter)
}

fn per_tick_of(velocity: Vec3Fp) -> Vec3Fp {
    Vec3Fp::new(per_tick(velocity.x), per_tick(velocity.y), per_tick(velocity.z))
}

/// Whether a mission's goal that ends by itself has lasted long enough.
pub(crate) fn over(mission: &Mission, tick: u32, tuning: &Tuning) -> bool {
    let lasts = mission.goal().and_then(|goal| goal.lasts);
    lasts.is_none_or(|lasts| tick.saturating_sub(mission.since) >= u32::from(ticks(lasts(tuning))))
}

impl World {
    fn lose_the_rocket(&mut self) {
        if self.mission.as_ref().is_some_and(|mission| mission.outcome.is_none()) {
            self.decide(Outcome::Lost);
        }
    }
}
