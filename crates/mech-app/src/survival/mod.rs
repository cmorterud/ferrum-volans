//! The survival run: fight after fight across the arenas with what is left of the mech, and something to pick after each of
//! them. What a run is made of is in `mech-sim/src/survival.rs`. Here is which one the player is on, kept in `garage/` so
//! that it goes on another day, who is met on it, and what there is to see of it in a fight. Its pages are in `menu`.

pub mod words;

use crate::Draw;
use crate::Options;
use crate::aces;
use crate::campaign;
use crate::combat::Combat;
use crate::design::{Design, Designs, GARAGE};
use crate::hud::{TOP, small};
use crate::kept;
use crate::letters::{BONE, FAINT, ORANGE};
use crate::look::{Look, Style};
use crate::sim::{Fight, Happened, PLAYER, Role, Shown, Sim, step, vec3};
use bevy::prelude::*;
use mech_art::fx::{Dice, Fx};
use mech_sim::{Ace, Carried, EventKind, Fp, Level, Offer, Outcome, RunStage, TICKS_PER_SECOND, Trial, Tuning, Upgrade};
use std::io::ErrorKind;
use std::path::PathBuf;
use web_time::{SystemTime, UNIX_EPOCH};

pub use words::opens;

const FILE: &str = "survival.toml";
/// Ticks from the end of a fight until the next one is picked: long enough to see how it ended.
pub const SEEN: u32 = 3 * TICKS_PER_SECOND as u32;

/// A run that isn't over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Under {
    /// The fight that comes next, or the one that was just won.
    pub stage: RunStage,
    /// Which of [`campaign::mechs`] is flown, or what the player built themselves.
    pub mech: usize,
    /// What is left after that fight, if it is won. Then something is to be picked before the next.
    pub left: Option<Carried>,
}

/// A fight that ended a run, or the last of a whole one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ended {
    pub stage: RunStage,
    pub mech: usize,
    pub won: bool,
    /// Whether nobody got so far before on this level.
    pub best: bool,
}

#[derive(Resource, Default)]
pub struct Run {
    pub on: Option<Under>,
    /// How the last one ended, until the player has left the page that says so.
    pub ended: Option<Ended>,
    /// Which mech the last run began in.
    pub mech: usize,
    /// The most fights that were won in one run, for each level.
    best: [u16; Level::ALL.len()],
    /// Where it is kept, if it is.
    file: Option<PathBuf>,
}

impl Under {
    /// The fight that is next, whatever is picked before it.
    pub fn next(&self) -> RunStage {
        self.left.map_or(self.stage, |left| self.stage.next(left))
    }

    /// What is carried on, before anything is picked.
    pub fn carries(&self) -> Carried {
        self.left.unwrap_or(self.stage.carried)
    }

    /// The mech that is offered with this. Never the one that is flown.
    pub fn trade(&self, chance: u32) -> usize {
        let all = campaign::mechs().len();
        let at = chance as usize % all;
        if at == self.mech { (at + 1) % all } else { at }
    }
}

impl Run {
    fn kept_in(folder: &std::path::Path) -> Self {
        let file = folder.join(FILE);
        let text = match kept::read(&file) {
            Ok(text) => text,
            Err(why) if why.kind() == ErrorKind::NotFound => return Self { file: Some(file), ..default() },
            Err(why) => {
                warn!("{}: {why}", file.display());
                return Self::default();
            }
        };
        match text.parse::<toml::Table>() {
            Ok(table) => Self { file: Some(file), ..Self::read(&table) },
            Err(why) => {
                // Whoever wrote that may still want it.
                warn!("{}: {why}. No run is kept until it is mended or gone", file.display());
                Self::default()
            }
        }
    }

    /// What can't be made out is left out: then there is no run to go on with, but what was reached before stays.
    fn read(table: &toml::Table) -> Self {
        let best = table.get("best").and_then(|best| best.as_table());
        let best = Level::ALL.map(|level| best.and_then(|best| number(best.get(level.name()))).unwrap_or(0));
        let mech = table.get("mech").and_then(|name| name.as_str()).map_or(0, campaign::mech_named);
        let on = table.get("run").and_then(|run| run.as_table()).and_then(|run| {
            let carried = |run: &toml::Table| {
                let known = |name: &toml::Value| Upgrade::named(name.as_str()?);
                let upgrades = run.get("upgrades")?.as_array()?.iter().map(known).collect::<Option<_>>()?;
                let armor = Fp::checked_from_num(run.get("armor")?.as_float()?)?.clamp(Fp::ZERO, Fp::ONE);
                Some(Carried { armor, upgrades, winded: run.get("winded")?.as_bool()? })
            };
            let stage = RunStage {
                seed: number(run.get("seed"))?,
                number: number(run.get("won"))?,
                level: Level::named(run.get("level")?.as_str()?)?,
                carried: carried(run)?,
            };
            let mech = campaign::mech_named(run.get("mech")?.as_str()?);
            let left = match run.get("left") {
                Some(left) => Some(carried(left.as_table()?)?),
                None => None,
            };
            Some(Under { stage, mech, left })
        });
        Self { on, mech, best, ..default() }
    }

    fn write(&self) -> toml::Table {
        let carried = |carried: Carried| {
            let upgrades: Vec<toml::Value> = carried.upgrades.iter().map(|upgrade| upgrade.id().into()).collect();
            toml::Table::from_iter([
                ("armor".into(), carried.armor.to_num::<f64>().into()),
                ("upgrades".into(), upgrades.into()),
                ("winded".into(), carried.winded.into()),
            ])
        };
        let best = Level::ALL.into_iter().zip(self.best).map(|(level, best)| (level.name().into(), i64::from(best).into()));
        let mut table = toml::Table::from_iter([
            ("mech".into(), campaign::name_of(self.mech).into()),
            ("best".into(), toml::Table::from_iter(best).into()),
        ]);
        if let Some(Under { stage, mech, left }) = self.on {
            let mut run = carried(stage.carried);
            run.insert("seed".into(), i64::from(stage.seed).into());
            run.insert("won".into(), i64::from(stage.number).into());
            run.insert("level".into(), stage.level.name().into());
            run.insert("mech".into(), campaign::name_of(mech).into());
            if let Some(left) = left {
                run.insert("left".into(), carried(left).into());
            }
            table.insert("run".into(), run.into());
        }
        table
    }

    fn save(&self) {
        let Some(file) = &self.file else { return };
        if let Err(why) = kept::write_whole(file, &self.write().to_string()) {
            warn!("could not save {}: {why}", file.display());
        }
    }

    pub fn best(&self, level: Level) -> u16 {
        self.best[level as usize]
    }

    /// A run that nobody has seen yet.
    pub fn fresh(level: Level) -> RunStage {
        let seed = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |now| now.as_micros() as u32);
        RunStage::first(seed, level)
    }

    /// The player sets out on this one.
    pub fn begin(&mut self, stage: RunStage, mech: usize) {
        (self.on, self.ended, self.mech) = (Some(Under { stage, mech, left: None }), None, mech);
        self.save();
    }

    /// And gives it up.
    pub fn give_up(&mut self) {
        (self.on, self.ended) = (None, None);
        self.save();
    }

    /// What there is to pick from, if it is time for that.
    pub fn offers(&self) -> Vec<Offer> {
        self.on.filter(|on| on.left.is_some()).map_or_else(Vec::new, |on| on.stage.offers())
    }

    /// Picks one of those, and says what fight is next.
    pub fn pick(&mut self, which: usize, tuning: &Tuning) -> Option<RunStage> {
        let offer = *self.offers().get(which)?;
        let on = self.on.as_mut()?;
        if let Offer::Mech(chance) = offer {
            on.mech = on.trade(chance);
        }
        on.stage = on.stage.next(RunStage::picked(on.left.take()?, offer, tuning));
        let stage = on.stage;
        self.ended = None;
        self.save();
        Some(stage)
    }

    /// This fight is over, with so much left if it was won.
    fn settle(&mut self, stage: RunStage, left: Option<Carried>) {
        let Some(on) = self.on.as_mut().filter(|on| on.stage == stage && on.left.is_none()) else { return };
        let (mech, won) = (on.mech, left.is_some());
        on.left = left;
        let count = stage.number + u16::from(won);
        let best = count > self.best(stage.level);
        self.best[stage.level as usize] = count.max(self.best(stage.level));
        if !won || stage.is_last() {
            self.ended = Some(Ended { stage, mech, won, best });
        }
        if !won {
            self.on = None;
        }
        self.save();
    }
}

/// A fight of a run, as it is given to the program: which run, which of its fights counted from one, and what is carried.
pub fn stage_named(name: &str) -> Option<RunStage> {
    let mut parts = name.split(':');
    let (seed, number) = (parts.next()?.parse().ok()?, parts.next()?.parse::<u16>().ok()?.checked_sub(1)?);
    let upgrades = parts.next().map_or(Some(default()), |names| names.split(',').map(Upgrade::named).collect())?;
    let carried = Carried { upgrades, ..default() };
    Some(RunStage { number, carried, ..RunStage::first(seed, Level::Normal) })
}

fn number<T: TryFrom<i64>>(value: Option<&toml::Value>) -> Option<T> {
    T::try_from(value?.as_integer()?).ok()
}

/// The rival in this fight, if there is one.
pub fn rival(stage: RunStage) -> Option<Ace> {
    if let Trial::Rival(ace) = stage.trial() { Some(ace) } else { None }
}

/// Who flies the full mechs that are against the player. Everybody else is in one of the ready-made ones, no two in the same.
pub fn foes(stage: RunStage) -> Vec<&'static Design> {
    if let Some(ace) = rival(stage) {
        return vec![&aces::mechs(ace)[0]];
    }
    let all = campaign::mechs();
    let first = stage.chance(10) as usize;
    (0..stage.trial().foes())
        .map(|foe| &all[(first + foe * (1 + stage.chance(11) as usize % (all.len() - 1))) % all.len()].design)
        .collect()
}

/// All that this run is, if it is one: in lines for a page.
pub fn carried(upgrades: impl Iterator<Item = Upgrade>) -> String {
    upgrades.map(|upgrade| words::upgrade(upgrade)[0]).collect::<Vec<_>>().join(", ")
}

/// Whether the player has seen how this fight ended.
pub fn is_seen(sim: &Sim) -> bool {
    let survival = sim.world.survival.as_ref().filter(|survival| survival.outcome.is_some());
    survival.is_some_and(|survival| sim.world.tick > survival.ended + SEEN)
}

pub fn plugin(app: &mut App) {
    let options = app.world().resource::<Options>();
    let (fight, tours) = (options.fight, options.tour.is_some());
    let mut run = if options.as_new() || options.fight.run().is_some() { Run::default() } else { Run::kept_in(GARAGE.as_ref()) };
    if let Fight::Run(stage) = fight {
        // To look at one of its fights, or at what comes after it.
        run.on = Some(Under { stage, mech: 0, left: None });
    } else if tours {
        run.best = [LAP_SHOWN, 5, 2];
    }
    app.insert_resource(run)
        .add_systems(Startup, build)
        .add_systems(FixedUpdate, judge.after(step))
        .add_systems(Update, (muster, burst))
        .add_systems(Update, show.in_set(Draw::Hud));
}

/// How far somebody got on easy, in the pictures of the menu.
const LAP_SHOWN: u16 = mech_sim::LAP;

/// Keeps what came of a fight in the tick it ends, so that nobody gets out of it by leaving.
pub(crate) fn judge(sim: Res<Sim>, mut run: ResMut<Run>) {
    // As it began: a mech that got up again carries that by now.
    let Some((survival, stage)) = sim.world.survival.as_ref().zip(sim.fight().run()) else { return };
    let waits = |on: &Under| on.stage == stage && on.left.is_none();
    if let Some(outcome) = survival.outcome
        && run.on.as_ref().is_some_and(waits)
    {
        run.settle(stage, sim.world.carried().filter(|_| outcome == Outcome::Won));
    }
}

/// Puts those who are met into their mechs, whatever was picked for the rival of a duel.
fn muster(sim: Res<Sim>, mut designs: ResMut<Designs>, mut was: Local<Option<RunStage>>) {
    let now = sim.fight().run();
    if *was == now {
        return;
    }
    *was = now;
    designs.known = match now {
        // A rival brings their own (`aces.rs`).
        Some(stage) if rival(stage).is_none() => {
            let all = foes(stage).into_iter().enumerate();
            all.map(|(place, design)| (Role { side: 1, place }, design.clone())).collect()
        }
        _ => Vec::new(),
    };
}

/// What the player's upgrades do that nothing else shows.
fn burst(
    look: Res<Look>,
    sim: Res<Sim>,
    shown: Res<Shown>,
    mut happened: MessageReader<Happened>,
    fx: Option<ResMut<Fx>>,
    combat: Option<ResMut<Combat>>,
    mut dice: Local<Option<Dice>>,
) {
    let (Some(mut fx), Some(mut combat)) = (fx, combat) else { return };
    let art = look.shown == Style::Art;
    for Happened(event) in happened.read().filter(|happened| happened.0.mech == PLAYER) {
        match event.kind {
            // A light mech that does this is drawn elsewhere (`light.rs`).
            EventKind::WreckBurst { at, reach } => {
                let (at, reach) = (vec3(at), reach.to_num::<f32>());
                combat.flash(at, Vec3::new(1.0, 0.7, 0.4), 4.0e8, 0.25);
                if art {
                    let dice = dice.get_or_insert_with(|| Dice(7));
                    fx.explosion(at, reach / 2.6, dice);
                }
            }
            EventKind::Shed { .. } => {
                let at = shown.player().position + Vec3::Y * 10.0;
                combat.flash(at, Vec3::new(0.6, 0.9, 1.0), 4.0e8, 0.2);
                combat.explode(at, 0.9, Vec3::new(0.9, 1.5, 1.8));
            }
            EventKind::Rises if sim.world.survival.is_some() => {
                let at = shown.player().position + Vec3::Y * 9.0;
                combat.flash(at, Vec3::new(1.0, 0.8, 0.5), 8.0e8, 0.6);
                combat.explode(at, 2.2, Vec3::new(3.0, 2.2, 1.0));
            }
            _ => {}
        }
    }
}

/// What is carried, in a fight: one line for each thing.
#[derive(Component)]
struct Line(usize);

#[derive(Component)]
struct Lines;

/// More than these are hardly ever carried, and the newest matter most.
const LINES: usize = 12;

fn build(mut commands: Commands) {
    let node = Node {
        position_type: PositionType::Absolute,
        top: px(TOP),
        right: px(22),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::FlexEnd,
        row_gap: px(1),
        ..default()
    };
    commands.spawn((Lines, node, Visibility::Hidden)).with_children(|lines| {
        for line in 0..LINES {
            lines.spawn((Line(line), Text::default(), small(16.0), TextColor(FAINT)));
        }
    });
}

/// How something that is carried stands: it does what it does all the time, or right now, or no longer.
#[derive(Clone, Copy, PartialEq)]
enum State {
    Carried,
    Works,
    Spent,
}

fn state(sim: &Sim, upgrade: Upgrade) -> State {
    let world = &sim.world;
    let works = match upgrade {
        Upgrade::Husk => world.has_a_husk(),
        Upgrade::Cornered => world.is_cornered(),
        Upgrade::Slipstream => world.is_in_the_slipstream(),
        Upgrade::SecondWind if world.survival.as_ref().is_some_and(|run| run.stage.carried.winded) => return State::Spent,
        _ => false,
    };
    if works { State::Works } else { State::Carried }
}

fn show(sim: Res<Sim>, mut all: Single<&mut Visibility, With<Lines>>, mut lines: Query<(&Line, &mut Text, &mut TextColor)>) {
    let survival = sim.world.survival.as_ref();
    all.set_if_neq(if survival.is_some() { Visibility::Inherited } else { Visibility::Hidden });
    let Some(survival) = survival else { return };
    let carried = survival.stage.carried.upgrades;
    for (Line(line), mut text, mut color) in &mut lines {
        let upgrade = carried.iter().nth(*line);
        let words = upgrade.map_or("", |upgrade| words::upgrade(upgrade)[0]);
        if text.0 != words {
            text.0 = words.into();
        }
        color.set_if_neq(TextColor(match upgrade.map(|upgrade| state(&sim, upgrade)) {
            Some(State::Works) => ORANGE,
            Some(State::Spent) => FAINT.with_alpha(0.35),
            _ => BONE.with_alpha(0.7),
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_run_is_kept_as_it_is_and_what_cannot_be_read_is_left_alone() {
        let folder = std::env::temp_dir().join(format!("ferrum-volans-{}-run", std::process::id()));
        let mut run = Run::kept_in(&folder);
        assert!(run.on.is_none() && run.file.is_some());
        let carried = Carried {
            armor: Fp::lit("0.375"),
            upgrades: [Upgrade::Husk, Upgrade::SecondWind].into_iter().collect(),
            winded: true,
        };
        run.begin(RunStage { seed: u32::MAX - 4, number: 4, level: Level::Hard, carried }, campaign::mechs().len());
        let read = Run::kept_in(&folder);
        assert_eq!((read.on, read.mech, read.best), (run.on, run.mech, [0; 3]));
        run.settle(run.on.unwrap().stage, Some(Carried { armor: Fp::lit("0.25"), ..carried }));
        let read = Run::kept_in(&folder);
        assert_eq!((read.on, read.best(Level::Hard)), (run.on, 5));
        assert_eq!(read.offers(), run.offers());
        // The same fight can't be won or lost twice.
        run.settle(run.on.unwrap().stage, None);
        assert!(run.on.is_some());

        let file = folder.join(FILE);
        let text = kept::read(&file).unwrap();
        std::fs::write(&file, text.replace("husk", "something else")).unwrap();
        let read = Run::kept_in(&folder);
        assert!(read.on.is_none() && read.best(Level::Hard) == 5, "what was reached stays");
        std::fs::write(&file, "best = ").unwrap();
        Run::kept_in(&folder).give_up();
        assert_eq!(kept::read(&file).unwrap(), "best = ");
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn nobody_is_met_twice_in_the_same_mech_and_no_mech_is_traded_for_itself() {
        for seed in 0..60 {
            for number in 0..mech_sim::LAP {
                let stage = RunStage { number, ..RunStage::first(seed, Level::Normal) };
                let foes = foes(stage);
                assert_eq!(foes.len(), stage.trial().foes());
                assert!(foes.iter().enumerate().all(|(at, foe)| foes[..at].iter().all(|other| other.name != foe.name)));
                let on = Under { stage, mech: seed as usize % 8, left: None };
                assert_ne!(on.trade(stage.chance(3)), on.mech);
            }
        }
    }

    #[test]
    fn every_fight_of_a_run_begins_with_its_own_and_a_rival_comes_in_their_own_mech() {
        let designs = Designs::named(&[None, None]);
        for number in 0..mech_sim::LAP {
            let stage = RunStage { number, ..RunStage::first(11, Level::Easy) };
            let fight = Fight::Run(stage);
            let mut sim = Sim::new(stage.place(), fight, default(), &designs.loadouts()).at(Level::Hard).against(None, 0);
            assert_eq!((sim.level(), sim.world.mechs.len()), (Level::Easy, fight.crew()));
            assert_eq!(sim.ace().map(|rival| rival.ace), rival(stage));
            assert!(fight.fits(sim.place()) && !is_seen(&sim));
            (0..30).for_each(|_| sim.fly(&vec![default(); fight.crew()]));
            sim.restart();
            assert_eq!((sim.world.tick, sim.fight(), sim.ace().map(|rival| rival.ace)), (0, fight, rival(stage)));
        }
    }

    #[test]
    fn a_fight_is_named_to_the_program_by_its_run_and_its_number() {
        let stage = stage_named("7:4:remora,husk").unwrap();
        assert_eq!((stage.seed, stage.number), (7, 3));
        assert!(stage.carried.upgrades.has(Upgrade::Husk) && stage.carried.upgrades.iter().count() == 2);
        assert!(stage_named("7:1").is_some_and(|stage| stage.carried == Carried::default()));
        assert!(["7", "7:0", "x:1", "7:1:nothing"].iter().all(|name| stage_named(name).is_none()));
    }
}
