//! The campaign: which mission comes after which, what the player has done of it, and what winning one earns. Kept in
//! `garage/`, so a scripted run neither has any of it nor adds to it.
//!
//! What a mission is stays in its own file. Here is only where it stands among the others.

use crate::Options;
use crate::design::GARAGE;
use crate::mission;
use crate::sim::{Fight, Sim, step};
use bevy::prelude::*;
use mech_sim::{Level, MissionKind, Outcome, TICKS_PER_SECOND};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

const FILE: &str = "campaign.toml";

/// The missions in the order they are flown in, act by act. A new one goes where it belongs, and nothing else has to know:
/// a drop from orbit before Landfall, the dead fleet's cannon before Perigee, and the last stand and the last duel after it.
pub const ACTS: [&[MissionKind]; 3] = [
    &[MissionKind::Landfall, MissionKind::Aftershock],
    &[MissionKind::Liftoff, MissionKind::Blowout, MissionKind::Flashover, MissionKind::Breakaway],
    &[MissionKind::Perigee, MissionKind::Rearguard],
];

/// All of them, one after the other.
pub fn order() -> impl Iterator<Item = MissionKind> {
    ACTS.into_iter().flatten().copied()
}

/// Where it stands among them.
pub fn number(kind: MissionKind) -> usize {
    order().position(|other| other == kind).expect("a test looks for all of them")
}

/// Which one stands there.
pub fn numbered(number: usize) -> MissionKind {
    order().nth(number).expect("no more than there are")
}

/// What there is to come back for in a mission that is won already.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Won,
    /// Within [`mission::par`].
    Fast,
    /// Without going on from the last goal.
    Unbeaten,
}

impl Mark {
    pub const ALL: [Self; 3] = [Self::Won, Self::Fast, Self::Unbeaten];
}

/// The best that was done in one mission. The marks don't have to be from the same time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Best {
    /// The highest level it was won on.
    pub level: Level,
    /// The fewest seconds that took.
    pub seconds: u32,
    pub unbeaten: bool,
}

impl Best {
    pub fn has(&self, mark: Mark, kind: MissionKind) -> bool {
        match mark {
            Mark::Won => true,
            Mark::Fast => self.seconds <= mission::par(kind),
            Mark::Unbeaten => self.unbeaten,
        }
    }

    fn and(self, other: Self) -> Self {
        let level = if other.level as u8 > self.level as u8 { other.level } else { self.level };
        Self { level, seconds: self.seconds.min(other.seconds), unbeaten: self.unbeaten || other.unbeaten }
    }
}

/// A mission was won, once for each time that happens. Whatever comes of that goes by this and not by the fight.
#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub struct MissionWon {
    pub kind: MissionKind,
    /// How it went this time.
    pub now: Best,
    /// Whether it was never won before.
    pub first: bool,
    /// The marks that it didn't have before.
    pub earned: Vec<Mark>,
}

#[derive(Resource, Default)]
pub struct Campaign {
    /// By [`MissionKind::name`]. Whatever else stands in the file stays there.
    kept: toml::Table,
    /// Where it is kept, if it is.
    file: Option<PathBuf>,
}

impl Campaign {
    fn kept_in(folder: &Path) -> Self {
        let file = folder.join(FILE);
        let read = match std::fs::read_to_string(&file) {
            Ok(text) => text.parse::<toml::Table>().map_err(|why| why.to_string()),
            Err(why) if why.kind() == ErrorKind::NotFound => Ok(default()),
            Err(why) => Err(why.to_string()),
        };
        match read {
            Ok(kept) => Self { kept, file: Some(file) },
            Err(why) => {
                // Whatever is in there is worth more than what comes now.
                warn!("{}: {why}. The campaign is not kept until it is mended or gone", file.display());
                Self::default()
            }
        }
    }

    /// One in which only this was ever won.
    #[cfg(test)]
    pub fn with(kind: MissionKind) -> Self {
        let mut campaign = Self::default();
        campaign.win(kind, Best { level: Level::Normal, seconds: 100, unbeaten: true });
        campaign
    }

    /// The best that was done in it, if it was ever won.
    pub fn best(&self, kind: MissionKind) -> Option<Best> {
        let table = self.kept.get(kind.name())?.as_table()?;
        Some(Best {
            level: table.get("level").and_then(|level| level.as_str()).and_then(Level::named).unwrap_or(Level::Easy),
            seconds: table.get("seconds").and_then(|time| time.as_integer()).and_then(|time| time.try_into().ok())?,
            unbeaten: table.get("unbeaten").and_then(|so| so.as_bool()).unwrap_or(false),
        })
    }

    /// The first that was never won, or none once all of them were.
    pub fn next(&self) -> Option<MissionKind> {
        order().find(|kind| self.best(*kind).is_none())
    }

    /// Adds this to what was done before, and says what is new.
    fn win(&mut self, kind: MissionKind, now: Best) -> MissionWon {
        let before = self.best(kind);
        let best = before.map_or(now, |before| before.and(now));
        let had = |mark: &Mark| before.is_some_and(|before| before.has(*mark, kind));
        let earned = Mark::ALL.into_iter().filter(|mark| best.has(*mark, kind) && !had(mark)).collect();
        let entry = self.kept.entry(kind.name()).or_insert_with(|| toml::Table::new().into());
        if !entry.is_table() {
            *entry = toml::Table::new().into();
        }
        if let Some(table) = entry.as_table_mut() {
            table.insert("level".into(), best.level.name().into());
            table.insert("seconds".into(), best.seconds.into());
            table.insert("unbeaten".into(), best.unbeaten.into());
        }
        self.save();
        MissionWon { kind, now, first: before.is_none(), earned }
    }

    fn save(&self) {
        let Some(file) = &self.file else { return };
        let folder = file.parent().expect("a file in a folder");
        // In one move, so that a game that is closed right then leaves the old one or the new one.
        let half = file.with_extension("new");
        let written = std::fs::create_dir_all(folder)
            .and_then(|()| std::fs::write(&half, self.kept.to_string()))
            .and_then(|()| std::fs::rename(&half, file));
        if let Err(why) = written {
            warn!("could not save {}: {why}", file.display());
        }
    }
}

pub fn plugin(app: &mut App) {
    let as_new = app.world().resource::<Options>().as_new();
    let campaign = if as_new { Campaign::default() } else { Campaign::kept_in(GARAGE.as_ref()) };
    app.insert_resource(campaign).add_message::<MissionWon>().add_systems(FixedUpdate, count.after(step));
}

/// Notices the tick in which a mission is won.
fn count(sim: Res<Sim>, mut campaign: ResMut<Campaign>, mut won: MessageWriter<MissionWon>, mut was: Local<bool>) {
    let mission = sim.world.mission.as_ref().filter(|mission| mission.outcome == Some(Outcome::Won));
    if let (Some(mission), false, Fight::Mission(kind)) = (mission, *was, sim.fight()) {
        let (again, lost) = sim.went_on();
        let seconds = (mission.ended + lost).div_ceil(TICKS_PER_SECOND as u32);
        won.write(campaign.win(kind, Best { level: mission.level, seconds, unbeaten: again == 0 }));
    }
    *was = mission.is_some();
}

#[cfg(test)]
mod tests {
    use super::*;

    const KIND: MissionKind = MissionKind::Landfall;

    fn best(level: Level, seconds: u32, unbeaten: bool) -> Best {
        Best { level, seconds, unbeaten }
    }

    #[test]
    fn every_mission_has_one_place_in_the_campaign() {
        assert_eq!(order().count(), MissionKind::ALL.len());
        assert!(MissionKind::ALL.into_iter().all(|kind| order().any(|other| other == kind)));
    }

    #[test]
    fn the_best_of_every_win_is_kept_and_only_what_is_new_is_earned() {
        let folder = std::env::temp_dir().join(format!("ferrum-volans-{}-campaign", std::process::id()));
        let mut campaign = Campaign::kept_in(&folder);
        assert_eq!((campaign.best(KIND), campaign.next()), (None, order().next()));

        let slow = mission::par(KIND) + 20;
        let won = campaign.win(KIND, best(Level::Normal, slow, false));
        assert!(won.first && won.earned == [Mark::Won]);
        assert_eq!(campaign.next(), order().nth(1));
        // Better at one thing, and worse at another.
        let won = campaign.win(KIND, best(Level::Easy, slow - 20, true));
        assert!(!won.first && won.earned == [Mark::Fast, Mark::Unbeaten]);
        assert_eq!(won.now.level, Level::Easy);
        assert!(campaign.win(KIND, best(Level::Hard, slow, false)).earned.is_empty());

        let mut read = Campaign::kept_in(&folder);
        assert_eq!(read.best(KIND), Some(best(Level::Hard, slow - 20, true)));
        // What somebody else keeps in there isn't lost with the next win.
        read.kept.insert("story".into(), "told".into());
        for kind in order() {
            read.win(kind, best(Level::Easy, 900, false));
        }
        let read = Campaign::kept_in(&folder);
        assert_eq!((read.next(), read.kept["story"].as_str()), (None, Some("told")));

        // What can't be read is left alone.
        std::fs::write(folder.join(FILE), "landfall = ").unwrap();
        Campaign::kept_in(&folder).win(KIND, best(Level::Easy, 900, false));
        assert_eq!(std::fs::read_to_string(folder.join(FILE)).unwrap(), "landfall = ");
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_win_is_told_once_and_going_on_from_a_goal_costs_the_mark_and_the_time() {
        let mut app = App::new();
        let sim = Sim::new(KIND.place(), Fight::Mission(KIND), default(), &[default(); 2]).at(Level::Normal);
        app.insert_resource(sim).init_resource::<Campaign>().add_message::<MissionWon>().add_systems(Update, count);
        let told = |app: &mut App| {
            app.update();
            app.world_mut().resource_mut::<Messages<MissionWon>>().drain().collect::<Vec<_>>()
        };
        assert!(told(&mut app).is_empty());
        let win = |app: &mut App, ended: u32| {
            let mission = &mut app.world_mut().resource_mut::<Sim>().world.mission;
            let mission = mission.as_mut().unwrap();
            (mission.outcome, mission.ended) = (Some(Outcome::Won), ended);
        };
        win(&mut app, 600);
        let won = told(&mut app);
        assert_eq!((won.len(), won[0].now), (1, best(Level::Normal, 10, true)));
        assert!(told(&mut app).is_empty(), "only once");

        // Once more, lost after 20 s and gone on with from 5 s.
        let mut sim = app.world_mut().resource_mut::<Sim>();
        sim.restart();
        sim.world.tick = 300;
        sim.keep();
        sim.world.tick = 1_200;
        sim.world.mission.as_mut().unwrap().outcome = Some(Outcome::Lost);
        assert!(sim.can_go_on());
        sim.go_on();
        assert!(told(&mut app).is_empty());
        win(&mut app, 600);
        assert_eq!(told(&mut app)[0].now, best(Level::Normal, 25, false));
        app.world_mut().resource_mut::<Sim>().restart();
        assert_eq!(app.world().resource::<Sim>().went_on(), (0, 0));
    }
}
