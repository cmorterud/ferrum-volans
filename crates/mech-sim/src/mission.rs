//! Missions: one mech against a place and all that defends it, with goals to reach one after another, a way
//! to win and a way to lose.
//!
//! A mission is a [`Plan`]: where it is, how it begins, what stands there and what the goals are. The rest is
//! made of what battles have already, so another mission is another plan.

use crate::arena::Place;
use crate::fixtures::{Fixture, FixtureKind, Ray};
use crate::loadout::Loadout;
use crate::math::{Fp, Vec3Fp, fp_int, ticks};
use crate::places::cape;
use crate::tuning::Tuning;
use crate::world::{Checksum, EventKind, World};

/// The missions there are.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum MissionKind {
    /// Across the open sea to a fortress on a cape, and into it.
    Landfall,
}

/// What has to be done.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Objective {
    /// Get this far toward -z.
    Reach(i32),
    /// Destroy every one of these.
    Destroy(FixtureKind),
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Goal {
    pub objective: Objective,
    /// What the screen says while it is the one to do.
    pub order: &'static str,
    /// The light mechs of both sides come down when it begins, and keep coming.
    lands: bool,
    /// The other side's full mech does.
    rival: bool,
}

/// All that makes one mission different from another.
struct Plan {
    place: Place,
    /// Where the player begins, and the way they face.
    start: (Vec3Fp, u16),
    /// Whether it carries tanks for a long burn, until the first goal is reached.
    tanks: bool,
    /// Light mechs on each side.
    light: usize,
    /// Where the other side's full mech appears.
    rival: (Vec3Fp, u16),
    fixtures: Vec<(FixtureKind, Vec3Fp)>,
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
    pub outcome: Option<Outcome>,
    /// The tick it was decided in, which is how long it took.
    pub ended: u32,
    pub fixtures: Vec<Fixture>,
    /// Every line that a gun burned along or warned of in the last step. Worked out anew each time.
    pub rays: Vec<Ray>,
    /// Ticks until the next gun gets its turn.
    pub(crate) quiet: u16,
    pub(crate) dice: u32,
}

const LANDFALL: &[Goal] = &[
    Goal { objective: Objective::Reach(cape::SHORE), order: "CROSS THE WATER", lands: false, rival: false },
    Goal { objective: Objective::Destroy(FixtureKind::Generator), order: "DESTROY THE GENERATORS", lands: true, rival: false },
    Goal { objective: Objective::Destroy(FixtureKind::Lamp), order: "PUT OUT THE LIGHT", lands: false, rival: true },
];

impl MissionKind {
    pub const ALL: [Self; 1] = [Self::Landfall];

    /// What the command line and the screen call it.
    pub fn name(self) -> &'static str {
        match self {
            Self::Landfall => "landfall",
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
        }
    }

    fn plan(self) -> Plan {
        match self {
            Self::Landfall => Plan {
                place: Place::Cape,
                start: (cape::START, 0),
                tanks: true,
                light: 10,
                rival: (Vec3Fp::ints(0, 96, -6_540), 0x8000),
                fixtures: cape::fixtures(),
            },
        }
    }
}

impl Mission {
    /// How many there are of what has to be destroyed now, and how many of those are left.
    pub fn left(&self) -> Option<(usize, usize)> {
        let Objective::Destroy(kind) = self.kind.goals().get(self.goal)?.objective else { return None };
        let all = self.fixtures.iter().filter(|fixture| fixture.kind == kind);
        Some((all.clone().count(), all.filter(|fixture| fixture.standing()).count()))
    }

    /// Guns that were destroyed, and how many there were.
    pub fn guns_down(&self) -> (usize, usize) {
        let guns = self.fixtures.iter().filter(|fixture| fixture.kind.is_gun() && fixture.kind != FixtureKind::Lamp);
        (guns.clone().filter(|fixture| !fixture.standing()).count(), guns.count())
    }

    /// Adds everything that can change a later step. Taken apart by name, so that a new field does not
    /// compile until it is added here.
    pub(crate) fn add_to(&self, sum: &mut Checksum) {
        let Self { kind, goal, outcome, ended, fixtures, rays: _, quiet, dice } = self;
        sum.add((*kind as i64) << 16 | (*goal as i64) << 8 | outcome.map_or(0, |outcome| outcome as i64 + 1));
        for value in [*ended, u32::from(*quiet), *dice] {
            sum.add(i64::from(value));
        }
        fixtures.iter().for_each(|fixture| fixture.add_to(sum));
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
        world.mechs[0].tanks = plan.tanks.then(|| ticks(tuning.tank_burn));
        // Guns look out over the sea.
        let fixtures = plan.fixtures.iter().map(|&(kind, at)| Fixture::new(kind, at, 0x8000, &tuning)).collect();
        world.mission =
            Some(Mission { kind, goal: 0, outcome: None, ended: 0, fixtures, rays: Vec::new(), quiet: 90, dice: 4_241 });
        world.keep_away();
        world
    }

    /// Keeps everybody out of it whose time has not come.
    fn keep_away(&mut self) {
        let Some(mission) = &self.mission else { return };
        let so_far = &mission.kind.goals()[..=mission.goal.min(mission.kind.goals().len() - 1)];
        let (lands, rival) = (so_far.iter().any(|goal| goal.lands), so_far.iter().any(|goal| goal.rival));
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
        if !me.alive() {
            self.decide(Outcome::Lost);
            return;
        }
        let goals = mission.kind.goals();
        let reached = match goals[mission.goal].objective {
            Objective::Reach(z) => me.position.z <= fp_int(z),
            Objective::Destroy(_) => mission.left().is_some_and(|(_, left)| left == 0),
        };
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
        self.mission.as_mut().expect("there is one").goal += 1;
        let whole = self.rigs[0].body.armor_max;
        self.mechs[0].armor = (self.mechs[0].armor + self.tuning.goal_repair).min(whole);
        if self.mechs[0].tanks.take().is_some() {
            // What was in the engines when the tanks fell off still burns.
            let mech = &mut self.mechs[0];
            mech.burn_ticks = mech.burn_ticks.min(45);
            self.tell(0, EventKind::TanksDropped);
        }
        if next.lands
            && let Some(battle) = &mut self.battle
        {
            // One after the other rather than all at once.
            for (index, troop) in battle.troops.iter_mut().enumerate() {
                troop.down_ticks = 30 + (index % 10) as u16 * 9;
            }
        }
        if next.rival
            && let Some(mech) = self.mechs.get_mut(1)
        {
            mech.down_ticks = 150;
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

    /// How far it still is to the line that has to be reached, in metres.
    pub fn way_to_go(&self) -> Option<Fp> {
        let mission = self.mission.as_ref()?;
        match mission.kind.goals().get(mission.goal)?.objective {
            Objective::Reach(z) => Some((self.mechs[0].position.z - fp_int(z)).max(Fp::ZERO)),
            Objective::Destroy(_) => None,
        }
    }
}
