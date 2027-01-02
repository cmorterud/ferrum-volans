//! How many fights the player has won, for the marks on their mech's arm. Kept in `garage/`, so a scripted run
//! neither has any nor adds to them.

use crate::Options;
use crate::design::{Designs, GARAGE};
use crate::editor::Editor;
use crate::kept;
use crate::menu::Menu;
use crate::sim::{Fight, Happened, PLAYER, Sim};
use bevy::prelude::*;
use mech_sim::{Ace, EventKind};
use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use web_time::{SystemTime, UNIX_EPOCH};

const FILE: &str = "record.toml";

#[derive(Resource, Default)]
pub struct Record {
    wins: u32,
    /// How often each ace has been beaten, by [`Ace::id`], which says what they come in the next time.
    aces: BTreeMap<String, u32>,
    /// Where it is kept, if it is.
    file: Option<PathBuf>,
}

impl Record {
    fn kept_in(folder: &Path) -> Self {
        let file = folder.join(FILE);
        match read(&file) {
            Ok((wins, aces)) => Self { wins, aces, file: Some(file) },
            Err(why) => {
                // Whatever is in there is worth more than a few new wins.
                warn!("{}: {why}. Wins are not kept until it is mended or gone", file.display());
                Self::default()
            }
        }
    }

    /// Every ace who was beaten at least once, and whose parts can be worn for it.
    pub fn trophies(&self) -> Vec<Ace> {
        Ace::ALL.into_iter().filter(|ace| self.beaten(*ace) > 0).collect()
    }

    pub fn beaten(&self, ace: Ace) -> u32 {
        self.aces.get(ace.id()).copied().unwrap_or(0)
    }

    /// Whoever turns up in a battle or a mission: each of them in turn.
    pub fn next(&self) -> Ace {
        let met = self.wins + self.aces.values().sum::<u32>();
        Ace::ALL[met as usize % Ace::ALL.len()]
    }

    /// Whether an ace turns up in the battle that begins now: about every other time, and nobody knows when.
    pub fn surprises(&self) -> bool {
        SystemTime::now().duration_since(UNIX_EPOCH).is_ok_and(|now| now.subsec_micros() % 2 == 0)
    }

    #[cfg(test)]
    pub fn of_wins_over(ace: Ace) -> Self {
        Self { aces: BTreeMap::from([(ace.id().into(), 1)]), ..default() }
    }

    fn win(&mut self) {
        // Without a file nothing is kept.
        self.wins += u32::from(self.file.is_some());
        self.save();
    }

    /// An ace got away once more. Whoever did it, they come back in something else. In a mission and a hunt they always
    /// come in the same mech, and what the fight says of how often they were beaten may be less than is known here.
    fn beat(&mut self, ace: Ace, beaten: u32) {
        self.aces.insert(ace.id().into(), beaten.max(self.beaten(ace) + 1));
        self.save();
    }

    fn save(&self) {
        let Some(file) = &self.file else { return };
        let mut table = toml::Table::from_iter([("wins".into(), self.wins.into())]);
        if !self.aces.is_empty() {
            let aces = self.aces.iter().map(|(ace, beaten)| (ace.clone(), (*beaten).into()));
            table.insert("beaten".into(), toml::Table::from_iter(aces).into());
        }
        let text = table.to_string();
        if let Err(why) = kept::write(file, &text) {
            warn!("could not save {}: {why}", file.display());
        }
    }
}

/// The wins, and how often each ace was beaten.
fn read(file: &Path) -> Result<(u32, BTreeMap<String, u32>), String> {
    let text = match kept::read(file) {
        Ok(text) => text,
        Err(why) if why.kind() == ErrorKind::NotFound => return Ok(default()),
        Err(why) => return Err(why.to_string()),
    };
    let table: toml::Table = text.parse().map_err(|why| format!("{why}"))?;
    let number = |value: &toml::Value| value.as_integer().and_then(|number| u32::try_from(number).ok());
    let wins = table.get("wins").and_then(number).ok_or("wins has to be a whole number")?;
    let aces = match table.get("beaten") {
        None => Some(BTreeMap::new()),
        Some(beaten) => beaten.as_table().and_then(|all| all.iter().map(|(ace, n)| Some((ace.clone(), number(n)?))).collect()),
    };
    Ok((wins, aces.ok_or("beaten has to have a whole number for each ace")?))
}

pub fn plugin(app: &mut App) {
    let options = app.world().resource::<Options>();
    let record = match (options.as_new(), options.hangar) {
        (false, _) => Record::kept_in(GARAGE.as_ref()),
        // A few to show what they look like.
        (true, true) => Record { wins: 23, ..default() },
        (true, false) => Record::default(),
    };
    app.insert_resource(record).add_systems(Update, (count, paint_on).chain());
}

/// In a duel it is a win to destroy the rival, and in a battle to be on the side that is left.
fn count(sim: Res<Sim>, mut happened: MessageReader<Happened>, mut record: ResMut<Record>, mut was_won: Local<bool>) {
    // Nobody wins the same fight twice.
    if sim.is_replay() {
        happened.clear();
        return;
    }
    for Happened(event) in happened.read() {
        let beaten = matches!(event.kind, EventKind::Destroyed { by: PLAYER } | EventKind::Withdrew { by: PLAYER })
            && event.mech != PLAYER;
        if let (EventKind::Withdrew { .. }, Some(rival)) = (event.kind, sim.world.rival(event.mech)) {
            // Where they always come in the same mech, that says nothing about how often they were beaten.
            let fixed = match sim.fight() {
                Fight::Mission(kind) => kind.form().is_some(),
                fight => fight.run().is_some(),
            };
            let beaten = if fixed { record.beaten(rival.ace) + 1 } else { rival.beaten };
            record.beat(rival.ace, beaten);
        }
        if beaten && matches!(sim.fight(), Fight::Duel | Fight::Hunt(_)) && sim.world.is_mech(event.mech) {
            record.win();
        }
    }
    let won = sim.world.battle.as_ref().is_some_and(|battle| battle.winner == Some(sim.world.side(PLAYER)));
    if won && !*was_won {
        record.win();
    }
    *was_won = won;
}

/// The marks are put on while nobody is looking: a mech is made anew for them, without its scars.
fn paint_on(record: Res<Record>, sim: Res<Sim>, menu: Res<Menu>, editor: Res<Editor>, mut designs: ResMut<Designs>) {
    let quiet = sim.world.tick < 5 || menu.is_open() || editor.is_open() || !sim.player().alive();
    if quiet && designs.wins != record.wins {
        designs.wins = record.wins;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mech_sim::Event;

    #[test]
    fn wins_are_counted_kept_and_painted_on_once_it_is_quiet() {
        let folder = std::env::temp_dir().join(format!("ferrum-volans-{}-record", std::process::id()));
        let mut sim = Sim::new(default(), Fight::Duel, default(), &[default(); 2]);
        sim.world.tick = 100;
        let mut app = App::new();
        app.insert_resource(sim)
            .insert_resource(Record::kept_in(&folder))
            .insert_resource(Designs::named(&[None, None]))
            .init_resource::<Menu>()
            .init_resource::<Editor>()
            .add_message::<Happened>()
            .add_systems(Update, (count, paint_on).chain());
        // It beats the rival, is beaten itself, and the rival runs into something.
        for (mech, by) in [(1, PLAYER), (PLAYER, 1), (1, 1), (1, PLAYER)] {
            app.world_mut().write_message(Happened(Event { mech, kind: EventKind::Destroyed { by } }));
        }
        app.update();
        let wins = |app: &App| (app.world().resource::<Record>().wins, app.world().resource::<Designs>().wins);
        assert_eq!(wins(&app), (2, 0));
        app.world_mut().resource_mut::<Sim>().world.tick = 0;
        app.update();
        assert_eq!(wins(&app), (2, 2));
        assert_eq!(Record::kept_in(&folder).wins, 2);

        // An ace who gets away is a win as well, and is remembered by name.
        let sim = Sim::new(default(), Fight::Duel, default(), &[default(); 2]).against(Some(Ace::Odile), 4);
        app.insert_resource(sim);
        app.world_mut().write_message(Happened(Event { mech: 1, kind: EventKind::Withdrew { by: PLAYER } }));
        app.update();
        let kept = Record::kept_in(&folder);
        assert_eq!((kept.wins, kept.beaten(Ace::Odile), kept.beaten(Ace::Marrow)), (3, 4, 0));

        // A hunt is always against the last of their mechs, and doesn't make them forget the rest.
        let hunt = Sim::new(mech_sim::Place::Glacier, Fight::Hunt(Ace::Odile), default(), &[default(); 2]);
        app.insert_resource(hunt.against(Some(Ace::Odile), 0));
        app.world_mut().write_message(Happened(Event { mech: 1, kind: EventKind::Withdrew { by: PLAYER } }));
        app.update();
        assert_eq!(Record::kept_in(&folder).beaten(Ace::Odile), 5);

        // What can't be read is left alone.
        std::fs::write(folder.join(FILE), "wins = \"many\"").unwrap();
        let mut record = Record::kept_in(&folder);
        record.win();
        assert_eq!((record.wins, std::fs::read_to_string(folder.join(FILE)).unwrap().as_str()), (0, "wins = \"many\""));
        std::fs::remove_dir_all(folder).unwrap();
    }
}
