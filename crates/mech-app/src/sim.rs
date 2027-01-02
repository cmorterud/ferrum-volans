//! Runs the simulation, and works out where things are between its ticks.

use crate::aces;
use crate::campaign;
use crate::cinema::Stage;
use crate::design::{self, Designs};
use crate::entrance;
use crate::foresee::{self, Coming, Foresees};
use crate::grab;
use crate::lesson::Lesson;
use crate::online::Online;
use crate::replay::tape::{Recorder, Start};
use crate::replay::{self, Plays};
use crate::{Options, controls::Controls, mission, nerve, rearguard, survival};
use bevy::app::{RunFixedMainLoop, RunFixedMainLoopSystems};
use bevy::prelude::*;
use mech_art::places::tether::Surging;
use mech_sim::{
    Ace, Army, Blow, Bot, Current, EventKind, Input, Level, Loadout, Mech, MissionKind, Outcome, Place, Rival, RunStage, Surge,
    TICKS_PER_SECOND, Target, Troop, TroopKind, Tuning, Unit, World as SimWorld,
};
use std::f32::consts::TAU;
use std::time::Duration;

/// Which mech the person at the screen drives. Bots have the ones after it.
pub const PLAYER: usize = 0;
/// How many full mechs are always there to be drawn: the player's and the bot's. In free roam the second
/// stands aside. A battle adds more when it first needs them.
pub const CREW: usize = 2;

/// How readily the bots draw their blades, from 0 for never to 100. The levels take some off that.
const EAGER: u8 = 30;

/// What kind of match it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Fight {
    /// Against one bot.
    #[default]
    Duel,
    /// Two sides, each with so many full mechs and so many light ones.
    Battle { full: u8, light: u8 },
    /// Against one that never attacks, with a nerve and a core that fill by themselves (`mech_sim::Target`).
    Practice,
    /// The same with somebody who hands out the moves one at a time (`lesson.rs`), always in the same place.
    Lesson,
    /// Nobody but the player, who can't be hurt.
    Roam,
    /// Against somebody at another copy of the game (`online.rs`).
    Online,
    /// A battle with them on the same side.
    Together { full: u8, light: u8 },
    /// One mech against a place and all that defends it.
    Mission(MissionKind),
    /// A duel against this ace in the last of their mechs, where the campaign says (`campaign::HUNTS`).
    Hunt(Ace),
    /// One fight of a survival run (`survival.rs`), which says where it is and what it asks for.
    Run(RunStage),
}

/// Which mech this is of which side. The first of each side is made of the design picked for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Role {
    /// 0 for the player's.
    pub side: usize,
    pub place: usize,
}

/// What somebody is to the player.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Team {
    Own,
    Friend,
    Foe,
}

impl Fight {
    /// The battle there is to pick.
    pub const BATTLE: Self = Self::Battle { full: 3, light: 15 };
    /// The one for two.
    pub const TOGETHER: Self = Self::Together { full: 3, light: 15 };
    pub const ALL: [Self; 4] = [Self::Duel, Self::BATTLE, Self::Practice, Self::Roam];

    /// What it is called in the file with the settings.
    pub fn name(self) -> &'static str {
        match self {
            Self::Duel => "duel",
            Self::Battle { .. } => "battle",
            Self::Practice => "practice",
            Self::Lesson => "first-flight",
            Self::Roam => "roam",
            Self::Online => "online",
            Self::Together { .. } => "online-battle",
            Self::Mission(kind) => kind.name(),
            Self::Run(_) => "survival",
            Self::Hunt(ace) => match ace {
                Ace::Marrow => "hunt-marrow",
                Ace::Odile => "hunt-odile",
                Ace::Hush => "hunt-hush",
                Ace::Anneke => "hunt-anneke",
                Ace::Merrin => "hunt-merrin",
                Ace::Patience => "hunt-patience",
                Ace::Volans => "hunt-volans",
                Ace::Penitent => "hunt-penitent",
                Ace::Verdict => "hunt-verdict",
                Ace::Vigil => "hunt-vigil",
                Ace::Cinder => "hunt-cinder",
                Ace::Marshal => "hunt-marshal",
            },
        }
    }

    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|fight| fight.name() == name)
    }

    /// A battle of the size that was asked for, such as `3x15` a side.
    pub fn battle_of(size: &str) -> Option<Self> {
        let (full, light) = size.split_once('x')?;
        let (full, light) = (full.parse::<u8>().ok()?, light.parse::<u8>().ok()?);
        ((1..=6).contains(&full) && light <= 120).then_some(Self::Battle { full, light })
    }

    /// A mission, a hunt or the first flight by its name, or a duel in an arena, or a battle there if `-battle` follows.
    pub fn at(name: &str) -> Option<(Place, Self)> {
        if let Some(kind) = MissionKind::named(name) {
            return Some((kind.place(), Self::Mission(kind)));
        }
        if name == Self::Lesson.name() {
            return Some((Place::Colony, Self::Lesson));
        }
        if let Some(hunt) = campaign::HUNTS.iter().find(|hunt| Self::Hunt(hunt.ace).name() == name) {
            return Some((hunt.place, Self::Hunt(hunt.ace)));
        }
        let (name, fight) = name.strip_suffix("-battle").map_or((name, Self::Duel), |name| (name, Self::BATTLE));
        Place::named(name).map(|place| (place, fight)).filter(|(place, fight)| fight.fits(*place))
    }

    /// Where it is fought, if that isn't to be picked.
    pub fn place(self) -> Option<Place> {
        match self {
            Self::Mission(kind) => Some(kind.place()),
            Self::Hunt(ace) => campaign::hunt(ace).map(|hunt| hunt.place),
            Self::Run(stage) => Some(stage.place()),
            _ => None,
        }
    }

    /// Whether it is one of those on the campaign's page.
    pub fn is_of_campaign(self) -> bool {
        matches!(self, Self::Mission(_) | Self::Hunt(_))
    }

    /// The survival run that it is a part of, if it is.
    pub fn run(self) -> Option<RunStage> {
        if let Self::Run(stage) = self { Some(stage) } else { None }
    }

    /// Whether there is a level to pick for it.
    pub fn has_levels(self) -> bool {
        matches!(self, Self::Duel | Self::Battle { .. } | Self::Mission(_) | Self::Hunt(_))
    }

    /// Whether somebody at another copy of the game is in it.
    pub fn is_online(self) -> bool {
        matches!(self, Self::Online | Self::Together { .. })
    }

    /// What the two are in who have met to fight this.
    pub fn online_in(world: &SimWorld) -> Self {
        match &world.battle {
            Some(battle) => {
                let (full, light) = (world.mechs.len() / 2, battle.troops.len() / 2);
                Self::Together { full: full as u8, light: light as u8 }
            }
            None => Self::Online,
        }
    }

    /// Whether it can be fought there.
    pub fn fits(self, place: Place) -> bool {
        match self {
            Self::Duel | Self::Practice | Self::Roam | Self::Online => !Place::OF_MISSIONS.contains(&place),
            Self::Lesson => place == Place::Colony,
            Self::Battle { .. } | Self::Together { .. } => place.holds_battles(),
            Self::Mission(_) | Self::Hunt(_) | Self::Run(_) => self.place() == Some(place),
        }
    }

    /// How many full mechs are in it, the player's included.
    pub fn crew(self) -> usize {
        match self {
            Self::Duel | Self::Practice | Self::Lesson | Self::Hunt(_) | Self::Online => 2,
            Self::Mission(kind) => kind.crew().0,
            Self::Battle { full, .. } | Self::Together { full, .. } => usize::from(full) * 2,
            Self::Roam => 1,
            Self::Run(stage) => 1 + stage.trial().foes(),
        }
    }

    /// How many full mechs are on the player's side, the player included.
    fn ours(self) -> usize {
        match self {
            Self::Battle { full, .. } | Self::Together { full, .. } => usize::from(full).max(1),
            Self::Mission(kind) => kind.crew().1,
            _ => 1,
        }
    }

    /// Whose a full mech is, by its place in the simulation. In free roam the second is still the rival's,
    /// though it isn't there.
    pub fn role(self, mech: usize) -> Role {
        let full = self.ours();
        Role { side: mech / full, place: mech % full }
    }

    /// Whether there is such a full mech. Those drawn for a battle are still there in a smaller fight after it, for
    /// the next battle, and have no role until then.
    pub fn has(self, mech: usize) -> bool {
        mech < self.crew().max(CREW)
    }

    /// The place in the simulation of the mech that a side's picked design is for.
    pub fn lead(self, side: usize) -> usize {
        side * self.ours()
    }
}

#[derive(Resource)]
pub struct Sim {
    pub world: SimWorld,
    fight: Fight,
    /// How well the bots play.
    level: Level,
    /// What the one on a practice range does.
    target: Target,
    /// What the light mechs of the other side in a battle are, one after another, if it isn't left to the battle.
    enemies: Vec<TroopKind>,
    /// And what the battle has there, if it is.
    army: Army,
    /// Whether a battle has relays and siege guns to fight over.
    goals: bool,
    /// Whether the duel is one of nothing but blades.
    sabers: bool,
    /// What the picked mech of each side was made of, whoever flies it by now.
    built: Vec<Loadout>,
    /// The ace who was to come, and how often they had been beaten before.
    guest: Option<(Ace, u32)>,
    /// The mechs one tick earlier, to draw between.
    before: Vec<Mech>,
    light_before: Vec<Troop>,
    /// Who drives every mech but the player's, in order. In a battle for two they are only known here to look ahead with, and
    /// come after the other pilot.
    pub(crate) bots: Vec<Bot>,
    /// A mission as it was when the last of its goals was reached, to go on from.
    kept: Option<(SimWorld, Vec<Bot>)>,
    /// How often the player went on from there, and how many ticks of flying that threw away.
    again: (u32, u32),
    /// Whether the player has yet to see an ace arrive.
    opens: bool,
    /// How far the player is with learning to fly.
    lesson: Option<Lesson>,
    /// A cut that is about to end somebody.
    pub coming: Option<Coming>,
    /// What the camera shows of a mission by itself.
    pub stage: Stage,
    /// Of a duel over a network, and of nothing else.
    pub far: Option<Far>,
    /// The player's own numbers, while the two of that have the same ones.
    own: Option<Tuning>,
    /// Whether the player's side came in flying.
    flew_in: bool,
    /// Of a fight that is watched again, and of nothing else.
    pub plays: Option<Box<Plays>>,
}

/// What there is to know here of whoever is at the other end of a network.
#[derive(Clone, Debug, Default)]
pub struct Far {
    /// Ticks since the first match. The world's own begin again with each.
    pub tick: u32,
    /// Whether it goes on, with both of them there.
    pub runs: bool,
    /// The last that is known of what they do.
    pub does: Input,
    /// How far from where it is each unit is drawn, before the last tick and after it. It was thought to be there. Mostly that is
    /// their mech, and hardly ever somebody who only acted in another way because of it.
    pub off: Vec<[Vec3; 2]>,
}

/// Everybody but the player, to look ahead with: the bots, and whoever is at the other end of a network as if they went on
/// with what they did last.
#[derive(Clone)]
pub struct Others {
    does: Option<Input>,
    bots: Vec<Bot>,
}

impl Others {
    /// What all of them do in the next tick, after what the player does.
    pub fn after(&mut self, own: Input, world: &SimWorld) -> Vec<Input> {
        let mut inputs: Vec<Input> = std::iter::once(own).chain(self.does).collect();
        let first = inputs.len();
        inputs.extend(self.bots.iter_mut().enumerate().map(|(index, bot)| bot.think(world, first + index)));
        inputs
    }
}

/// How many ticks the look at an ace takes that a duel against them begins with.
const OPENING: u32 = 135;
/// For how many ticks from the start their name is over what a mission shows by itself.
const NAMED: u32 = 300;
/// How many ticks into a battle an ace may turn up.
const TURNS_UP: u32 = 30 * TICKS_PER_SECOND as u32;

impl Sim {
    /// The player's mech is made of the first loadout and the rival's of the second, and bots drive all but
    /// the player's. There may be more loadouts than the fight has mechs. What draws the
    /// arena looks at [`Sim::place`] and follows.
    pub fn new(place: Place, fight: Fight, tuning: Tuning, loadouts: &[Loadout]) -> Self {
        let mut world = match fight {
            Fight::Battle { light, .. } => {
                let of = |mech: usize| match fight.role(mech) {
                    Role { side, place: 0 } => loadouts[side],
                    role => design::hired(role).loadout,
                };
                let crew: Vec<Loadout> = (0..fight.crew()).map(of).collect();
                let (ours, theirs) = crew.split_at(crew.len() / 2);
                SimWorld::for_battle(place.arena(), tuning, [ours, theirs], usize::from(light))
            }
            Fight::Mission(kind) => SimWorld::for_mission(kind, tuning, loadouts[0], loadouts[1]),
            Fight::Practice => SimWorld::for_practice(place.arena(), tuning, &loadouts[..2], Target::default()),
            Fight::Run(stage) => {
                let foes: Vec<Loadout> = survival::foes(stage).iter().map(|foe| foe.loadout).collect();
                SimWorld::for_survival(stage, tuning, loadouts[0], &foes)
            }
            Fight::Lesson => SimWorld::for_practice(place.arena(), tuning, &loadouts[..2], Target::Stands),
            _ => SimWorld::with_loadouts(place.arena(), tuning, &loadouts[..fight.crew()]),
        };
        // Whatever the level, near misses and speed are to make it no harder there.
        if matches!(fight, Fight::Battle { .. } | Fight::Mission(_)) {
            (0..world.mechs.len()).filter(|mech| *mech != PLAYER).for_each(|mech| world.set_rewards(mech, Level::Normal));
        }
        if matches!(fight, Fight::Battle { .. }) {
            world.cover(PLAYER, Level::Hard);
        }
        // On the station it is about blades, for both.
        let eager = if fight == Fight::Mission(MissionKind::Breakaway) { 100 } else { EAGER };
        let bot = |index: usize| Bot::new(index as u32, world.mechs[index].aim_yaw).with_blade(eager);
        let bots = (1..world.mechs.len()).map(bot).collect();
        Self {
            before: world.mechs.clone(),
            light_before: light(&world).to_vec(),
            world,
            fight,
            level: Level::Hard,
            target: Target::default(),
            enemies: Vec::new(),
            army: Army::Rockets,
            goals: false,
            sabers: false,
            built: loadouts.to_vec(),
            guest: None,
            bots,
            kept: None,
            again: (0, 0),
            opens: false,
            lesson: (fight == Fight::Lesson).then(Lesson::new),
            coming: None,
            stage: Stage::default(),
            far: None,
            own: None,
            flew_in: false,
            plays: None,
        }
    }

    /// All that it takes to begin this fight once more, as it stands before its first tick.
    pub fn start(&self) -> Start {
        Start {
            place: self.place(),
            fight: self.fight,
            tuning: self.world.tuning,
            level: self.level,
            target: self.target,
            enemies: self.enemies.clone(),
            army: self.army,
            goals: self.goals,
            sabers: self.sabers,
            guest: self.guest,
            flew_in: self.flew_in,
        }
    }

    /// What the mechs on each side are made of, as they were asked for.
    pub fn built(&self) -> &[Loadout] {
        &self.built
    }

    /// The fight that began like this, with these mechs.
    pub fn again(start: &Start, loadouts: &[Loadout]) -> Self {
        let (ace, beaten) = start.guest.unzip();
        let mut sim = Self::new(start.place, start.fight, start.tuning, loadouts)
            .facing(&start.enemies)
            .fielding(start.army)
            .with_goals(start.goals)
            .at(start.level)
            .on(start.target)
            .against(ace, beaten.unwrap_or(0))
            .with_only_sabers(start.sabers);
        if start.flew_in {
            sim.come_flying();
        }
        // Nobody is shown around a second time.
        sim.opens = false;
        sim
    }

    /// A fight over a network, as it is before its first tick. The bots stay at home. `own` is what other fights go by.
    pub fn online(world: SimWorld, own: Tuning) -> Self {
        let loadouts: Vec<Loadout> = world.mechs.iter().map(|mech| mech.loadout).collect();
        let sim = Self::new(world.arena.place, Fight::Online, world.tuning, &loadouts[..2]);
        Self {
            before: world.mechs.clone(),
            light_before: light(&world).to_vec(),
            fight: Fight::online_in(&world),
            built: loadouts,
            world,
            bots: Vec::new(),
            far: Some(Far::default()),
            own: Some(own),
            ..sim
        }
    }

    /// What the next fight goes by.
    pub fn own_tuning(&self) -> Tuning {
        self.plays.as_ref().map(|plays| plays.own()).or(self.own).unwrap_or(self.world.tuning)
    }

    /// The numbers that the player has a hand in: those of this fight, unless it is only watched again.
    pub fn rules(&mut self) -> &mut Tuning {
        match &mut self.plays {
            Some(plays) => plays.own_mut(),
            None => &mut self.world.tuning,
        }
    }

    pub fn shown_rules(&self) -> Tuning {
        self.plays.as_ref().map_or(self.world.tuning, |plays| plays.own())
    }

    /// Whether near misses and speed are rewarded, by the same.
    pub fn reward(&mut self, on: bool) {
        match &mut self.plays {
            Some(plays) => plays.own_mut().nerve_on = grab::switch(on),
            None => nerve::switch(&mut self.world, on),
        }
    }

    /// Whoever comes back to this fight may have changed the rules meanwhile.
    pub fn take_rules(&mut self, tuning: Tuning) {
        if tuning.nerve_on != self.world.tuning.nerve_on {
            nerve::switch(&mut self.world, tuning.rewards_nerve());
        }
        self.world.tuning = tuning;
    }

    /// Goes on to this world, which came from somewhere else. `jumped` is by how much each unit is somewhere else than it was
    /// thought to be a tick ago, or nothing if none is: it is drawn where it was, and gets to where it is within a tenth of a
    /// second. `bots` are those who drive the full mechs after the first two.
    pub fn follow(&mut self, world: SimWorld, tick: u32, does: Input, jumped: &[Vec3], bots: &[Bot]) {
        /// What is left of that from one tick to the next.
        const LEFT: f32 = 0.78;
        /// Further than this, in meters, it didn't fly there.
        const MOST: f32 = 40.0;
        let Some(far) = &mut self.far else { return };
        let was = std::mem::replace(&mut self.world, world);
        self.before = was.mechs;
        self.light_before = was.battle.map_or_else(Vec::new, |battle| battle.troops);
        self.bots.clear();
        self.bots.extend_from_slice(bots);
        (far.tick, far.does) = (tick, does);
        far.off.resize(self.world.crowd(), [Vec3::ZERO; 2]);
        for (unit, off) in far.off.iter_mut().enumerate() {
            let now = off[1] - jumped.get(unit).copied().unwrap_or_default();
            *off = [off[1], if now.length() < MOST { now * LEFT } else { Vec3::ZERO }];
        }
    }

    /// Nothing moves on from what was shown last.
    pub fn stand_still(&mut self) {
        self.remember();
        self.world.events.clear();
        if let Some(far) = &mut self.far {
            far.off.iter_mut().for_each(|off| off[0] = off[1]);
        }
    }

    /// How it is before a tick, to draw between that and how it is after it.
    pub(crate) fn remember(&mut self) {
        self.before.clone_from(&self.world.mechs);
        if let Some(battle) = &self.world.battle {
            self.light_before.clone_from(&battle.troops);
        }
    }

    /// Ticks since it began, over all matches if there is more than one.
    pub fn ticks(&self) -> u32 {
        self.far.as_ref().map_or(self.world.tick, |far| far.tick)
    }

    pub fn others(&self) -> Others {
        Others { bots: self.bots.clone(), does: self.far.as_ref().map(|far| far.does) }
    }

    /// The same, but if so every bot draws its blade as soon as it can and never puts it away.
    pub(crate) fn fencing(mut self, so: bool) -> Self {
        if so {
            self.world.tuning.blade_endless = mech_sim::Fp::ONE;
            self.bots = std::mem::take(&mut self.bots).into_iter().map(|bot| bot.with_blade(100)).collect();
        }
        self
    }

    /// The same with these for the light mechs of the other side, one after another, if it is a battle.
    pub fn facing(mut self, enemies: &[TroopKind]) -> Self {
        if matches!(self.fight, Fight::Battle { .. }) && !enemies.is_empty() {
            let count = self.light().len();
            for (index, kind) in (count / 2..count).zip(enemies.iter().cycle()) {
                self.world.enlist(index, *kind);
            }
            self.light_before = light(&self.world).to_vec();
        }
        self.enemies = enemies.to_vec();
        self
    }

    /// The same with this army on the other side of a battle, unless the light mechs there were asked for one by one.
    pub fn fielding(mut self, army: Army) -> Self {
        if matches!(self.fight, Fight::Battle { .. }) && self.enemies.is_empty() {
            self.world.field(army);
            self.light_before = light(&self.world).to_vec();
        }
        self.army = army;
        self
    }

    /// The same with relays and siege guns to fight over, if it is a battle. Both sides have to have all that they bring by then.
    pub fn with_goals(mut self, goals: bool) -> Self {
        if goals && matches!(self.fight, Fight::Battle { .. }) {
            self.world.stake_out();
        }
        self.goals = goals;
        self
    }

    /// The light mechs that this fight was asked for with, if it was for any.
    pub fn enemies(&self) -> &[TroopKind] {
        &self.enemies
    }

    /// The same with bots of this level. Without it they are as good as they get.
    pub fn at(mut self, level: Level) -> Self {
        self.set_level(level);
        self
    }

    /// The same with a target that does this, if it is a practice range.
    pub fn on(mut self, target: Target) -> Self {
        self.set_target(target);
        self
    }

    /// The same with nothing but blades, if it is a duel. Comes after [`Sim::against`], as an ace brings another mech.
    pub fn with_only_sabers(mut self, so: bool) -> Self {
        self.sabers = so && self.fight == Fight::Duel;
        if self.sabers {
            self.world.only_sabers(true);
            self.before.clone_from(&self.world.mechs);
        }
        self
    }

    /// The same with this ace, who has been beaten so many times before. In a duel they are there in the bot's place
    /// from the start. In a battle and in a mission they turn up in the middle of it, once.
    pub fn against(mut self, ace: Option<Ace>, beaten: u32) -> Self {
        if let Fight::Mission(kind) = self.fight
            && kind.brings_a_friend()
        {
            // They come in the last of their mechs, and nobody has to beat them.
            let friend = kind.ace();
            let mechs = aces::loadouts(friend, self.player().loadout);
            let last = mechs.len() as u32 - 1;
            self.guest = Some((friend, last));
            self.world.expect(1..2, friend, &mechs, last, 0);
            // And whoever leads the other side, in the first of theirs.
            if let Some((ace, mech)) = kind.led_by() {
                self.world.expect(mech..mech + 1, ace, &aces::loadouts(ace, self.player().loadout)[..1], 0, 0);
                self.world.set_level(mech, ace.in_a_mission(self.level));
            }
            return self;
        }
        let own = match self.fight {
            Fight::Mission(kind) if kind.is_a_duel() => Some(kind.ace()),
            Fight::Hunt(ace) => Some(ace),
            Fight::Run(stage) => survival::rival(stage),
            _ => None,
        };
        // Nobody else turns up on a run.
        let ace = ace.filter(|_| self.fight.run().is_none());
        let Some(ace) = own.or(ace) else { return self };
        self.guest = Some((ace, beaten));
        let mechs = aces::loadouts(ace, self.player().loadout);
        match self.fight {
            Fight::Duel => {
                self.world.cast(1, ace, &mechs, beaten);
                self.before.clone_from(&self.world.mechs);
                self.opens = true;
            }
            // In the last of theirs, however often they were beaten.
            Fight::Hunt(_) => {
                self.world.cast(1, ace, &mechs, mechs.len() as u32 - 1);
                self.world.hunt(1);
                self.before.clone_from(&self.world.mechs);
                self.opens = true;
            }
            // Each time somebody is met on the same run they come in the next of theirs.
            Fight::Run(_) => {
                self.world.wait_at_the_end(ace, &mechs);
                self.guest = self.world.rival(1).map(|rival| (ace, rival.beaten));
                self.before.clone_from(&self.world.mechs);
                self.opens = true;
            }
            // Always in the same mech, since there is nothing to it but how it moves.
            Fight::Mission(kind) if own.is_some() => {
                self.world.cast(1, ace, &mechs[..1], 0);
                self.before.clone_from(&self.world.mechs);
                // Some have their own way to show that.
                self.opens = kind != MissionKind::LastLight && mission::moment(&self.world).is_none();
                // Before anything is drawn, or the fight would show for a frame first.
                self.stage.direct(&self.world, None, true);
            }
            // Not in the place of the one whose design was picked, where there is another.
            Fight::Battle { full, .. } => {
                let (first, full) = (self.fight.lead(1), usize::from(full));
                self.world.expect(first + usize::from(full > 1)..first + full, ace, &mechs, beaten, TURNS_UP);
            }
            Fight::Mission(kind) => {
                self.world.expect(1..2, ace, &mechs, kind.form().unwrap_or(beaten), 0);
                self.set_level(self.level);
            }
            Fight::Practice | Fight::Lesson | Fight::Roam | Fight::Online | Fight::Together { .. } => {}
        }
        self
    }

    /// The ace who is there, if one is.
    pub fn ace(&self) -> Option<&Rival> {
        self.world.aces().next()
    }

    /// The same, but only if they are against the player.
    pub fn foe(&self) -> Option<&Rival> {
        self.world.aces().find(|rival| self.world.side(rival.mech) != self.world.side(PLAYER))
    }

    /// Whether the ace who comes is on the player's side.
    pub fn brings_a_friend(&self) -> bool {
        matches!(self.fight(), Fight::Mission(kind) if kind.brings_a_friend())
    }

    /// An ace who is there or on the way. Where there are two, the one whom the fight is about.
    fn cast(&self) -> Option<&Rival> {
        let all = || self.world.aces().chain(self.world.expected());
        all().find(|rival| self.guest.is_some_and(|(ace, _)| ace == rival.ace)).or_else(|| all().next())
    }

    /// Whether this ace is on the player's side.
    pub fn is_a_friend(&self, ace: Ace) -> bool {
        matches!(self.fight(), Fight::Mission(kind) if kind.brings_a_friend() && kind.ace() == ace)
    }

    /// Whose mechs may have to be put together in the middle of this fight, and which of theirs.
    pub fn to_come(&self) -> Option<(Ace, Vec<usize>)> {
        self.cast().map(|rival| (rival.ace, rival.to_come().collect()))
    }

    /// The mech of the ace who is being looked at as they arrive, and how much of that is over, from 0 to 1.
    pub fn watching(&self) -> Option<(usize, f32)> {
        let (mech, tick) = (self.fight.lead(1), self.world.tick as f32);
        // Some take longer to get there than others.
        let whole = match self.world.comes_in(mech).zip(self.world.rival(mech)) {
            Some((left, rival)) => tick + (left + entrance::stays(rival.ace)) as f32,
            None if self.world.comes_and_goes(mech) && self.world.rival(mech).is_some() => 0.0,
            None => OPENING as f32,
        };
        let over = tick / whole.max(0.1);
        (self.opens && (0.0..1.0).contains(&over)).then_some((mech, over))
    }

    /// How often the ace of this fight had been beaten before it.
    pub fn beaten_before(&self) -> u32 {
        self.guest.map_or(0, |(_, beaten)| beaten)
    }

    /// Whether an ace is seen for the first time, in one way or the other: then their name is all that there is to read.
    pub fn names_the_ace(&self) -> bool {
        self.watching().is_some() || self.ace().is_some() && self.world.tick < NAMED && self.stage.has_the_screen()
    }

    /// Takes effect at once, in the middle of a fight too. In a battle it goes for both sides, or friends would win it by
    /// themselves, but every other friend is a level better. It also decides how much of the enemy's fire the player gets, and in
    /// a mission how much that hurts.
    pub fn set_level(&mut self, level: Level) {
        // What is over can't be made any easier.
        if self.is_replay() {
            return;
        }
        // A run is as hard as it was when it began, and its fights see to that themselves.
        if let Fight::Run(stage) = self.fight {
            self.level = stage.level;
            return;
        }
        self.level = level;
        self.world.set_mission_level(level);
        match self.fight {
            Fight::Battle { .. } => self.world.cover(PLAYER, level),
            Fight::Mission(kind) if !kind.is_a_duel() && !kind.brings_a_friend() => {
                let rival = self.guest.map_or(level, |(ace, _)| ace.in_a_mission(level));
                self.world.set_level(self.fight.lead(1), rival);
                return;
            }
            _ => {}
        }
        if self.fight.has_levels() {
            for mech in (0..self.world.mechs.len()).filter(|mech| *mech != PLAYER) {
                let Role { side, place } = self.fight.role(mech);
                let better = side == 0 && place % 2 == 1;
                self.world.set_level(mech, if better { level.next() } else { level });
            }
        }
        if let Fight::Mission(kind) = self.fight
            && let Some((ace, mech)) = kind.led_by()
        {
            self.world.set_level(mech, ace.in_a_mission(level));
        }
    }

    /// Takes effect at once, too.
    pub fn set_target(&mut self, target: Target) {
        if self.is_replay() {
            return;
        }
        self.target = target;
        if self.fight == Fight::Practice {
            self.world.practice = Some(target);
        }
    }

    pub fn lesson(&self) -> Option<&Lesson> {
        self.lesson.as_ref()
    }

    /// One tick of a first flight with somebody in it who does as they are told, for tests.
    #[cfg(test)]
    pub fn learn(&mut self) {
        let lesson = self.lesson.as_mut().expect("a first flight");
        let bot = self.bots[0].think(&self.world, 1);
        let target = lesson.target(&self.world).unwrap_or(bot);
        self.world.step(&[lesson.pupil(&self.world), target]);
        lesson.follow(&mut self.world);
    }

    /// On to the next move of a first flight.
    pub fn skip_move(&mut self) {
        if let Some(lesson) = &mut self.lesson {
            lesson.skip();
        }
    }

    pub fn player(&self) -> &Mech {
        &self.world.mechs[PLAYER]
    }

    pub fn place(&self) -> Place {
        self.world.arena.place
    }

    /// Whether a battle that is no mission has been won or lost.
    pub fn battle_over(&self) -> bool {
        self.world.mission.is_none() && self.world.battle.as_ref().is_some_and(|battle| battle.winner.is_some())
    }

    /// Back to the start, with the tuning as it stands. What two people fight isn't for one of them to begin again, and what
    /// is only watched has its own way there.
    pub fn restart(&mut self) {
        if self.far.is_none() && !self.is_replay() {
            self.start_over(&self.built.clone());
        }
    }

    fn start_over(&mut self, loadouts: &[Loadout]) {
        // Whoever came and has got away for good was beaten once more.
        let beaten = |before: u32| self.cast().map_or(before + 1, |rival| rival.beaten);
        let (ace, beaten) = self.guest.map(|(ace, before)| (ace, beaten(before))).unzip();
        *self = Self::new(self.place(), self.fight, self.world.tuning, loadouts)
            .facing(&self.enemies)
            .fielding(self.army)
            .with_goals(self.goals)
            .at(self.level)
            .on(self.target)
            .against(ace, beaten.unwrap_or(0))
            .with_only_sabers(self.sabers);
    }

    /// The player and whoever is on their side come in flying, for a fight that they were just seen on the way to. Not
    /// if an ace is about to be looked at instead.
    pub fn fly_in(&mut self) {
        if self.far.is_some() || self.is_replay() {
            return;
        }
        // The clock only stops after the frame in which a fight was put behind the flight.
        if self.world.tick > 0 {
            self.restart();
        }
        if self.watching().is_none() && mission::moment(&self.world).is_none() {
            self.come_flying();
        }
    }

    fn come_flying(&mut self) {
        let ours: Vec<usize> = (0..self.world.mechs.len()).filter(|mech| self.team(*mech) != Team::Foe).collect();
        self.world.fly_in(&ours);
        self.before.clone_from(&self.world.mechs);
        self.flew_in = true;
    }

    /// Keeps it all as it is now, to go on from.
    pub(crate) fn keep(&mut self) {
        self.kept = Some((self.world.clone(), self.bots.clone()));
    }

    /// How often the player went on from the last goal, and how many ticks of flying the mission's clock doesn't know of
    /// for that.
    pub fn went_on(&self) -> (u32, u32) {
        self.again
    }

    /// Whether it was lost with a goal behind the player to go on from.
    pub fn can_go_on(&self) -> bool {
        self.kept.is_some() && self.world.mission.as_ref().is_some_and(|mission| mission.outcome == Some(Outcome::Lost))
    }

    /// Back to when the last goal was reached.
    pub fn go_on(&mut self) {
        if let Some((world, bots)) = self.kept.clone() {
            self.again = (self.again.0 + 1, self.again.1 + self.world.tick - world.tick);
            (self.before, self.light_before) = (world.mechs.clone(), light(&world).to_vec());
            (self.world, self.bots) = (world, bots);
            self.coming = None;
            // With enough left to have a chance.
            let most = self.world.tuning_of(PLAYER).armor_max * 3 / 4;
            let mech = &mut self.world.mechs[PLAYER];
            mech.armor = mech.armor.max(most);
        }
    }

    pub fn fight(&self) -> Fight {
        self.fight
    }

    pub fn level(&self) -> Level {
        self.level
    }

    pub fn target(&self) -> Target {
        self.target
    }

    pub fn light(&self) -> &[Troop] {
        light(&self.world)
    }

    /// What this unit, full or light, is to the player.
    pub fn team(&self, unit: usize) -> Team {
        match unit {
            PLAYER => Team::Own,
            _ if self.world.side(unit) == self.world.side(PLAYER) => Team::Friend,
            _ => Team::Foe,
        }
    }

    /// Whoever the player can shoot at, by number.
    pub fn foes(&self) -> impl Iterator<Item = (usize, Unit)> {
        self.world.units().filter(|(index, unit)| unit.alive && self.team(*index) == Team::Foe)
    }

    /// How hard a vent blows, from 0 to 1, for what is seen and felt of it.
    pub fn force(&self, vent: usize) -> f32 {
        // For a frame after going somewhere else, the steam of the last place is still being drawn.
        let Some(vent) = self.world.arena.vents.get(vent) else { return 0.0 };
        match vent.blow(self.world.tick) {
            Blow::Quiet => 0.0,
            Blow::Rumbles(part) => 0.04 + 0.16 * part.to_num::<f32>(),
            Blow::Erupts(_) => 1.0,
        }
    }

    /// What the surge does, `part` of a tick after the last one, for what is seen and heard of it.
    pub fn surge(&self, part: f32) -> Surging {
        let still = Surging { leaves: rearguard::leaves(&self.world), ..default() };
        let Some(surge) = self.world.arena.surge else { return still };
        match surge.current(self.world.tick) {
            Current::Quiet => still,
            Current::Gathers(share) => Surging { gathers: share.to_num(), ..still },
            Current::Runs(radius) => Surging { runs: Some(radius.to_num::<f32>() + part * Surge::PACE as f32), ..still },
        }
    }

    /// Whether everybody floats, with no ground under them.
    pub fn in_space(&self) -> bool {
        self.world.arena.space.is_some()
    }

    /// How far the player is into the edge of open space, from 0 to 1.
    pub fn at_the_edge(&self) -> f32 {
        let arena = &self.world.arena;
        arena.space.as_ref().map_or(0.0, |space| space.at_the_edge(arena, self.player().position).to_num())
    }

    /// Whether there is nobody but the player: free roam.
    pub fn alone(&self) -> bool {
        self.fight == Fight::Roam
    }

    /// Starts over with these loadouts, unless the mechs have them already. Says whether it did. An ace brings a
    /// mech of their own.
    pub fn refit(&mut self, loadouts: &[Loadout]) -> bool {
        if self.is_replay() {
            return false;
        }
        let sides =
            if matches!(self.fight, Fight::Duel | Fight::Hunt(_)) && self.ace().is_some() { 1 } else { self.fight.crew().min(2) };
        let changed = self.built.iter().zip(loadouts).take(sides).any(|(is, wanted)| is != wanted);
        if changed && self.far.is_none() {
            self.start_over(loadouts);
        }
        changed
    }
}

#[cfg(test)]
impl Sim {
    /// A duel in this world, for a test that flies both of its mechs itself.
    pub(crate) fn in_world(world: SimWorld) -> Self {
        let mut sim = Self::new(default(), Fight::Duel, default(), &[default(); 2]);
        sim.before.clone_from(&world.mechs);
        Self { world, ..sim }
    }

    pub(crate) fn fly(&mut self, inputs: &[Input]) {
        self.before.clone_from(&self.world.mechs);
        self.world.step(inputs);
    }
}

/// Something the simulation did, passed on for effects.
#[derive(Message, Clone, Copy)]
pub struct Happened(pub mech_sim::Event);

fn light(world: &SimWorld) -> &[Troop] {
    world.battle.as_ref().map_or(&[], |battle| &battle.troops)
}

/// Every unit as this frame shows it, in the simulation's order: the full mechs, the light ones, and what a base
/// is defended by.
#[derive(Resource, Default)]
pub struct Shown(pub Vec<ShownMech>);

impl Shown {
    pub fn player(&self) -> &ShownMech {
        &self.0[PLAYER]
    }
}

#[derive(Clone, Copy, Default)]
pub struct ShownMech {
    pub position: Vec3,
    pub velocity: Vec3,
    pub body_yaw: f32,
}

pub fn plugin(app: &mut App) {
    let options = app.world().resource::<Options>();
    // A long frame is caught up on, but not so far that catching up makes the next one long too.
    let most = Duration::from_millis(100);
    // On from the first start, for whoever plays. Runs that are compared with each other stay as they were.
    let mut tuning = nerve::tuning(options.nerve || options.commit || !options.as_new());
    let commits = options.commit || !options.as_new();
    tuning.commit_on = if commits { mech_sim::Fp::ONE } else { mech_sim::Fp::ZERO };
    tuning.grab_on = grab::switch(options.grab || !options.as_new());
    if options.grab {
        let always = mech_sim::fp_int(100);
        (tuning.grab_bot, tuning.normal_grabs, tuning.easy_grabs) = (always, always, always);
    }
    tuning.joust_on = grab::switch(options.joust || !options.as_new());
    if options.joust {
        let always = mech_sim::fp_int(100);
        (tuning.grab_on, tuning.joust_rest) = (mech_sim::Fp::ONE, mech_sim::Fp::ZERO);
        (tuning.joust_bot, tuning.normal_jousts, tuning.easy_jousts) = (always, always, always);
    }
    tuning.topple_on = grab::switch(options.topples || options.bursts || !options.as_new());
    if options.topples {
        let always = mech_sim::fp_int(100);
        (tuning.topple_bot, tuning.normal_topples, tuning.easy_topples) = (always, always, always);
    }
    tuning.limb_on = grab::switch(options.limbs || !options.as_new());
    if options.limbs {
        // Soon enough to be seen in a short run.
        tuning.limb_at = mech_sim::fp_int(85);
    }
    tuning.acts_on = grab::switch(options.acts || !options.as_new());
    // Whoever plays has a setting for them.
    tuning = tuning.with_strikes(options.strikes());
    let designs = if options.as_new() { Designs::named(&options.designs) } else { Designs::at_start(&options.designs) };
    let mut designs = designs;
    let fight = || {
        Sim::new(options.arena, options.fight, tuning, &designs.loadouts())
            .at(options.level.unwrap_or(Level::Hard))
            .on(options.target)
            .facing(&options.enemies)
            // Scripted battles are compared with each other, and stay as they were.
            .fielding(options.army.unwrap_or(Army::Rockets))
            .with_goals(options.goals)
            .against(options.ace, options.beaten)
            .with_only_sabers(options.blades_only)
            .fencing(options.blades)
    };
    let sim = match options.watch.as_ref().filter(|_| options.autotest.is_some()) {
        Some(file) => {
            replay::opened(file, tuning).unwrap_or_else(|why| crate::misunderstood(&format!("{}: {why}", file.display())))
        }
        None => fight(),
    };
    designs.film = sim.plays.as_ref().map(|plays| plays.tape.looks.clone());
    app.insert_resource(sim)
        .insert_resource(designs)
        .init_resource::<Shown>()
        .add_message::<Happened>()
        .insert_resource(Time::<Fixed>::from_hz(f64::from(TICKS_PER_SECOND)))
        .insert_resource(Time::<Virtual>::from_max_delta(most))
        .add_systems(FixedUpdate, step)
        .add_systems(RunFixedMainLoop, show.in_set(RunFixedMainLoopSystems::AfterFixedMainLoop));
}

pub fn step(
    mut sim: ResMut<Sim>,
    mut controls: ResMut<Controls>,
    mut happened: MessageWriter<Happened>,
    foresees: Option<Res<Foresees>>,
    online: Option<ResMut<Online>>,
    (recorder, designs): (Option<ResMut<Recorder>>, Option<Res<Designs>>),
) {
    let sim = &mut *sim;
    if sim.is_replay() {
        sim.play_on();
        happened.write_batch(sim.world.events.iter().copied().map(Happened));
        return;
    }
    if sim.fight.is_online() {
        if let Some(mut online) = online {
            online.step(sim, &mut controls);
        }
        happened.write_batch(sim.world.events.iter().copied().map(Happened));
        return;
    }
    sim.remember();
    // Time is slow while a move is decided on, and that has a script of its own.
    let own = match &mut sim.lesson {
        Some(lesson) if controls.scripted && !sim.world.mechs[PLAYER].commit.poised => controls.flown(lesson.pupil(&sim.world)),
        _ => controls.take(&sim.world),
    };
    let mut inputs: Vec<Input> = vec![own];
    // What was seen ahead has to come true, so nothing else counts until then.
    if let Some(seen) = sim.coming.as_mut().and_then(|coming| coming.inputs.pop_front()) {
        inputs[0] = seen;
    }
    // Nobody does anything until the ace has arrived, or the player has seen enough of it.
    sim.opens &= !(controls.cuts_short(inputs[0].buttons) || controls.idle);
    if !controls.idle {
        let own = entrance::cue(sim);
        sim.stage.direct(&sim.world, own, sim.coming.is_none());
    }
    // Nor does a mission hurt whoever only watches.
    sim.world.spared = sim.stage.now().is_some();
    let hands_off = sim.stage.has_hands_off();
    if hands_off {
        // The view is where it was when they get it back.
        controls.flown(Input { yaw: sim.player().aim_yaw, pitch: sim.player().aim_pitch, ..default() });
    }
    if hands_off || sim.watching().is_some() {
        let still = |mech: &Mech| Input { yaw: mech.aim_yaw, pitch: mech.aim_pitch, ..default() };
        inputs = sim.world.mechs.iter().map(still).collect();
        // But whoever is being looked at has some way to go yet.
        for (index, bot) in sim.bots.iter_mut().enumerate() {
            if sim.world.comes_in(index + 1).is_some() {
                inputs[index + 1] = bot.think(&sim.world, index + 1);
            }
        }
    } else {
        inputs.extend(sim.bots.iter_mut().enumerate().map(|(index, bot)| bot.think(&sim.world, index + 1)));
    }
    if let Some(target) = sim.lesson.as_mut().and_then(|lesson| lesson.target(&sim.world)) {
        inputs[1] = target;
    }
    crate::reel::inputs(sim, &mut controls, &mut inputs);
    let mut recorder = recorder;
    if let Some(recorder) = &mut recorder {
        recorder.before(sim, &inputs, || designs.map_or_else(default, |designs| designs.picked()));
    }
    sim.world.step(&inputs);
    let mut held = false;
    if hands_off && entrance::is_on(sim) {
        // Nobody falls out of the air because they had to look at somebody.
        let (was, mech) = (&sim.before[PLAYER], &mut sim.world.mechs[PLAYER]);
        if mech.alive() && !mech.grounded && !was.grounded {
            (mech.position, mech.velocity) = (was.position, was.velocity);
            held = true;
        }
    }
    if let Some(lesson) = &mut sim.lesson {
        lesson.follow(&mut sim.world);
    }
    let mended = sim.alone() || controls.idle;
    if mended {
        // Only fuel tanks can hurt anybody in free roam, and nothing there should end it. Nor should the guns of a
        // mission that is only looked at from the menu.
        let full = sim.world.tuning_of(PLAYER).armor_max;
        let mech = &mut sim.world.mechs[PLAYER];
        (mech.armor, mech.impact, mech.part_damage) = (full, default(), default());
    }
    if let Some(recorder) = &mut recorder {
        recorder.after(sim, held, mended);
    }
    if sim.world.events.iter().any(|event| matches!(event.kind, EventKind::GoalReached { .. })) {
        sim.keep();
    }
    sim.coming = sim.coming.take().filter(|coming| !coming.inputs.is_empty());
    // Whoever still decides on a move has given no orders to look ahead with.
    if sim.coming.is_none() && foresees.is_some_and(|foresees| foresees.0) && !sim.player().commit.poised {
        sim.coming = foresee::look(sim, &controls);
    }
    happened.write_batch(sim.world.events.iter().copied().map(Happened));
}

pub(crate) fn show(sim: Res<Sim>, fixed: Res<Time<Fixed>>, mut shown: ResMut<Shown>) {
    let part = fixed.overstep_fraction();
    shown.0.clear();
    let full = sim.before.iter().zip(&sim.world.mechs);
    let full = full.map(|(a, b)| [(a.position, a.velocity, a.body_yaw), (b.position, b.velocity, b.body_yaw)]);
    let light = sim.light_before.iter().zip(sim.light());
    let light = light.map(|(a, b)| [(a.position, a.velocity, a.yaw), (b.position, b.velocity, b.yaw)]);
    let fixed = sim.world.fixtures().iter().map(|fixture| {
        // Most of them never move. What does was here a tick ago.
        let was = fixture.position - fixture.velocity.per_tick();
        [was, fixture.position].map(|at| (at, fixture.velocity, fixture.yaw))
    });
    shown.0.extend(full.chain(light).chain(fixed).map(|[from, to]| {
        // The short way round.
        let turned = f32::from(to.2.wrapping_sub(from.2) as i16);
        let (was, is) = (vec3(from.0), vec3(to.0));
        // One that was put back at its start didn't fly there.
        let put = was.distance(is) > 60.0;
        ShownMech {
            position: if put { is } else { was.lerp(is, part) },
            velocity: vec3(from.1).lerp(vec3(to.1), part),
            body_yaw: (f32::from(from.2) + turned * part) / 65_536.0 * TAU,
        }
    }));
    if let Some(far) = &sim.far {
        for (shown, off) in shown.0.iter_mut().zip(&far.off) {
            shown.position += off[0].lerp(off[1], part);
        }
    }
}

pub fn vec3(v: mech_sim::Vec3Fp) -> Vec3 {
    Vec3::new(v.x.to_num(), v.y.to_num(), v.z.to_num())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn free_roam_has_nobody_else_and_stays_that_way() {
        let mut sim = Sim::new(Place::Shipfall, Fight::Roam, default(), &[Loadout::default()]);
        assert!(sim.alone());
        sim.restart();
        assert!(sim.alone() && sim.place() == Place::Shipfall);
        let kestrel = crate::design::Design::find("kestrel").unwrap().loadout;
        assert!(!sim.refit(&[Loadout::default(), kestrel]), "the mech nobody drives doesn't count");
        assert!(sim.refit(&[kestrel, kestrel]) && sim.alone());
        assert_eq!(sim.player().loadout, kestrel);
    }

    #[test]
    fn whoever_was_seen_on_the_way_comes_in_flying_even_if_the_clock_ran_on_for_a_moment() {
        let mut app = App::new();
        app.insert_resource(Sim::new(default(), Fight::BATTLE, default(), &[default(); 2]))
            .init_resource::<Controls>()
            .add_message::<Happened>()
            .add_systems(Update, step);
        app.update();
        let mut sim = app.world_mut().resource_mut::<Sim>();
        sim.fly_in();
        for mech in 0..sim.world.mechs.len() {
            let foe = sim.team(mech) == Team::Foe;
            assert_eq!(sim.world.mechs[mech].grounded, foe, "{mech}");
            assert_eq!(sim.before[mech].position, sim.world.mechs[mech].position, "{mech} must not be drawn on its way there");
        }
        // Whoever has come to look at an ace stands there and watches.
        let mut sim = Sim::new(default(), Fight::Duel, default(), &[default(); 2]).against(Some(Ace::Marrow), 0);
        sim.fly_in();
        assert!(sim.watching().is_some() && sim.player().grounded);
    }

    #[test]
    fn whoever_was_thought_to_be_elsewhere_gets_to_where_they_are_without_a_jump() {
        let mut app = App::new();
        let start = Sim::new(default(), Fight::Duel, default(), &[default(); 2]).world;
        app.insert_resource(Sim::online(start.clone(), default())).init_resource::<Shown>().init_resource::<Time<Fixed>>();
        app.add_systems(Update, show);
        let mut shows = |world: &SimWorld, tick: u32, jumped: Vec3| {
            let mut sim = app.world_mut().resource_mut::<Sim>();
            sim.follow(world.clone(), tick, default(), &[Vec3::ZERO, jumped], &[]);
            let off = sim.far.as_ref().unwrap().off[1][1];
            app.update();
            (app.world().resource::<Shown>().0[1].position, off)
        };
        let (was, off) = shows(&start, 1, Vec3::ZERO);
        assert_eq!(off, Vec3::ZERO);
        let mut moved = start.clone();
        moved.mechs[1].position.x += mech_sim::fp_int(10);
        // This is as it is before the tick, so the jump is there and nothing is to be seen of it.
        let (_, off) = shows(&moved, 2, Vec3::X * 10.0);
        assert!(off.x < -7.0 && off.x > -10.0);
        let (now, _) = shows(&moved, 3, Vec3::ZERO);
        assert!(now.distance(was) < 4.0, "{now} {was}");
        for tick in 4..20 {
            shows(&moved, tick, Vec3::ZERO);
        }
        assert!(shows(&moved, 20, Vec3::ZERO).0.distance(vec3(moved.mechs[1].position)) < 0.2);
        // Whoever comes back at the other end of the place is simply there.
        assert_eq!(shows(&moved, 21, Vec3::X * 300.0).1, Vec3::ZERO);
        let mut sim = app.world_mut().resource_mut::<Sim>();
        sim.restart();
        assert_eq!((sim.ticks(), sim.fight()), (21, Fight::Online), "nobody begins again alone");
    }

    #[test]
    fn a_duel_against_an_ace_begins_with_a_look_at_them_that_any_button_ends() {
        let mut app = App::new();
        let ace = |ace| Sim::new(default(), Fight::Duel, default(), &[default(); 2]).against(ace, 0);
        app.insert_resource(ace(Some(Ace::Marrow)))
            .init_resource::<Controls>()
            .add_message::<Happened>()
            .add_systems(Update, step);
        for _ in 0..OPENING {
            assert!(app.world().resource::<Sim>().watching().is_some());
            app.update();
        }
        let sim = app.world().resource::<Sim>();
        assert!(sim.watching().is_none() && sim.world.mechs[1].grounded, "they are down by then");
        let start = vec3(sim.world.arena.spawns[1].0);
        assert!(vec3(sim.world.mechs[1].position).distance(start) < 1.0, "and still where they came down");
        assert!(ace(None).watching().is_none() && ace(Some(Ace::Odile)).watching().is_some());
        app.insert_resource(ace(Some(Ace::Odile)));
        app.update();
        assert!(app.world().resource::<Sim>().watching().is_some());
        app.world_mut().resource_mut::<Controls>().tap(mech_sim::Buttons::BOOST);
        app.update();
        assert!(app.world().resource::<Sim>().watching().is_none());
    }

    #[test]
    fn an_ace_comes_into_a_battle_once_and_into_the_next_one_in_another_mech() {
        let gunsmith = crate::design::Design::find("gunsmith").unwrap().loadout;
        // Where there is nobody else, it is in the place of the one whose design was picked.
        for fight in [Fight::Battle { full: 1, light: 2 }, Fight::BATTLE, Fight::Mission(MissionKind::Landfall)] {
            let place = if let Fight::Mission(kind) = fight { kind.place() } else { default() };
            let mut sim = Sim::new(place, fight, default(), &[default(), gunsmith]).against(Some(Ace::Marrow), 4);
            assert!(sim.ace().is_none() && sim.to_come() == Some((Ace::Marrow, vec![1])));
            assert!(!sim.refit(&[default(), gunsmith]));
            sim.restart();
            assert_eq!(sim.to_come(), Some((Ace::Marrow, vec![1])), "they haven't been there yet");
            let picked = sim.world.mechs[sim.fight().lead(1)].loadout;
            assert_eq!(picked, gunsmith);
            // As if they had come and gone.
            sim.world = Sim::new(place, fight, default(), &[default(), gunsmith]).world;
            assert_eq!(sim.to_come(), None);
            sim.restart();
            assert_eq!(sim.to_come(), Some((Ace::Marrow, vec![2])));
        }
    }

    /// Every ace in each of their mechs, and everything that comes as it is, with nothing but a blade.
    #[test]
    fn nobody_brings_a_gun_to_a_duel_of_blades() {
        let tuning = Tuning { acts_on: mech_sim::fp_int(1), grab_on: mech_sim::fp_int(1), ..default() };
        let tuning = tuning.with_strikes(mech_sim::Strikes::Parry);
        let aces = Ace::ALL.into_iter().flat_map(|ace| (0..aces::mechs(ace).len() as u32).map(move |beaten| (Some(ace), beaten)));
        let designs: Vec<_> = design::built_in().collect();
        std::thread::scope(|scope| {
            for (at, (ace, beaten)) in aces.chain(designs.iter().map(|_| (None, 0))).enumerate() {
                let own = designs[at % designs.len()].loadout;
                scope.spawn(move || {
                    let sim = Sim::new(default(), Fight::Duel, tuning, &[own, own]).at(Level::Normal).against(ace, beaten);
                    let mut sim = sim.with_only_sabers(true);
                    let mut player = Bot::new(at as u32, sim.player().aim_yaw).with_blade(100);
                    let mut cut = false;
                    for tick in 0..60 * 60 {
                        let inputs = [player.think(&sim.world, 0), sim.bots[0].think(&sim.world, 1)];
                        sim.world.step(&inputs);
                        let world = &sim.world;
                        let whose = format!("{ace:?} {beaten}, {own:?} at {tick}");
                        assert!(world.projectiles.is_empty() && world.beams.is_empty() && world.drones.is_empty(), "{whose}");
                        for event in &world.events {
                            if let EventKind::Hit { weapon, .. } = event.kind {
                                assert_eq!(weapon, mech_sim::Weapon::Blade, "{whose}");
                                cut = true;
                            }
                        }
                    }
                    assert!(cut, "{ace:?} {beaten} and {own:?} never get at each other");
                });
            }
        });
    }

    #[test]
    fn a_duel_and_a_battle_keep_their_level_and_nothing_else_has_one() {
        let mut sim = Sim::new(default(), Fight::Duel, default(), &[default(); 2]).at(Level::Easy);
        let levels = |sim: &Sim| [0, 1].map(|mech| sim.world.level(mech));
        assert_eq!(levels(&sim), [Level::Hard, Level::Easy], "the player's own is left alone");
        sim.restart();
        assert_eq!(levels(&sim), [Level::Hard, Level::Easy]);
        let kestrel = crate::design::Design::find("kestrel").unwrap().loadout;
        assert!(sim.refit(&[kestrel, kestrel]) && levels(&sim) == [Level::Hard, Level::Easy]);
        sim.set_level(Level::Normal);
        assert_eq!(levels(&sim), [Level::Hard, Level::Normal]);
        let mut battle = Sim::new(default(), Fight::BATTLE, default(), &[default(); 2]).at(Level::Easy);
        battle.restart();
        assert_eq!(battle.world.level(PLAYER), Level::Hard);
        let others: Vec<Level> = (1..6).map(|mech| battle.world.level(mech)).collect();
        assert_eq!(others, [Level::Normal, Level::Easy, Level::Easy, Level::Easy, Level::Easy], "one friend is better");
        assert!(battle.world.depth(PLAYER).is_some(), "the player is spared some of the fire");
        let kind = MissionKind::Landfall;
        let mission = Sim::new(kind.place(), Fight::Mission(kind), default(), &[default(); 2]).at(Level::Easy);
        assert_eq!(levels(&mission), [Level::Hard, Level::Easy]);
        assert_eq!(mission.world.mission.as_ref().unwrap().level, Level::Easy);
        // Somebody who fires from afar never does it as well as they could, on top of all the guns.
        let on = |level: Level| {
            let mut mission = Sim::new(kind.place(), Fight::Mission(kind), default(), &[default(); 2]).at(level);
            mission = mission.against(Some(Ace::Odile), 0);
            mission.restart();
            levels(&mission)[1]
        };
        assert_eq!(Level::ALL.map(on), [Level::Easy, Level::Normal, Level::Normal]);
        assert!(sim.world.depth(PLAYER).is_none() && mission.world.depth(PLAYER).is_none());
    }

    /// What the others get out of near misses and speed doesn't make a battle or the mission harder.
    #[test]
    fn the_others_in_a_battle_and_a_mission_get_less_for_their_speed() {
        for fight in [Fight::BATTLE, Fight::Mission(MissionKind::Landfall)] {
            let mut sim = Sim::new(default(), fight, default(), &[default(); 2]);
            sim.restart();
            let paid: Vec<Level> = (0..sim.world.mechs.len()).map(|mech| sim.world.pay(mech)).collect();
            assert_eq!(paid[PLAYER], Level::Hard);
            assert!(paid.len() > 1 && paid[1..].iter().all(|level| *level == Level::Normal), "{paid:?}");
        }
    }

    #[test]
    fn a_vent_of_the_last_place_blows_no_more() {
        assert_eq!(Sim::new(Place::Colony, Fight::Roam, default(), &[Loadout::default()]).force(0), 0.0);
    }

    #[test]
    fn a_battle_gives_each_side_its_picked_mech_and_hires_the_rest() {
        let [kestrel, gunsmith] = ["kestrel", "gunsmith"].map(|name| crate::design::Design::find(name).unwrap().loadout);
        let mut sim = Sim::new(default(), Fight::BATTLE, default(), &[kestrel, gunsmith]);
        let lead = |sim: &Sim, side: usize| sim.world.mechs[sim.fight().lead(side)].loadout;
        let teams = |sim: &Sim, team: Team| (0..sim.world.crowd()).filter(|unit| sim.team(*unit) == team).count();
        for _ in 0..2 {
            assert_eq!((lead(&sim, 0), lead(&sim, 1)), (kestrel, gunsmith));
            assert_eq!([Team::Own, Team::Friend, Team::Foe].map(|team| teams(&sim, team)), [1, 17, 18]);
            assert_eq!(sim.world.side(sim.fight().lead(1)), 1);
            sim.restart();
        }
        assert!(!sim.refit(&[kestrel, gunsmith]));
        assert!(sim.refit(&[gunsmith, gunsmith]) && sim.fight() == Fight::BATTLE);
        assert_eq!(lead(&sim, 0), gunsmith);
    }

    #[test]
    fn every_mech_that_a_fight_has_is_on_one_of_the_two_sides() {
        let fights = Fight::ALL.into_iter().chain(MissionKind::ALL.map(Fight::Mission));
        for fight in fights {
            assert!((0..Fight::BATTLE.crew()).all(|mech| fight.has(mech) == (fight.role(mech).side < 2)), "{}", fight.name());
        }
    }

    #[test]
    fn a_fight_is_kept_under_a_name_that_finds_it_again() {
        assert!(Fight::ALL.into_iter().all(|fight| Fight::named(fight.name()) == Some(fight)));
        let on_the_sea: Vec<_> = Fight::ALL.into_iter().filter(|fight| fight.fits(Place::FrozenSea)).collect();
        assert_eq!(on_the_sea, [Fight::Duel, Fight::Practice, Fight::Roam], "it is for duels");
    }

    #[test]
    fn nothing_ends_free_roam() {
        let mut app = App::new();
        app.insert_resource(Sim::new(default(), Fight::Roam, default(), &[Loadout::default()]))
            .init_resource::<Controls>()
            .add_message::<Happened>()
            .add_systems(Update, step);
        app.world_mut().resource_mut::<Sim>().world.mechs[PLAYER].armor = mech_sim::Fp::ONE;
        app.update();
        let sim = app.world().resource::<Sim>();
        assert_eq!(sim.player().armor, sim.world.tuning_of(PLAYER).armor_max);
    }
}
