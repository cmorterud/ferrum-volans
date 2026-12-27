//! Missions: one mech against a place and all that defends it, with goals to reach one after another, a way
//! to win and a way to lose.
//!
//! A mission is a [`Plan`]: where it is, how it begins, what stands there and what the goals are. The rest is
//! made of what battles have already, so another mission is another plan.

use crate::arena::Place;
use crate::blade::Stance;
use crate::blaze::Blaze;
use crate::fall::Fall;
use crate::fixtures::{Fixture, FixtureKind, Ray};
use crate::gale::Gale;
use crate::giant::{self, Giant};
use crate::gnomon::Gnomon;
use crate::great_shot::GreatShot;
use crate::launch::{self, Launch, Step};
use crate::loadout::Loadout;
use crate::math::{Fp, Vec2Fp, Vec3Fp, fp_int, ticks};
use crate::places::candlemas::{self, HALLS};
use crate::places::{bulkhead, cape, gravamen, halyard, outskirts, spaceport, umbra};
use crate::rend::Rend;
use crate::tuning::Tuning;
use crate::world::{Checksum, EventKind, World};

/// The missions there are.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum MissionKind {
    /// Across the open sea to a fortress on a cape, and into it.
    Landfall,
    /// Through a fortress ship on its way down on a planet, to break its drives and then what is left of it.
    Perigee,
    /// A duel with blades and nothing else, through the halls of a burning ship.
    Flashover,
    /// In a colony whose wall is broken open, against the pull of its air, to get the hole shut.
    Blowout,
    /// In front of a rocket until it lifts off, and then on it all the way up.
    Liftoff,
    /// Under, onto and into a fortress that walks toward a city.
    Aftershock,
    /// Along the arm of a space station with a blade in it, and then a duel on what that cuts loose.
    Breakaway,
    /// Through a dead fleet toward the cannon that killed it, from one shadow to the next, and then at that cannon.
    Umbra,
}

/// What has to be done.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Objective {
    /// Get this far toward -z.
    Reach(i32),
    /// Get this far toward +z, up the wind.
    Upwind(i32),
    /// Destroy these, all but as many as the goal spares.
    Destroy(FixtureKind),
    /// Get this near to the great cannon, which waits in front of what falls.
    Take(i32),
    /// Bring the rival's armor down to this many percent.
    Beat(i32),
    /// Cut through the lines of the station from the first of these to the one before the second.
    Sever(usize, usize),
    /// See this out.
    Hold,
    /// Get on the rocket. It doesn't go before its engines are ready, nor without the player.
    Board,
    /// Get to its deck at this height, before what is under that falls away.
    Climb(i32),
    /// Get into the fortress that walks, and then well away from it.
    Enter,
    GetClear,
    /// Fly down the barrel of the cannon, get to where it is aimed from, and fire it.
    Bore,
    Seat,
    Fire,
}

/// A time that can be tuned.
type Seconds = fn(&Tuning) -> Fp;

#[derive(Copy, Clone, Debug)]
pub struct Goal {
    pub objective: Objective,
    /// What the screen says while it is the one to do.
    pub order: &'static str,
    /// How many of what it asks for may be left.
    spare: usize,
    /// When it begins the place starts to fall toward this height, in kilometres, for as long as that takes.
    falls: Option<(i32, Seconds)>,
    /// Ticks from one shot of the guns to the next. Without it they go by how far it still is.
    pub(crate) gap: Option<i32>,
    /// It begins with full tanks for a long burn, which last until it is reached.
    tanks: bool,
    /// The light mechs of both sides come down when it begins, and keep coming.
    lands: bool,
    /// The other side's full mech comes, so many ticks after it begins.
    rival: Option<u16>,
    /// The place breaks up under everybody else, and its head falls on alone.
    pub breaks_up: bool,
    /// The player has the great cannon.
    pub great_shot: bool,
    /// Reaching it gives the player some armor back.
    mends: bool,
    /// How long it lasts, if it ends by itself or can't be reached sooner.
    pub(crate) lasts: Option<Seconds>,
    /// What the rocket does when it begins.
    pub step: Option<Step>,
}

/// What a goal is unless it says otherwise.
const PLAIN: Goal = Goal {
    objective: Objective::Reach(0),
    order: "",
    spare: 0,
    falls: None,
    gap: None,
    tanks: false,
    lands: false,
    rival: None,
    breaks_up: false,
    great_shot: false,
    mends: true,
    lasts: None,
    step: None,
};

/// All that makes one mission different from another.
struct Plan {
    place: Place,
    /// Where the player begins, and the way they face.
    start: (Vec3Fp, u16),
    /// Light mechs on each side.
    light: usize,
    /// Where the other side's full mech appears.
    rival: (Vec3Fp, u16),
    /// What stands there, and which way each looks.
    fixtures: Vec<(FixtureKind, Vec3Fp, u16)>,
    /// How high the place is at first, in kilometres, if it falls.
    height: Option<i32>,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Won,
    Lost,
}

/// How a mission is going.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mission {
    pub kind: MissionKind,
    /// Which of its goals is the one to do now.
    pub goal: usize,
    /// The tick that goal began in.
    pub since: u32,
    pub outcome: Option<Outcome>,
    /// The tick it was decided in, which is how long it took.
    pub ended: u32,
    pub fixtures: Vec<Fixture>,
    /// Every line that a gun burned along or warned of in the last step. Worked out anew each time.
    pub rays: Vec<Ray>,
    /// How far down the place is, if it falls.
    pub fall: Option<Fall>,
    pub shot: GreatShot,
    /// How the ship burns, if it is one.
    pub(crate) blaze: Option<Blaze>,
    /// The air on its way out, if the place has lost its wall.
    pub(crate) gale: Option<Gale>,
    /// How the rocket is doing, if there is one.
    pub launch: Option<Launch>,
    /// How much of the station is cut, if it is one.
    pub(crate) rend: Option<Rend>,
    /// The cannon at the end of the dead fleet, if this is where it is.
    pub(crate) gnomon: Option<Gnomon>,
    /// Ticks until the next gun gets its turn.
    pub(crate) quiet: u16,
    pub(crate) dice: u32,
}

const LANDFALL: &[Goal] = &[
    Goal { objective: Objective::Reach(cape::SHORE), order: "CROSS THE WATER", tanks: true, ..PLAIN },
    Goal { objective: Objective::Destroy(FixtureKind::Generator), order: "DESTROY THE GENERATORS", lands: true, ..PLAIN },
    Goal { objective: Objective::Destroy(FixtureKind::Lamp), order: "PUT OUT THE LIGHT", rival: Some(150), ..PLAIN },
];

const PERIGEE: &[Goal] = &[
    Goal {
        objective: Objective::Reach(gravamen::BOW),
        order: "FLY THROUGH THE SHIP",
        tanks: true,
        falls: Some((300, |_| fp_int(90))),
        gap: Some(16),
        ..PLAIN
    },
    Goal {
        objective: Objective::Destroy(FixtureKind::Drive),
        order: "BREAK TWO OF ITS DRIVES",
        spare: 2,
        falls: Some((90, |tuning| tuning.fall_time)),
        gap: Some(150),
        lands: true,
        ..PLAIN
    },
    Goal {
        objective: Objective::Destroy(FixtureKind::Drive),
        order: "BREAK THE LAST TWO DRIVES",
        gap: Some(195),
        rival: Some(1_950),
        ..PLAIN
    },
    Goal {
        objective: Objective::Take(130),
        order: "TAKE THE CANNON AHEAD",
        falls: Some((0, |tuning| tuning.last_fall)),
        gap: Some(13),
        tanks: true,
        breaks_up: true,
        ..PLAIN
    },
    Goal {
        objective: Objective::Destroy(FixtureKind::Heart),
        order: "SHOOT IT DOWN HEAD ON",
        gap: Some(24),
        breaks_up: true,
        great_shot: true,
        ..PLAIN
    },
];

const LIFTOFF: &[Goal] = &[
    Goal { objective: Objective::Hold, order: "HOLD THE PAD", lands: true, lasts: Some(|tuning| tuning.hold_time), ..PLAIN },
    Goal {
        objective: Objective::Board,
        order: "GET ON THE ROCKET",
        lasts: Some(|tuning| tuning.light_time),
        step: Some(Step::Ignites),
        ..PLAIN
    },
    Goal {
        objective: Objective::Hold,
        order: "KEEP THEM OFF THE ROCKET",
        lasts: Some(|tuning| tuning.climb_time),
        step: Some(Step::LiftsOff),
        ..PLAIN
    },
    Goal {
        objective: Objective::Climb(spaceport::DECKS[1]),
        order: "GET ABOVE THE BOOSTERS",
        lasts: Some(|tuning| tuning.spent_time),
        ..PLAIN
    },
    Goal {
        objective: Objective::Destroy(FixtureKind::Gunship),
        order: "SHOOT DOWN THE GUNSHIPS",
        step: Some(Step::DropsBoosters),
        ..PLAIN
    },
    Goal {
        objective: Objective::Destroy(FixtureKind::Generator),
        order: "BREAK THE BLOCKADE",
        gap: Some(75),
        rival: Some(1_320),
        step: Some(Step::Floats),
        ..PLAIN
    },
];

const AFTERSHOCK: &[Goal] = &[
    Goal {
        objective: Objective::Destroy(FixtureKind::Ankle),
        order: "BREAK THREE OF ITS LEGS",
        spare: 3,
        gap: Some(58),
        mends: false,
        ..PLAIN
    },
    Goal { objective: Objective::Destroy(FixtureKind::Lock), order: "CLIMB IT AND BREAK THE LOCKS", gap: Some(48), ..PLAIN },
    Goal { objective: Objective::Enter, order: "DROP IN THROUGH THE TOP", gap: Some(48), mends: false, ..PLAIN },
    Goal { objective: Objective::Destroy(FixtureKind::Furnace), order: "PUT OUT ITS FURNACE", gap: Some(75), ..PLAIN },
    Goal { objective: Objective::GetClear, order: "GET OUT OF THERE", tanks: true, ..PLAIN },
];

const BREAKAWAY: &[Goal] = &[
    Goal {
        objective: Objective::Sever(0, 1),
        order: "DRAG YOUR BLADE DOWN ITS SPINE",
        tanks: true,
        gap: Some(34),
        rival: Some(0),
        ..PLAIN
    },
    Goal { objective: Objective::Sever(1, 5), order: "CUT THE NECK ON ALL FOUR SIDES", gap: Some(200), ..PLAIN },
    Goal { objective: Objective::Beat(0), order: "IT IS ADRIFT. END IT THERE", ..PLAIN },
];

const UMBRA: &[Goal] = &[
    Goal { objective: Objective::Reach(umbra::HALFWAY), order: "CROSS THE DEAD FLEET", ..PLAIN },
    Goal { objective: Objective::Reach(umbra::ACROSS), order: "KEEP TO THE SHADOWS", lands: true, ..PLAIN },
    Goal { objective: Objective::Beat(0), order: "BRING DOWN THE HERMIT", rival: Some(50), ..PLAIN },
    Goal { objective: Objective::Bore, order: "FLY DOWN THE BARREL", tanks: true, ..PLAIN },
    Goal { objective: Objective::Seat, order: "TAKE THE CANNON", mends: false, ..PLAIN },
    Goal { objective: Objective::Fire, order: "FIRE IT ONCE", ..PLAIN },
];

/// Fights and ways out by turns. What a hall is worth to the rival is a quarter of all armor.
const FLASHOVER: &[Goal] = &[
    fight(75, "DRIVE THEM BACK"),
    run(0),
    fight(50, "DRIVE THEM BACK AGAIN"),
    run(1),
    fight(25, "WATCH THE DECK. DRIVE THEM BACK"),
    run(2),
    fight(0, "END IT BEFORE THE SHIP GOES"),
];

const fn fight(left: i32, order: &'static str) -> Goal {
    Goal { objective: Objective::Beat(left), order, rival: Some(0), mends: false, ..PLAIN }
}

const fn run(hall: usize) -> Goal {
    Goal { objective: Objective::Reach(HALLS[hall + 1].from - 14), order: "THE HALL IS GOING. GET OUT", ..PLAIN }
}

const BLOWOUT: &[Goal] = &[
    Goal { objective: Objective::Upwind(bulkhead::UPWIND), order: "GET AWAY FROM THE BREACH", gap: Some(210), ..PLAIN },
    Goal {
        objective: Objective::Destroy(FixtureKind::Anchor),
        order: "CUT TWO OF ITS CABLES",
        spare: 2,
        gap: Some(150),
        lands: true,
        ..PLAIN
    },
    Goal {
        objective: Objective::Destroy(FixtureKind::Anchor),
        order: "CUT THE LAST CABLES",
        gap: Some(130),
        rival: Some(780),
        ..PLAIN
    },
    Goal { objective: Objective::Destroy(FixtureKind::Ram), order: "BREAK THE RAMS AT THE DOORS", gap: Some(110), ..PLAIN },
];

impl MissionKind {
    pub const ALL: [Self; 8] = [
        Self::Landfall,
        Self::Perigee,
        Self::Flashover,
        Self::Blowout,
        Self::Liftoff,
        Self::Aftershock,
        Self::Breakaway,
        Self::Umbra,
    ];

    /// What the command line and the screen call it.
    pub fn name(self) -> &'static str {
        match self {
            Self::Landfall => "landfall",
            Self::Perigee => "perigee",
            Self::Flashover => "flashover",
            Self::Blowout => "blowout",
            Self::Liftoff => "liftoff",
            Self::Aftershock => "aftershock",
            Self::Breakaway => "breakaway",
            Self::Umbra => "umbra",
        }
    }

    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mission| mission.name() == name)
    }

    pub fn place(self) -> Place {
        self.plan().place
    }

    pub fn goals(self) -> &'static [Goal] {
        match self {
            Self::Landfall => LANDFALL,
            Self::Perigee => PERIGEE,
            Self::Flashover => FLASHOVER,
            Self::Blowout => BLOWOUT,
            Self::Liftoff => LIFTOFF,
            Self::Aftershock => AFTERSHOCK,
            Self::Breakaway => BREAKAWAY,
            Self::Umbra => UMBRA,
        }
    }

    /// The line where the run in is over. Guns shoot faster the nearer to it somebody gets.
    pub(crate) fn line(self) -> i32 {
        match self {
            Self::Landfall => cape::SHORE,
            Self::Perigee => gravamen::BOW,
            Self::Flashover => HALLS[0].to,
            Self::Blowout => bulkhead::WALL,
            // There is no run in.
            Self::Liftoff | Self::Breakaway | Self::Umbra => 10_000,
            Self::Aftershock => outskirts::LINE,
        }
    }

    fn plan(self) -> Plan {
        match self {
            Self::Landfall => Plan {
                place: Place::Cape,
                start: (cape::START, 0),
                light: 10,
                rival: (Vec3Fp::ints(0, 96, -6_540), 0x8000),
                // Guns look out over the sea.
                fixtures: cape::fixtures().into_iter().map(|(kind, at)| (kind, at, 0x8000)).collect(),
                height: None,
            },
            Self::Perigee => Plan {
                place: Place::Gravamen,
                start: (gravamen::START, 0),
                light: 8,
                rival: (gravamen::RIVAL, 0x8000),
                fixtures: gravamen::fixtures(),
                height: Some(420),
            },
            Self::Flashover => Plan {
                place: Place::Candlemas,
                start: (candlemas::START, 0),
                light: 0,
                rival: (candlemas::RIVAL, 0x8000),
                fixtures: Vec::new(),
                height: None,
            },
            Self::Blowout => Plan {
                place: Place::Bulkhead,
                start: (bulkhead::START, 0),
                light: 6,
                rival: (bulkhead::RIVAL, 0),
                fixtures: bulkhead::fixtures(),
                height: None,
            },
            Self::Liftoff => Plan {
                place: Place::Spaceport,
                start: (spaceport::START, 0),
                light: 15,
                rival: (spaceport::RIVAL, 0x8000),
                fixtures: spaceport::fixtures(),
                height: None,
            },
            Self::Aftershock => Plan {
                place: Place::Outskirts,
                start: (outskirts::START, 0),
                light: 0,
                rival: (Vec3Fp::ints(0, 0, -2_300), 0x8000),
                // Where they are on the fortress. It puts them where it is.
                fixtures: outskirts::fixtures(),
                height: None,
            },
            Self::Breakaway => Plan {
                place: Place::Halyard,
                start: (halyard::START, 0),
                light: 0,
                rival: (halyard::RIVAL, 0x8000),
                fixtures: halyard::fixtures(),
                height: None,
            },
            Self::Umbra => Plan {
                place: Place::Umbra,
                start: (umbra::START, 0),
                light: 9,
                rival: (umbra::RIVAL, 0x8000),
                fixtures: Vec::new(),
                height: None,
            },
        }
    }
}

impl Mission {
    /// The goal that is the one to do now.
    pub fn goal(&self) -> Option<&'static Goal> {
        self.kind.goals().get(self.goal)
    }

    /// How many have to be destroyed for this goal, and how many of those are left.
    pub fn left(&self) -> Option<(usize, usize)> {
        let Goal { objective: Objective::Destroy(kind), spare, .. } = self.goal()? else { return None };
        let all = self.fixtures.iter().filter(|fixture| fixture.kind == *kind);
        // An earlier goal may have asked for some of them.
        let before = self.kind.goals()[..self.goal].iter().rev().find(|goal| goal.objective == Objective::Destroy(*kind));
        let first = before.map_or(all.clone().count(), |goal| goal.spare);
        let left = all.filter(|fixture| fixture.standing()).count();
        Some((first - spare, left.saturating_sub(*spare)))
    }

    /// Guns that were destroyed, and how many there were.
    pub fn guns_down(&self) -> (usize, usize) {
        let guns = self.fixtures.iter().filter(|fixture| fixture.kind.is_gun() && fixture.kind != FixtureKind::Lamp);
        (guns.clone().filter(|fixture| !fixture.standing()).count(), guns.count())
    }

    /// Adds everything that can change a later step. Taken apart by name, so that a new field does not
    /// compile until it is added here.
    pub(crate) fn add_to(&self, sum: &mut Checksum) {
        let Self {
            kind,
            goal,
            since,
            outcome,
            ended,
            fixtures,
            rays: _,
            fall,
            shot,
            blaze,
            gale,
            launch,
            rend,
            gnomon,
            quiet,
            dice,
        } = self;
        sum.add((*kind as i64) << 16 | (*goal as i64) << 8 | outcome.map_or(0, |outcome| outcome as i64 + 1));
        for value in [*since, *ended, u32::from(*quiet), *dice] {
            sum.add(i64::from(value));
        }
        fixtures.iter().for_each(|fixture| fixture.add_to(sum));
        if let Some(fall) = fall {
            fall.add_to(sum);
            shot.add_to(sum);
        }
        if let Some(blaze) = blaze {
            blaze.add_to(sum);
        }
        if let Some(gale) = gale {
            gale.add_to(sum);
        }
        if let Some(launch) = launch {
            launch.add_to(sum);
        }
        if let Some(rend) = rend {
            rend.add_to(sum);
        }
        if let Some(gnomon) = gnomon {
            gnomon.add_to(sum);
        }
    }
}

/// So long that it stays away until it is called.
const AWAY: u16 = 600;

impl World {
    /// A mission from its beginning. The player's mech is the first of [`World::mechs`].
    pub fn for_mission(kind: MissionKind, tuning: Tuning, player: Loadout, rival: Loadout) -> Self {
        let plan = kind.plan();
        // A blade that has a station to cut doesn't go out before that is done.
        let endless = if kind == MissionKind::Breakaway { Fp::ONE } else { tuning.blade_endless };
        let tuning = Tuning { blade_endless: endless, ..tuning };
        let mut world = Self::for_battle(plan.place.arena(), tuning, [&[player], &[rival]], plan.light);
        let battle = world.battle.as_mut().expect("just made");
        battle.starts = vec![plan.start, plan.rival];
        // It is the goals that decide this and not how many are left.
        battle.strength = [u16::MAX; 2];
        battle.full_strength = u16::MAX;
        for (mech, (at, yaw)) in world.mechs.iter_mut().zip([plan.start, plan.rival]) {
            (mech.position, mech.aim_yaw, mech.body_yaw, mech.burn_yaw) = (at, yaw, yaw, yaw);
        }
        let first = &kind.goals()[0];
        world.mechs[0].tanks = first.tanks.then(|| ticks(tuning.tank_burn));
        let mut fixtures: Vec<_> = plan.fixtures.iter().map(|&(kind, at, yaw)| Fixture::new(kind, at, yaw, &tuning)).collect();
        let launch = (kind == MissionKind::Liftoff).then(|| Launch::new(&tuning));
        if launch.is_some() {
            launch::shut_the_rest(&mut fixtures);
        }
        world.giant = (kind == MissionKind::Aftershock).then(|| Giant::new(&mut fixtures, 2));
        let fall = plan.height.zip(first.falls).map(|(height, (to, time))| Fall::new(fp_int(height), to, time(&tuning).to_num()));
        let gale = (kind == MissionKind::Blowout).then(|| Gale::new(world.first_fixture()));
        let gnomon = (kind == MissionKind::Umbra).then(|| Gnomon::new(&world.arena, &tuning));
        world.mission = Some(Mission {
            kind,
            goal: 0,
            since: 0,
            outcome: None,
            ended: 0,
            fixtures,
            rays: Vec::new(),
            fall,
            shot: GreatShot::default(),
            launch,
            blaze: (kind == MissionKind::Flashover).then(|| Blaze::new(&tuning)),
            gale,
            rend: (kind == MissionKind::Breakaway).then(|| Rend::new(&tuning)),
            gnomon,
            quiet: 90,
            dice: 4_241,
        });
        if world.blades_only() {
            world.hang_the_girders();
            world.light_the_blades();
        }
        if world.rend().is_some() {
            // It is out from the start, and the armor open.
            world.mechs[0].blade.stance = Stance::Drawn;
        }
        if world.rocket().is_some() {
            world.set_ship(true);
        }
        let sought = world.sought();
        world.battle.as_mut().expect("just made").make_room(sought);
        world.keep_away();
        // What only comes to stand later.
        world.blow_out();
        world.events.clear();
        world
    }

    /// Keeps everybody out of it whose time has not come.
    fn keep_away(&mut self) {
        let Some(mission) = &self.mission else { return };
        let so_far = &mission.kind.goals()[..=mission.goal.min(mission.kind.goals().len() - 1)];
        // Once the place has broken up nobody comes any more.
        let whole = !so_far.iter().any(|goal| goal.breaks_up);
        let (lands, rival) = (so_far.iter().any(|goal| goal.lands), so_far.iter().any(|goal| goal.rival.is_some()));
        let (lands, rival) = (lands && whole, rival && whole);
        if !rival && let Some(mech) = self.mechs.get_mut(1) {
            mech.down_ticks = AWAY;
        }
        if !lands && let Some(battle) = &mut self.battle {
            battle.troops.iter_mut().for_each(|troop| troop.down_ticks = AWAY);
        }
    }

    /// Sees whether the goal is reached, and what comes of it.
    pub(crate) fn judge(&mut self) {
        let Some(mission) = &self.mission else { return };
        if mission.outcome.is_some() {
            return;
        }
        let me = &self.mechs[0];
        let goals = mission.kind.goals();
        let reached = match goals[mission.goal].objective {
            Objective::Reach(z) => me.position.z <= fp_int(z),
            Objective::Upwind(z) => me.position.z >= fp_int(z),
            Objective::Destroy(_) => mission.left().is_some_and(|(_, left)| left == 0),
            // Or the hall goes first, and there is another behind it.
            Objective::Beat(left) => {
                let spent = mission.blaze.as_ref().is_some_and(|blaze| blaze.left == 0 && !blaze.is_last());
                spent || self.duel_with().is_some_and(|(_, armor)| armor * 100 <= fp_int(left) + Fp::lit("0.05"))
            }
            Objective::Take(_) | Objective::Enter | Objective::GetClear => self.way_to_go().is_some_and(|way| way == 0),
            Objective::Sever(first, end) => {
                mission.rend.as_ref().is_some_and(|rend| (first..end).all(|seam| rend.is_through(seam)))
            }
            Objective::Bore => self.is_through_the_bore(),
            Objective::Seat => self.is_at_the_seat(),
            Objective::Fire => self.has_fired_it(),
            Objective::Hold => launch::over(mission, self.tick, &self.tuning),
            Objective::Board => {
                let aboard = self.rocket().is_some_and(|launch| launch.aboard(me.position, spaceport::DECKS[0]));
                aboard && me.grounded && launch::over(mission, self.tick, &self.tuning)
            }
            Objective::Climb(height) => {
                let there = self.rocket().is_some_and(|launch| launch.aboard(me.position, height));
                there && me.grounded || launch::over(mission, self.tick, &self.tuning)
            }
        };
        // It is down, or gone, or in the city, or has gone up.
        let out_of_time = mission.fall.is_some_and(|fall| fall.left == 0)
            || mission.blaze.as_ref().is_some_and(|blaze| blaze.is_last() && blaze.left == 0)
            || self.giant.as_ref().is_some_and(|giant| giant.arrived() || giant.fuse == Some(0))
            || self.is_all_gone()
            || self.is_outgunned();
        let too_late = out_of_time && !reached;
        if !me.alive() || too_late {
            if self.giant.as_ref().is_some_and(|giant| giant.fuse == Some(0)) {
                self.blow_the_giant();
            }
            self.decide(Outcome::Lost);
            return;
        }
        if !reached {
            self.keep_away();
            return;
        }
        let goal = mission.goal;
        self.tell(0, EventKind::GoalReached { goal });
        let Some(next) = goals.get(goal + 1) else {
            self.decide(Outcome::Won);
            self.blow_the_giant();
            return;
        };
        let (tick, tuning) = (self.tick, self.tuning);
        let mission = self.mission.as_mut().expect("there is one");
        (mission.goal, mission.since) = (goal + 1, tick);
        if let (Some(fall), Some((to, time))) = (&mut mission.fall, next.falls) {
            *fall = Fall::new(fall.height(), to, time(&tuning).to_num());
        }
        if let Some(blaze) = &mut mission.blaze {
            blaze.go_on(next.objective, &tuning);
        }
        if goals[goal].mends {
            let whole = self.rigs[0].body.armor_max;
            self.mechs[0].armor = (self.mechs[0].armor + self.tuning.goal_repair).min(whole);
        }
        if self.mechs[0].tanks.take().is_some() {
            // What was in the engines when the tanks fell off still burns.
            let mech = &mut self.mechs[0];
            mech.burn_ticks = mech.burn_ticks.min(45);
            self.tell(0, EventKind::TanksDropped);
        }
        if next.tanks {
            self.mechs[0].tanks = Some(ticks(self.tuning.tank_burn));
        }
        if let Some(giant) = self.giant.as_mut().filter(|_| next.objective == Objective::GetClear) {
            giant.fuse = Some(giant::fuse(&tuning));
        }
        if next.breaks_up && !goals[goal].breaks_up {
            // Everybody else goes with the place.
            for unit in 1..self.first_fixture() {
                if self.unit(unit).alive {
                    self.hurt(unit, unit, fp_int(30_000), Fp::ZERO, Vec2Fp::ZERO);
                }
            }
        }
        self.begins_for_the_cannon(next.objective);
        if matches!(next.objective, Objective::Beat(_)) {
            self.part_the_arm();
        }
        if let Some(step) = next.step {
            self.take_step(step);
        }
        if next.lands
            && let Some(battle) = &mut self.battle
        {
            // One after the other rather than all at once.
            for (index, troop) in battle.troops.iter_mut().enumerate() {
                troop.down_ticks = 30 + (index % 10) as u16 * 9;
            }
        }
        if let Some(wait) = next.rival
            && let Some(mech) = self.mechs.get_mut(1)
        {
            mech.down_ticks = wait;
        }
        if let Objective::Destroy(kind) = next.objective {
            let mission = self.mission.as_mut().expect("there is one");
            mission.fixtures.iter_mut().filter(|fixture| fixture.kind == kind).for_each(|fixture| fixture.shut = false);
        }
    }

    pub(crate) fn decide(&mut self, outcome: Outcome) {
        let tick = self.tick;
        if let Some(mission) = &mut self.mission {
            (mission.outcome, mission.ended) = (Some(outcome), tick);
        }
        // Nobody comes back from here on.
        if let Some(battle) = &mut self.battle {
            battle.winner = Some(if outcome == Outcome::Won { 0 } else { 1 });
        }
    }

    /// How many ticks are left of a goal that ends by itself, or before it can be reached.
    pub fn time_to_go(&self) -> Option<u32> {
        let mission = self.mission.as_ref()?;
        let lasts = mission.goal()?.lasts?;
        Some(u32::from(ticks(lasts(&self.tuning))).saturating_sub(self.tick.saturating_sub(mission.since)))
    }

    /// How far it still is to the line that has to be reached, or to the great cannon, in metres.
    pub fn way_to_go(&self) -> Option<Fp> {
        let mission = self.mission.as_ref()?;
        match mission.goal()?.objective {
            Objective::Reach(z) => Some((self.mechs[0].position.z - fp_int(z)).max(Fp::ZERO)),
            Objective::Destroy(_) | Objective::Beat(_) | Objective::Sever(..) | Objective::Hold | Objective::Board => None,
            Objective::Bore | Objective::Seat | Objective::Fire => None,
            Objective::Upwind(z) => Some((fp_int(z) - self.mechs[0].position.z).max(Fp::ZERO)),
            Objective::Climb(height) => Some((fp_int(height) - self.mechs[0].position.y).max(Fp::ZERO)),
            Objective::Enter => self.giant.as_ref().map(|giant| giant.way_in(self.mechs[0].position)),
            Objective::GetClear => self.giant.as_ref().map(|giant| giant.way_out(self.mechs[0].position)),
            Objective::Take(near) => Some(((gravamen::CANNON - self.mechs[0].position).length() - fp_int(near)).max(Fp::ZERO)),
        }
    }
}
