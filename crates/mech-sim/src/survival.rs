//! A survival run: one fight after another, each somewhere else and harder than the one before, with whatever armor is left.
//!
//! A run is a seed. What each of its fights is, where it is and who leads it follows from that and from its number, so a
//! run can be left and taken up again, and the same one can be flown twice. After every [`LEG`] fights a rival waits, and
//! [`LAP`] of them are a whole run. Whoever wants to can go on after that, for as long as they last.
//!
//! What a mech picks up on the way is in `upgrades`. None of it exists outside of a run.

mod upgrades;

pub use upgrades::{Upgrade, Upgrades};

use crate::aces::Ace;
use crate::arena::Place;
use crate::level::Level;
use crate::loadout::{Loadout, Slot};
use crate::math::{Fp, Vec2Fp, Vec3Fp, fp_int, mul, ticks};
use crate::mission::Outcome;
use crate::troops::TroopKind;
use crate::tuning::Tuning;
use crate::world::{Checksum, EventKind, World};

/// Fights from one rival to the next, and in a whole run.
pub const LEG: u16 = 3;
pub const LAP: u16 = 9;

/// What a fight of a run asks for.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Trial {
    /// One full mech.
    Duel,
    /// So many light mechs, a few at a time.
    Swarm,
    /// A full mech and the light ones that follow it. They stop once it is down.
    Escort,
    /// Not to go down before the time is over. Nobody has to be beaten for that.
    Holdout,
    /// A duel of nothing but blades.
    Blades,
    /// Two full mechs at once.
    Pair,
    /// A rival.
    Rival(Ace),
}

/// What is left of the player and what they have picked up, from one fight to the next.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Carried {
    /// A share of all the armor that the mech has.
    pub armor: Fp,
    pub upgrades: Upgrades,
    /// [`Upgrade::SecondWind`] has done what it does.
    pub winded: bool,
}

impl Default for Carried {
    fn default() -> Self {
        Self { armor: Fp::ONE, upgrades: Upgrades::default(), winded: false }
    }
}

/// One fight of a run, and all there is to know to begin it.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct RunStage {
    pub seed: u32,
    /// How many were won before it.
    pub number: u16,
    /// How hard the run is.
    pub level: Level,
    pub carried: Carried,
}

/// What can be had after a fight.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Offer {
    /// Some of the armor back.
    Mend,
    Upgrade(Upgrade),
    /// Another mech with all of its armor. Which one is up to whoever knows what mechs there are, by this number.
    Mech(u32),
}

/// A number that looks like chance and follows from what it was made of.
struct Dice(u32);

impl Dice {
    fn of(seed: u32, number: u32, what: u32) -> Self {
        let mut dice = Self(seed);
        for part in [number, what] {
            dice.0 = dice.next() ^ part.wrapping_mul(0x9E37_79B9);
        }
        dice
    }

    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_add(0x9E37_79B9);
        let mut mixed = self.0;
        mixed = (mixed ^ mixed >> 16).wrapping_mul(0x7FEB_352D);
        mixed = (mixed ^ mixed >> 15).wrapping_mul(0x846C_A68B);
        mixed ^ mixed >> 16
    }

    fn below(&mut self, end: usize) -> usize {
        (self.next() >> 8) as usize % end.max(1)
    }

    fn shuffle<T>(&mut self, all: &mut [T]) {
        for last in (1..all.len()).rev() {
            all.swap(last, self.below(last + 1));
        }
    }
}

/// Who may wait at the end of each leg of the first lap: those who came first, all but the gravest, and the gravest.
const WAITS: [&[Ace]; 3] = [
    &[Ace::Marrow, Ace::Odile, Ace::Anneke, Ace::Merrin, Ace::Patience, Ace::Hush],
    &[Ace::Marrow, Ace::Hush, Ace::Merrin, Ace::Patience, Ace::Marshal, Ace::Cinder, Ace::Vigil],
    &[Ace::Volans, Ace::Penitent, Ace::Verdict, Ace::Vigil, Ace::Cinder, Ace::Marshal],
];

/// Who comes together, five to a squad and over again. Every fight with light mechs in it has one of these.
const PACKS: [&[TroopKind]; 5] = {
    use TroopKind::{Drummer, Lancer, Rocketeer, Skate, Stoker};
    [
        &[Lancer, Lancer, Drummer, Lancer, Lancer],
        &[Skate, Skate, Lancer, Skate, Skate],
        &[Stoker, Lancer, Stoker, Lancer, Drummer],
        &[Rocketeer, Lancer, Rocketeer, Lancer, Lancer],
        &[Drummer, Skate, Drummer, Lancer, Skate],
    ]
};
const PACK_IN_SPACE: &[TroopKind] = {
    use TroopKind::{Garfish, Grouper};
    &[Garfish, Garfish, Grouper, Garfish, Garfish]
};

/// The most light mechs there are at once, and the most that have to be destroyed.
const CROWD: usize = 20;
const MOST: u16 = 60;
/// Ticks until the full mech comes in a fight that only has to be seen out.
const COMES_LATE: u16 = 20 * 60;
/// Ticks from one light mech that stops to the next, once it is over.
const STOPS: u32 = 5;

impl Trial {
    /// Whether it can be fought there. A rival's entrance takes ground to stand on, and so does a duel with blades.
    fn suits(self, place: Place) -> bool {
        match self {
            Self::Duel => true,
            Self::Blades | Self::Rival(_) => place != Place::Drift,
            Self::Swarm | Self::Escort | Self::Holdout | Self::Pair => place.holds_battles(),
        }
    }

    /// How many full mechs are against the player.
    pub fn foes(self) -> usize {
        match self {
            Self::Swarm => 0,
            Self::Pair => 2,
            Self::Duel | Self::Escort | Self::Holdout | Self::Blades | Self::Rival(_) => 1,
        }
    }
}

impl RunStage {
    pub fn first(seed: u32, level: Level) -> Self {
        Self { seed, number: 0, level, carried: Carried::default() }
    }

    /// The one after it.
    #[must_use]
    pub fn next(self, carried: Carried) -> Self {
        Self { number: self.number.saturating_add(1), carried, ..self }
    }

    /// All the fights of one lap.
    fn lap(seed: u32, lap: u32) -> [(Place, Trial); LAP as usize] {
        let mut dice = Dice::of(seed, lap, 0);
        let mut early = [Trial::Duel, Trial::Swarm];
        let mut late = [Trial::Escort, Trial::Holdout, Trial::Blades, Trial::Pair];
        dice.shuffle(&mut early);
        dice.shuffle(&mut late);
        // Two at once is nothing for the beginning.
        if late[0] == Trial::Pair {
            late.swap(0, 2);
        }
        let mut met = Vec::new();
        let mut rival = |leg: usize, dice: &mut Dice| {
            let all: &[Ace] = if lap == 0 { WAITS[leg] } else { &Ace::ALL };
            let fresh: Vec<Ace> = all.iter().copied().filter(|ace| !met.contains(ace)).collect();
            let ace = fresh[dice.below(fresh.len())];
            met.push(ace);
            Trial::Rival(ace)
        };
        let [a, b, c] = [0, 1, 2].map(|leg| rival(leg, &mut dice));
        let trials = [early[0], early[1], a, late[0], late[1], b, late[2], late[3], c];
        let mut places = Place::ALL.to_vec();
        dice.shuffle(&mut places);
        trials.map(|trial| {
            // There is one more of them than there are fights, and no trial rules out more than one.
            let at = places.iter().position(|place| trial.suits(*place)).expect("a place for everything");
            (places.remove(at), trial)
        })
    }

    fn plan(self) -> (Place, Trial) {
        Self::lap(self.seed, u32::from(self.number / LAP))[usize::from(self.number % LAP)]
    }

    pub fn place(self) -> Place {
        self.plan().0
    }

    pub fn trial(self) -> Trial {
        self.plan().1
    }

    /// Which third of a lap it is in.
    pub fn leg(self) -> u16 {
        self.number % LAP / LEG
    }

    /// Whether winning it is the end of a whole run.
    pub fn is_last(self) -> bool {
        self.number % LAP == LAP - 1
    }

    /// Something to pick by that is the same every time, one for each `what`.
    pub fn chance(self, what: u32) -> u32 {
        Dice::of(self.seed, u32::from(self.number), 100 + what).next()
    }

    /// How well the full mechs in it are flown. Two at once leave each other room. Whoever goes on after the end meets better
    /// ones.
    pub fn flown(self) -> Level {
        let level = match (self.trial(), self.level) {
            (Trial::Pair, Level::Hard) => Level::Normal,
            (Trial::Pair, _) => Level::Easy,
            (_, level) => level,
        };
        if self.number < LAP { level } else { level.next() }
    }

    /// Light mechs on the field at once, and how many more come for those that are destroyed.
    fn light(self) -> (usize, u16) {
        let on = usize::from(self.number);
        match self.trial() {
            Trial::Swarm => {
                let all = (14 + 3 * self.number).min(MOST);
                let once = (8 + on).min(CROWD);
                (once, all - once as u16)
            }
            Trial::Escort => ((4 + on / 2).min(12), 6 + self.number),
            Trial::Holdout => ((7 + on / 2).min(15), u16::MAX),
            Trial::Duel | Trial::Blades | Trial::Pair | Trial::Rival(_) => (0, 0),
        }
    }

    /// What armor the full mechs have left, as a share: nobody comes to the early ones fresh.
    fn armor(self, tuning: &Tuning) -> Fp {
        let share = tuning.run_worn + tuning.run_wears * i32::from(self.number.min(100));
        let share = if self.trial() == Trial::Pair { share * 7 / 10 } else { share };
        (share / 100).clamp(Fp::lit("0.1"), Fp::ONE)
    }

    /// What there is to pick from once it is won. The same as long as what is carried is.
    pub fn offers(self) -> Vec<Offer> {
        let mut dice = Dice::of(self.seed, u32::from(self.number), 1);
        let mut left: Vec<Upgrade> = Upgrade::ALL.into_iter().filter(|new| self.carried.upgrades.takes(*new)).collect();
        dice.shuffle(&mut left);
        // Whoever has just beaten a rival has earned a look at somebody else's hangar.
        let trades = self.number % LEG == LEG - 1;
        let mut offers = vec![Offer::Mend];
        offers.extend(left.into_iter().take(if trades { 2 } else { 3 }).map(Offer::Upgrade));
        if trades {
            offers.push(Offer::Mech(dice.next()));
        }
        offers
    }

    /// What is carried on once somebody has picked this.
    #[must_use]
    pub fn picked(carried: Carried, offer: Offer, tuning: &Tuning) -> Carried {
        match offer {
            Offer::Mend => Carried { armor: (carried.armor + tuning.run_repair / 100).min(Fp::ONE), ..carried },
            Offer::Upgrade(new) => Carried { upgrades: carried.upgrades.with(new), ..carried },
            Offer::Mech(_) => Carried { armor: Fp::ONE, ..carried },
        }
    }
}

/// How a fight of a run is going.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Survival {
    pub stage: RunStage,
    pub trial: Trial,
    pub outcome: Option<Outcome>,
    /// The tick it was decided in.
    pub ended: u32,
    /// Light mechs that are still to come for those that are destroyed.
    pub(crate) reserves: u16,
    /// What only some upgrades need.
    pub(crate) kit: upgrades::Kit,
}

impl Survival {
    /// Taken apart by name, so that a new field does not compile until it is added here.
    pub(crate) fn add_to(&self, sum: &mut Checksum) {
        let Self { stage, trial, outcome, ended, reserves, kit } = self;
        let RunStage { seed, number, level, carried } = stage;
        let Carried { armor, upgrades, winded } = carried;
        for value in [i64::from(*seed), i64::from(*number), *level as i64, i64::from(*winded), i64::from(upgrades.0)] {
            sum.add(value);
        }
        sum.fp(*armor);
        sum.add(match trial {
            Trial::Duel => 0,
            Trial::Swarm => 1,
            Trial::Escort => 2,
            Trial::Holdout => 3,
            Trial::Blades => 4,
            Trial::Pair => 5,
            Trial::Rival(ace) => 6 + *ace as i64,
        });
        sum.add(outcome.map_or(-1, |outcome| outcome as i64));
        sum.add(i64::from(*ended) << 16 | i64::from(*reserves));
        kit.add_to(sum);
    }
}

impl World {
    /// A fight of a run from its beginning. The player's mech is the first of [`World::mechs`], and then come `foes`, one for
    /// each of [`Trial::foes`]. A rival comes by [`World::wait_at_the_end`] after that.
    ///
    /// # Panics
    /// If there aren't as many foes as that.
    pub fn for_survival(stage: RunStage, tuning: Tuning, player: Loadout, foes: &[Loadout]) -> Self {
        let (place, trial) = stage.plan();
        assert_eq!(foes.len(), trial.foes(), "{trial:?} is against so many");
        let (light, reserves) = stage.light();
        let player = stage.carried.upgrades.fit(player);
        let mut world = Self::for_battle(place.arena(), tuning, [&[player], foes], light);
        let pack = if world.arena.space.is_some() { PACK_IN_SPACE } else { PACKS[stage.chance(0) as usize % PACKS.len()] };
        for (index, kind) in (light..light * 2).zip(pack.iter().cycle()) {
            world.enlist(index, *kind);
        }
        let battle = world.battle.as_mut().expect("just made");
        // What the fight asks for decides it, and not how many are left.
        (battle.strength, battle.full_strength) = ([u16::MAX; 2], [u16::MAX; 2]);
        // Nobody is on the player's side.
        battle.troops.iter_mut().take(light).for_each(|troop| troop.down_ticks = u16::MAX);
        world.survival = Some(Survival { stage, trial, outcome: None, ended: 0, reserves, kit: upgrades::Kit::default() });
        if light > 0 {
            world.cover(0, stage.level);
        }
        for foe in 1..world.mechs.len() {
            world.set_level(foe, stage.flown());
            world.set_rewards(foe, Level::Normal);
        }
        if trial == Trial::Holdout {
            world.mechs[1].down_ticks = COMES_LATE;
        }
        world.only_sabers(trial == Trial::Blades);
        world.mechs[0].armor = mul(world.tuning_of(0).armor_max, stage.carried.armor).max(Fp::ONE);
        // Nobody else comes fresh from the hangar either.
        let share = stage.armor(&tuning);
        for foe in 1..world.mechs.len() {
            world.mechs[foe].armor = mul(world.tuning_of(foe).armor_max, share);
        }
        world
    }

    /// Puts the rival into the only other mech, for a fight that is with one. They come with all of their armor, in another of
    /// `forms` each time, and from the second on it takes more than that to stop them. For before the first step.
    pub fn wait_at_the_end(&mut self, ace: Ace, forms: &[Loadout]) {
        let Some(stage) = self.survival.as_ref().map(|survival| survival.stage) else { return };
        self.cast(1, ace, forms, u32::from(stage.number / LEG));
        if stage.number >= LEG {
            self.hunt(1);
        }
    }

    /// Whether this fight of a run is won. What was still on its way to the player then counts for nothing.
    pub(crate) fn is_through(&self) -> bool {
        self.survival.as_ref().is_some_and(|survival| survival.outcome == Some(Outcome::Won))
    }

    /// Whether this is a run, and this mech the one that is on it.
    pub(crate) fn is_on_a_run(&self, mech: usize) -> bool {
        mech == 0 && self.survival.is_some()
    }

    /// Whether there is nobody left to come for a light mech of this side. If there is, this one is called.
    pub(crate) fn has_run_out(&mut self, side: u8) -> bool {
        let Some(survival) = &mut self.survival else { return false };
        if side == 0 || survival.reserves == 0 {
            return true;
        }
        if survival.reserves != u16::MAX {
            survival.reserves -= 1;
        }
        false
    }

    /// What is left of something that hits the player, in this fight of the run.
    pub(crate) fn counted_on_a_run(&self, damage: Fp) -> Option<Fp> {
        let survival = self.survival.as_ref().filter(|_| damage <= crate::combat::ENDS)?;
        let first = [self.tuning.run_easy, self.tuning.run_normal, self.tuning.run_hard][survival.stage.level as usize];
        let share = first + self.tuning.run_grows * i32::from(survival.stage.number.min(100));
        Some(mul(damage, share.min(fp_int(200)) / 100))
    }

    /// How many light mechs are left to destroy, and how many there were, if that is what this is about.
    pub fn swarm(&self) -> Option<(u16, u16)> {
        let survival = self.survival.as_ref().filter(|survival| survival.trial == Trial::Swarm)?;
        let (once, more) = survival.stage.light();
        let here = self.battle.as_ref()?.troops.iter().filter(|troop| troop.side == 1 && troop.alive()).count() as u16;
        Some((here + survival.reserves, once as u16 + more))
    }

    /// Ticks until it has been held for long enough, if that is what this is about.
    pub fn holds_for(&self) -> Option<u32> {
        let survival = self.survival.as_ref().filter(|survival| survival.trial == Trial::Holdout)?;
        let seconds = self.tuning.run_hold + fp_int(5 * i32::from(survival.stage.number.min(12) / LEG));
        Some(u32::from(ticks(seconds)).saturating_sub(self.tick))
    }

    /// What the player takes along to the next fight.
    pub fn carried(&self) -> Option<Carried> {
        let survival = self.survival.as_ref()?;
        let armor = self.mechs[0].armor / self.tuning_of(0).armor_max.max(Fp::ONE);
        let mended = armor + self.tuning.run_mends / 100;
        Some(Carried { armor: mended.min(Fp::ONE), ..survival.stage.carried })
    }

    /// Ends this fight of the run as it stands, for whoever wants to see what comes after it.
    pub fn end_the_fight(&mut self, outcome: Outcome) {
        let whole = Fp::MAX / 2;
        match outcome {
            Outcome::Lost => {
                // Whoever could still get up again would only do that, and the fight would go on.
                self.survival.iter_mut().for_each(|survival| survival.stage.carried.winded = true);
                self.hurt(0, 1, whole, Fp::ZERO, Vec2Fp::ZERO);
            }
            Outcome::Won => {
                self.survival.iter_mut().for_each(|survival| survival.reserves = 0);
                (1..self.first_fixture()).filter(|unit| self.side(*unit) == 1).collect::<Vec<_>>().into_iter().for_each(|unit| {
                    self.hurt(unit, 0, whole, Fp::ZERO, Vec2Fp::ZERO);
                });
            }
        }
    }

    /// Sees whether this fight of the run is over, and what comes of it.
    pub(crate) fn run_on(&mut self) {
        let Some(survival) = &self.survival else { return };
        let (trial, outcome) = (survival.trial, survival.outcome);
        if let Some(outcome) = outcome {
            if outcome == Outcome::Won && (self.tick - survival.ended).is_multiple_of(STOPS) {
                self.stop_one();
            }
            return;
        }
        self.run_upgrades();
        let foes_down = self.mechs[1..].iter().all(|foe| !foe.alive());
        let won = match trial {
            Trial::Swarm => self.swarm().is_some_and(|(left, _)| left == 0),
            Trial::Holdout => self.holds_for() == Some(0),
            Trial::Duel | Trial::Escort | Trial::Blades | Trial::Pair | Trial::Rival(_) => foes_down,
        };
        let outcome = if !self.mechs[0].alive() {
            Outcome::Lost
        } else if won {
            Outcome::Won
        } else {
            return;
        };
        let tick = self.tick;
        let survival = self.survival.as_mut().expect("there is one");
        (survival.outcome, survival.ended) = (Some(outcome), tick);
        // Nobody comes back from here on.
        self.battle.iter_mut().for_each(|battle| battle.winner = Some(u8::from(outcome == Outcome::Lost)));
    }

    /// Nobody flies the light ones. Once it is over they stop where they are, one after another, and go up. A full mech that
    /// is still there goes the same way.
    fn stop_one(&mut self) {
        let next = (1..self.first_fixture()).rev().find(|unit| self.side(*unit) == 1 && self.unit(*unit).alive);
        let Some(unit) = next else { return };
        self.hurt(unit, unit, Fp::MAX / 2, Fp::ZERO, Vec2Fp::ZERO);
    }

    /// The air bursts at the player's doing, and everybody near is hurt by it and thrown.
    fn burst_near(&mut self, at: Vec3Fp, reach: Fp, damage: Fp, impact: Fp, push: Fp) {
        self.tell(0, EventKind::WreckBurst { at, reach });
        self.blast_units(at, reach, damage, impact, push, 0, Some(0));
    }
}

/// What a mech that is on a run is built from: what it was, and the core that it has picked up.
impl Upgrades {
    fn fit(self, mut mech: Loadout) -> Loadout {
        for (upgrade, core) in [(Upgrade::Floodtide, "floodtide"), (Upgrade::Broadside, "broadside"), (Upgrade::Molt, "molt")] {
            if self.has(upgrade) {
                mech.set(Slot::Core, core).expect("every mech takes a core");
            }
        }
        mech
    }
}
