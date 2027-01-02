//! Missions: one mech against a place and all that defends it, with goals to reach one after another, a way
//! to win and a way to lose.
//!
//! A mission is a [`Plan`]: where it is, how it begins, what stands there and what the goals are. Each has its plan in a
//! file of its own, and nothing here asks which of them it is. The rest is made of what battles have already, so
//! another mission is another file.

mod aftershock;
mod blowout;
mod breakaway;
mod flashover;
mod freefall;
mod landfall;
mod last_light;
mod liftoff;
mod perigee;
mod rearguard;
mod slackwater;
mod umbra;
mod whiteout;

use crate::aces::Ace;
use crate::arena::Place;
use crate::beacon::Keep;
use crate::blaze::Blaze;
use crate::combat::ENDS;
use crate::deep::{self, Deep};
use crate::drop::Drop;
use crate::fall::Fall;
use crate::fixtures::{Fixture, FixtureKind, Ray};
use crate::gale::{Gale, Stretch};
use crate::gnomon::Gnomon;
use crate::great_shot::GreatShot;
use crate::launch::{self, Launch, Step};
use crate::level::Level;
use crate::loadout::Loadout;
use crate::math::{Fp, Vec2Fp, Vec3Fp, fp_int, mul, ticks};
use crate::places::gravamen;
use crate::plunge::Plunge;
use crate::rend::Rend;
use crate::stand::Part;
use crate::troops::TroopKind;
use crate::tuning::Tuning;
use crate::whiteout::{self as storm, Whiteout};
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
    /// Down from orbit in a shell, and into a garrison that is asleep.
    Freefall,
    /// The last ones left under a cable to orbit, against an army, until the last lift goes up.
    Rearguard,
    /// The last duel, on the way down through the burning air.
    LastLight,
    /// Up the main street of a city that is snowed in, to a bunker that takes three shots and no more.
    Whiteout,
    /// Down to a harbour on the floor of a sea, and after the submarine that hunts over it.
    Slackwater,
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
    /// Get onto the rocket, which has left without the player.
    Catch,
    /// Get to its deck at this height, before what is under that falls away.
    Climb(i32),
    /// Get into the fortress that walks, and then well away from it.
    Enter,
    GetClear,
    /// Fly down the barrel of the cannon, get to where it is aimed from, and fire it.
    Bore,
    Seat,
    Fire,
    /// See out this stretch of a colony's last minutes.
    Breach(Stretch),
    /// Fall until the shell can be left, and then get out of it and down.
    Fall,
    Land,
    /// Wreck so many of those that are parked.
    Wreck(usize),
    /// Answer the last order.
    Choose,
    /// What the last stand asks for: see `stand.rs`.
    Stand(Part),
    /// What the snowed-in city and its bunker ask for: see `whiteout.rs`.
    Storm(storm::Part),
    /// What the floor of the sea asks for: see `deep.rs`.
    Deep(deep::Part),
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
    /// What the command line and the screen call it.
    name: &'static str,
    place: Place,
    goals: &'static [Goal],
    /// The line where the run in is over. Guns shoot faster the nearer to it somebody gets.
    line: i32,
    /// Where the player begins, and the way they face.
    start: (Vec3Fp, u16),
    /// Light mechs on each side.
    light: usize,
    /// What those of the other side are, one after another and over again, five to a squad. Each stays what it is when it
    /// comes back. With none here they are what they are in a battle, and [`World::enlist`] changes any of them later.
    foes: &'static [TroopKind],
    /// Where the other side's full mech appears.
    rival: (Vec3Fp, u16),
    /// Who that is.
    ace: Ace,
    /// Which of their mechs they come in, if it is always the same one: 0 is the first.
    form: Option<u32>,
    /// Percent of all that hits the player which still counts, on easy, normal and hard. What a duel or a place leaves of a
    /// hit comes on top of that. These set how hard one mission is next to the others: see `tests/missions/campaign.rs`.
    counts: [i32; 3],
    /// The same for full mechs on the player's side, and for more on the other. They have the numbers before and after the
    /// rival's.
    friends: &'static [(Vec3Fp, u16)],
    more: &'static [(Vec3Fp, u16)],
    /// Who else is in it, in the place of the other side's first full mech, if whoever turns up is a friend.
    leads: Option<Ace>,
    /// What stands there, and which way each looks.
    fixtures: fn() -> Vec<(FixtureKind, Vec3Fp, u16)>,
    /// How high the place is at first, in kilometres, if it falls.
    height: Option<i32>,
    /// Sets up what no other mission has, once all the rest is there.
    begins: fn(&mut World),
    /// What else happens when a goal is reached and this one is next.
    goes_on: fn(&mut World, &Goal),
    /// Whether it is lost, unless the last goal was reached in this very tick. It always is with the player's mech.
    too_late: fn(&World) -> bool,
    /// What else happens at the end: before a loss is decided, and after a win is.
    ends: fn(&mut World, Outcome),
}

/// What a mission is unless its plan says otherwise.
const USUAL: Plan = Plan {
    name: "",
    place: Place::Colony,
    goals: &[],
    // So far off that there is no run in.
    line: 10_000,
    start: (Vec3Fp::ZERO, 0),
    light: 0,
    foes: &[],
    rival: (Vec3Fp::ZERO, 0),
    ace: Ace::Marrow,
    form: None,
    counts: [50, 75, 100],
    friends: &[],
    more: &[],
    leads: None,
    fixtures: Vec::new,
    height: None,
    begins: |_| {},
    goes_on: |_, _| {},
    too_late: |_| false,
    ends: |_, _| {},
};

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Won,
    Lost,
}

/// How a mission is going.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mission {
    pub kind: MissionKind,
    /// How hard it is on the player, by [`World::set_mission_level`].
    pub level: Level,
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
    /// How the fortress is doing, if it is one.
    pub(crate) keep: Option<Keep>,
    /// How the rocket is doing, if there is one.
    pub launch: Option<Launch>,
    /// How much of the station is cut, if it is one.
    pub(crate) rend: Option<Rend>,
    /// The cannon at the end of the dead fleet, if this is where it is.
    pub(crate) gnomon: Option<Gnomon>,
    /// How the drop from orbit is going, if it begins with one.
    pub(crate) drop: Option<Drop>,
    /// How far down the last duel is, if it is that.
    pub(crate) plunge: Option<Plunge>,
    /// How the snowed-in city and its bunker are doing, if it is there.
    pub(crate) whiteout: Option<Whiteout>,
    /// How it is going on the floor of the sea, if it is there.
    pub(crate) deep: Option<Deep>,
    /// Ticks until the next gun gets its turn.
    pub(crate) quiet: u16,
    pub(crate) dice: u32,
}

impl MissionKind {
    pub const ALL: [Self; 13] = [
        Self::Landfall,
        Self::Perigee,
        Self::Flashover,
        Self::Blowout,
        Self::Liftoff,
        Self::Aftershock,
        Self::Breakaway,
        Self::Umbra,
        Self::Freefall,
        Self::Rearguard,
        Self::LastLight,
        Self::Whiteout,
        Self::Slackwater,
    ];

    fn plan(self) -> &'static Plan {
        match self {
            Self::Landfall => &landfall::PLAN,
            Self::Perigee => &perigee::PLAN,
            Self::Flashover => &flashover::PLAN,
            Self::Blowout => &blowout::PLAN,
            Self::Liftoff => &liftoff::PLAN,
            Self::Aftershock => &aftershock::PLAN,
            Self::Breakaway => &breakaway::PLAN,
            Self::Rearguard => &rearguard::PLAN,
            Self::Umbra => &umbra::PLAN,
            Self::Freefall => &freefall::PLAN,
            Self::LastLight => &last_light::PLAN,
            Self::Whiteout => &whiteout::PLAN,
            Self::Slackwater => &slackwater::PLAN,
        }
    }

    /// What the command line and the screen call it.
    pub fn name(self) -> &'static str {
        self.plan().name
    }

    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mission| mission.name() == name)
    }

    pub fn place(self) -> Place {
        self.plan().place
    }

    pub fn goals(self) -> &'static [Goal] {
        self.plan().goals
    }

    /// Who turns up in it, or whom it is a duel with.
    pub fn ace(self) -> Ace {
        self.plan().ace
    }

    /// Which of their mechs that one comes in, if it doesn't depend on how often they were beaten.
    pub fn form(self) -> Option<u32> {
        self.plan().form
    }

    /// Whether the rival is there from the first moment to the last, and doesn't only turn up.
    pub fn is_a_duel(self) -> bool {
        self.goals()[0].rival.is_some()
    }

    /// How many full mechs are in it, the player's included, and how many of those are on the player's side. They come
    /// first.
    pub fn crew(self) -> (usize, usize) {
        let plan = self.plan();
        (2 + plan.friends.len() + plan.more.len(), 1 + plan.friends.len())
    }

    /// Whether whoever turns up in it is on the player's side.
    pub fn brings_a_friend(self) -> bool {
        !self.plan().friends.is_empty()
    }

    /// Who leads the other side where whoever turns up is a friend, and as which of the full mechs.
    pub fn led_by(self) -> Option<(Ace, usize)> {
        self.plan().leads.map(|ace| (ace, self.crew().1))
    }

    /// The line where the run in is over.
    pub(crate) fn line(self) -> i32 {
        self.plan().line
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

    /// Guns that don't shoot any more, because they are gone or because nothing feeds them.
    pub fn guns_silent(&self) -> usize {
        let guns = self.fixtures.iter().filter(|fixture| fixture.kind.is_gun() && fixture.kind != FixtureKind::Lamp);
        guns.filter(|fixture| !fixture.standing() || fixture.shut).count()
    }

    /// Adds everything that can change a later step. Taken apart by name, so that a new field does not
    /// compile until it is added here.
    pub(crate) fn add_to(&self, sum: &mut Checksum) {
        let Self {
            kind,
            level,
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
            keep,
            launch,
            rend,
            gnomon,
            drop,
            plunge,
            whiteout,
            deep,
            quiet,
            dice,
        } = self;
        sum.add((*kind as i64) << 16 | (*goal as i64) << 8 | outcome.map_or(0, |outcome| outcome as i64 + 1));
        for value in [*since, *ended, u32::from(*quiet), *dice] {
            sum.add(i64::from(value));
        }
        if *level != Level::Hard {
            sum.add(*level as i64);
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
        if let Some(keep) = keep {
            keep.add_to(sum);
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
        if let Some(drop) = drop {
            drop.add_to(sum);
        }
        if let Some(plunge) = plunge {
            plunge.add_to(sum);
        }
        if let Some(whiteout) = whiteout {
            whiteout.add_to(sum);
        }
        if let Some(deep) = deep {
            deep.add_to(sum);
        }
    }
}

/// So long that it stays away until it is called.
pub(crate) const AWAY: u16 = 600;

impl World {
    /// A mission from its beginning. The player's mech is the first of [`World::mechs`].
    pub fn for_mission(kind: MissionKind, tuning: Tuning, player: Loadout, rival: Loadout) -> Self {
        let plan = kind.plan();
        let of = |side: &[(Vec3Fp, u16)], first: Loadout| [&[first][..], &vec![rival; side.len()]].concat();
        let sides = [of(plan.friends, player), of(plan.more, rival)];
        let mut world = Self::for_battle(plan.place.arena(), tuning, [&sides[0], &sides[1]], plan.light);
        let starts = [&[plan.start], plan.friends, &[plan.rival], plan.more].concat();
        let battle = world.battle.as_mut().expect("just made");
        battle.starts.clone_from(&starts);
        // It is the goals that decide this and not how many are left.
        battle.strength = [u16::MAX; 2];
        battle.full_strength = [u16::MAX; 2];
        for (mech, (at, yaw)) in world.mechs.iter_mut().zip(starts) {
            (mech.position, mech.aim_yaw, mech.body_yaw, mech.burn_yaw) = (at, yaw, yaw, yaw);
        }
        for (index, kind) in (plan.light..plan.light * 2).zip(plan.foes.iter().cycle()) {
            world.enlist(index, *kind);
        }
        let first = &plan.goals[0];
        world.mechs[0].tanks = first.tanks.then(|| ticks(tuning.tank_burn));
        let fixtures = (plan.fixtures)().into_iter().map(|(kind, at, yaw)| Fixture::new(kind, at, yaw, &tuning)).collect();
        let fall = plan.height.zip(first.falls).map(|(height, (to, time))| Fall::new(fp_int(height), to, time(&tuning).to_num()));
        world.mission = Some(Mission {
            kind,
            level: Level::Hard,
            goal: 0,
            since: 0,
            outcome: None,
            ended: 0,
            fixtures,
            rays: Vec::new(),
            fall,
            shot: GreatShot::default(),
            blaze: None,
            gale: None,
            keep: None,
            launch: None,
            rend: None,
            gnomon: None,
            drop: None,
            plunge: None,
            whiteout: None,
            deep: None,
            quiet: 90,
            dice: 4_241,
        });
        (plan.begins)(&mut world);
        let sought = world.sought();
        world.battle.as_mut().expect("just made").make_room(sought);
        world.keep_away();
        // What only comes to stand later.
        world.blow_out();
        world.events.clear();
        world
    }

    /// How hard this mission is on the player. How well the rival plays is up to [`World::set_level`]. Can be changed at any
    /// time, and does nothing without a mission.
    pub fn set_mission_level(&mut self, level: Level) {
        if let Some(mission) = &mut self.mission {
            mission.level = level;
        }
    }

    /// What is left of something that hits the player, on this mission's level or so far into a run.
    pub(crate) fn counted(&self, damage: Fp) -> Fp {
        if let Some(damage) = self.counted_on_a_run(damage) {
            return damage;
        }
        let Some(mission) = self.mission.as_ref().filter(|_| damage <= ENDS) else { return damage };
        let share = mission.kind.plan().counts[mission.level as usize];
        if share == 100 { damage } else { mul(damage, fp_int(share) / 100) }
    }

    /// Keeps everybody out of it whose time has not come.
    fn keep_away(&mut self) {
        let Some(mission) = &self.mission else { return };
        let so_far = &mission.kind.goals()[..=mission.goal.min(mission.kind.goals().len() - 1)];
        // Once the place has broken up nobody comes any more.
        let whole = !so_far.iter().any(|goal| goal.breaks_up);
        let (lands, rival) = (so_far.iter().any(|goal| goal.lands), so_far.iter().any(|goal| goal.rival.is_some()));
        // And whoever was beaten for the last time stays away.
        let beats = |goal: &Goal| matches!(goal.objective, Objective::Beat(_));
        let beaten = so_far.iter().any(beats) && !mission.kind.goals()[so_far.len() - 1..].iter().any(beats);
        let (lands, rival) = (lands && whole, rival && whole && !beaten);
        let lands = self.light_ones_are_called().unwrap_or(lands);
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
        let plan = mission.kind.plan();
        let goals = plan.goals;
        let reached = match goals[mission.goal].objective {
            Objective::Reach(z) => me.position.z <= fp_int(z),
            Objective::Upwind(z) => me.position.z >= fp_int(z),
            // Or it is too late for that, which is not the end of it.
            Objective::Destroy(_) => {
                let limited = goals[mission.goal].lasts.is_some();
                (limited && launch::over(mission, self.tick, &self.tuning)) || mission.left().is_some_and(|(_, left)| left == 0)
            }
            Objective::Fall => self.can_break_out() || !self.in_the_shell(),
            Objective::Land => self.has_landed(),
            Objective::Wreck(_) => self.parked_left().is_some_and(|(_, left)| left == 0),
            // They only came for a look, and leave with the rest of it.
            Objective::Beat(left) if mission.drop.is_some() => {
                // One hard blow may take all that they had left.
                let seen_enough = self.mechs[1].armor <= self.rigs[1].body.armor_max / 100 * left;
                if self.mechs[1].alive() { seen_enough } else { self.is_leaving(1) }
            }
            // Whoever is on guard in the snow or in the pens lets the player by in the end, whatever they have left.
            Objective::Beat(left) if mission.whiteout.is_some() || mission.deep.is_some() => self.has_got_past(left),
            // Or the hall goes first, and there is another behind it.
            Objective::Beat(left) => {
                let spent = mission.blaze.as_ref().is_some_and(|blaze| blaze.left == 0 && !blaze.is_last());
                // Not before they are here.
                let here = self.tick > mission.since + u32::from(goals[mission.goal].rival.unwrap_or(0)) + 1;
                spent || here && self.duel_with().is_some_and(|(_, armor)| armor * 100 <= fp_int(left) + Fp::lit("0.05"))
            }
            Objective::Take(_) | Objective::Enter | Objective::GetClear => self.way_to_go().is_some_and(|way| way == 0),
            Objective::Sever(first, end) => {
                mission.rend.as_ref().is_some_and(|rend| (first..end).all(|seam| rend.is_through(seam)))
            }
            Objective::Bore => self.is_through_the_bore(),
            Objective::Seat => self.is_at_the_seat(),
            Objective::Fire => self.has_fired_it(),
            Objective::Hold => launch::over(mission, self.tick, &self.tuning),
            Objective::Breach(stretch) => self.is_past(stretch),
            Objective::Choose => self.has_answered(),
            Objective::Catch => self.rocket().is_some_and(|launch| launch.caught.is_some()),
            Objective::Stand(part) => self.stood(part),
            Objective::Storm(part) => self.weathered(part),
            Objective::Deep(part) => self.surfaced(part),
            Objective::Climb(height) => {
                self.rocket().is_some_and(|launch| launch.aboard(me.position, height))
                    || launch::over(mission, self.tick, &self.tuning)
            }
        };
        if !me.alive() || (!reached && (plan.too_late)(self)) {
            (plan.ends)(self, Outcome::Lost);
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
            (plan.ends)(self, Outcome::Won);
            return;
        };
        let (tick, tuning) = (self.tick, self.tuning);
        let mission = self.mission.as_mut().expect("there is one");
        (mission.goal, mission.since) = (goal + 1, tick);
        if let (Some(fall), Some((to, time))) = (&mut mission.fall, next.falls) {
            fall.go_on(to, time(&tuning).to_num());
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
        (plan.goes_on)(self, next);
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
            Objective::Destroy(_) | Objective::Beat(_) | Objective::Sever(..) | Objective::Hold => None,
            Objective::Bore | Objective::Seat | Objective::Fire => None,
            Objective::Land | Objective::Wreck(_) => None,
            Objective::Fall => Some((self.mechs[0].position.y - fp_int(crate::drop::OPENS)).max(Fp::ZERO)),
            Objective::Choose => None,
            Objective::Catch => self.rocket().map(|launch| launch.away(self.mechs[0].position)),
            Objective::Stand(_) | Objective::Storm(_) | Objective::Deep(_) => None,
            Objective::Breach(stretch) => self.way_past(stretch),
            Objective::Upwind(z) => Some((fp_int(z) - self.mechs[0].position.z).max(Fp::ZERO)),
            Objective::Climb(height) => Some((fp_int(height) - self.mechs[0].position.y).max(Fp::ZERO)),
            Objective::Enter => self.giant.as_ref().map(|giant| giant.way_in(self.mechs[0].position)),
            Objective::GetClear => self.giant.as_ref().map(|giant| giant.way_out(self.mechs[0].position)),
            Objective::Take(near) => Some(((gravamen::CANNON - self.mechs[0].position).length() - fp_int(near)).max(Fp::ZERO)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blade::Stance;
    use crate::mech::Input;

    /// A moment into it.
    fn begun(kind: MissionKind, level: Level) -> World {
        let mut world = World::for_mission(kind, Tuning::default(), Loadout::default(), Loadout::default());
        world.set_mission_level(level);
        // The last duel begins with a look at each other.
        for _ in 0..if kind == MissionKind::LastLight { 600 } else { 1 } {
            world.step(&vec![Input::default(); kind.crew().0]);
        }
        world
    }

    #[test]
    fn the_level_counts_in_every_mission_whatever_the_place_makes_of_a_hit() {
        for kind in MissionKind::ALL {
            let counts = kind.plan().counts;
            assert!(counts.is_sorted(), "{}: {counts:?}", kind.name());
            let lost = Level::ALL.map(|level| {
                let mut world = begun(kind, level);
                let before = world.mechs[0].armor;
                world.hurt(0, 1, fp_int(200), Fp::ZERO, Vec2Fp::ZERO);
                before - world.mechs[0].armor
            });
            assert!(lost[2] > 0, "{}", kind.name());
            // Next to hard, but for what is lost in rounding.
            for (lost_here, share) in lost.into_iter().zip(counts) {
                let off = mul(lost_here, fp_int(counts[2]) / 100) - mul(lost[2], fp_int(share) / 100);
                assert!(off.abs() < 1, "{}: {lost:?} for {counts:?}", kind.name());
            }
        }
    }

    #[test]
    fn what_is_meant_to_end_it_does_on_every_level() {
        for (kind, level) in MissionKind::ALL.into_iter().flat_map(|kind| Level::ALL.map(|level| (kind, level))) {
            let mut world = begun(kind, level);
            world.hurt(0, 0, fp_int(30_000), Fp::ZERO, Vec2Fp::ZERO);
            assert!(!world.mechs[0].alive(), "{} on {}", kind.name(), level.name());
            // Nor does it matter that everything on it stands open.
            let mut world = begun(kind, level);
            let mech = &mut world.mechs[0];
            (mech.blade.stance, mech.chest.windup, mech.core.molted) = (Stance::Drawn, 9, true);
            world.hurt(0, 0, fp_int(30_000), Fp::ZERO, Vec2Fp::ZERO);
            assert!(!world.mechs[0].alive(), "{} on {} with its blade out", kind.name(), level.name());
        }
    }
}
