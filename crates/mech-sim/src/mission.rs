//! Missions: one mech against a place and all that defends it, with goals to reach one after another, a way
//! to win and a way to lose.
//!
//! A mission is a [`Plan`]: where it is, how it begins, what stands there and what the goals are. The rest is
//! made of what battles have already, so another mission is another plan.

use crate::arena::Place;
use crate::blaze::Blaze;
use crate::fall::Fall;
use crate::fixtures::{Fixture, FixtureKind, Ray};
use crate::great_shot::GreatShot;
use crate::loadout::Loadout;
use crate::math::{Fp, Vec2Fp, Vec3Fp, fp_int, ticks};
use crate::places::candlemas::{self, HALLS};
use crate::places::{cape, gravamen};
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
}

/// What has to be done.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Objective {
    /// Get this far toward -z.
    Reach(i32),
    /// Destroy these, all but as many as the goal spares.
    Destroy(FixtureKind),
    /// Get this near to the heart.
    Catch(i32),
    /// Bring the rival's armor down to this many percent.
    Beat(i32),
}

/// A time that can be tuned.
type Seconds = fn(&Tuning) -> Fp;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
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
    /// The whole place breaks up under everybody else, and its heart falls on alone.
    pub breaks_up: bool,
    /// The player has the great shot.
    pub great_shot: bool,
    /// Reaching it gives the player some armor back.
    mends: bool,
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
    /// Where the heart of a falling ship is, and how fast it falls ahead of the rest.
    pub(crate) heart: Vec3Fp,
    pub(crate) heart_speed: Fp,
    pub shot: GreatShot,
    /// How the ship burns, if it is one.
    pub(crate) blaze: Option<Blaze>,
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
        gap: Some(18),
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
        gap: Some(190),
        rival: Some(1_500),
        ..PLAIN
    },
    Goal {
        objective: Objective::Catch(900),
        order: "CATCH ITS HEART",
        falls: Some((0, |tuning| tuning.last_fall)),
        gap: Some(13),
        tanks: true,
        breaks_up: true,
        ..PLAIN
    },
    Goal {
        objective: Objective::Destroy(FixtureKind::Heart),
        order: "GATHER EVERYTHING FOR ONE SHOT",
        gap: Some(34),
        breaks_up: true,
        great_shot: true,
        ..PLAIN
    },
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

impl MissionKind {
    pub const ALL: [Self; 3] = [Self::Landfall, Self::Perigee, Self::Flashover];

    /// What the command line and the screen call it.
    pub fn name(self) -> &'static str {
        match self {
            Self::Landfall => "landfall",
            Self::Perigee => "perigee",
            Self::Flashover => "flashover",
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
        }
    }

    /// The line where the run in is over. Guns shoot faster the nearer to it somebody gets.
    pub(crate) fn line(self) -> i32 {
        match self {
            Self::Landfall => cape::SHORE,
            Self::Perigee => gravamen::BOW,
            Self::Flashover => HALLS[0].to,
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
        let Self { kind, goal, since, outcome, ended, fixtures, rays: _, fall, heart, heart_speed, shot, blaze, quiet, dice } =
            self;
        sum.add((*kind as i64) << 16 | (*goal as i64) << 8 | outcome.map_or(0, |outcome| outcome as i64 + 1));
        for value in [*since, *ended, u32::from(*quiet), *dice] {
            sum.add(i64::from(value));
        }
        fixtures.iter().for_each(|fixture| fixture.add_to(sum));
        if let Some(fall) = fall {
            fall.add_to(sum);
            sum.vec3(*heart);
            sum.fp(*heart_speed);
            shot.add_to(sum);
        }
        if let Some(blaze) = blaze {
            blaze.add_to(sum);
        }
    }
}

/// So long that it stays away until it is called.
const AWAY: u16 = 600;

impl World {
    /// A mission from its beginning. The player's mech is the first of [`World::mechs`].
    pub fn for_mission(kind: MissionKind, tuning: Tuning, player: Loadout, rival: Loadout) -> Self {
        let plan = kind.plan();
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
        let fixtures = plan.fixtures.iter().map(|&(kind, at, yaw)| Fixture::new(kind, at, yaw, &tuning)).collect();
        let fall = plan.height.zip(first.falls).map(|(height, (to, time))| Fall::new(fp_int(height), to, time(&tuning).to_num()));
        let mut mission = Mission {
            kind,
            goal: 0,
            since: 0,
            outcome: None,
            ended: 0,
            fixtures,
            rays: Vec::new(),
            fall,
            heart: gravamen::HEART,
            heart_speed: Fp::ZERO,
            shot: GreatShot::default(),
            blaze: (kind == MissionKind::Flashover).then(|| Blaze::new(&tuning)),
            quiet: 90,
            dice: 4_241,
        };
        if mission.fall.is_some() {
            world.drop_the_heart(&mut mission);
        }
        world.mission = Some(mission);
        if world.blades_only() {
            world.hang_the_girders();
            world.light_the_blades();
        }
        world.keep_away();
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
            Objective::Destroy(_) => mission.left().is_some_and(|(_, left)| left == 0),
            // Not before it has met the air and slowed down.
            Objective::Catch(_) => {
                self.tick.saturating_sub(mission.since) > 300
                    && mission.heart_speed < 160
                    && self.way_to_go().is_some_and(|way| way == 0)
            }
            // Or the hall goes first, and there is another behind it.
            Objective::Beat(left) => {
                let spent = mission.blaze.as_ref().is_some_and(|blaze| blaze.left == 0 && !blaze.is_last());
                spent || self.duel_with().is_some_and(|(_, armor)| armor * 100 <= fp_int(left) + Fp::lit("0.05"))
            }
        };
        // It is down, or gone.
        let out_of_time = mission.fall.is_some_and(|fall| fall.left == 0)
            || mission.blaze.as_ref().is_some_and(|blaze| blaze.is_last() && blaze.left == 0);
        let too_late = out_of_time && !reached;
        if !me.alive() || too_late {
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
        if next.breaks_up && !goals[goal].breaks_up {
            // Everybody else goes with the place.
            for unit in 1..self.first_fixture() {
                if self.unit(unit).alive {
                    self.hurt(unit, unit, fp_int(30_000), Fp::ZERO, Vec2Fp::ZERO);
                }
            }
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

    fn decide(&mut self, outcome: Outcome) {
        let tick = self.tick;
        if let Some(mission) = &mut self.mission {
            (mission.outcome, mission.ended) = (Some(outcome), tick);
        }
        // Nobody comes back from here on.
        if let Some(battle) = &mut self.battle {
            battle.winner = Some(if outcome == Outcome::Won { 0 } else { 1 });
        }
    }

    /// How far it still is to the line that has to be reached, or until the heart is near enough, in metres.
    pub fn way_to_go(&self) -> Option<Fp> {
        let mission = self.mission.as_ref()?;
        match mission.goal()?.objective {
            Objective::Reach(z) => Some((self.mechs[0].position.z - fp_int(z)).max(Fp::ZERO)),
            Objective::Destroy(_) | Objective::Beat(_) => None,
            Objective::Catch(near) => Some(((mission.heart - self.mechs[0].position).length() - fp_int(near)).max(Fp::ZERO)),
        }
    }
}
