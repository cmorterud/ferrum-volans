//! How many fights the player has won, for the marks on their mech's arm. Kept in `garage/`, so a scripted run
//! neither has any nor adds to them.

use crate::Options;
use crate::design::{Designs, GARAGE};
use crate::editor::Editor;
use crate::menu::Menu;
use crate::sim::{Fight, Happened, PLAYER, Sim};
use bevy::prelude::*;
use mech_sim::EventKind;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

const FILE: &str = "record.toml";

#[derive(Resource, Default)]
struct Record {
    wins: u32,
    /// Where it is kept, if it is.
    file: Option<PathBuf>,
}

impl Record {
    fn kept_in(folder: &Path) -> Self {
        let file = folder.join(FILE);
        match read(&file) {
            Ok(wins) => Self { wins, file: Some(file) },
            Err(why) => {
                // Whatever is in there is worth more than a few new wins.
                warn!("{}: {why}. Wins are not kept until it is mended or gone", file.display());
                Self::default()
            }
        }
    }

    fn win(&mut self) {
        let Some(file) = &self.file else { return };
        self.wins += 1;
        let text = toml::Table::from_iter([("wins".into(), toml::Value::from(self.wins))]).to_string();
        let folder = file.parent().expect("a file in a folder");
        if let Err(why) = std::fs::create_dir_all(folder).and_then(|()| std::fs::write(file, text)) {
            warn!("could not save {}: {why}", file.display());
        }
    }
}

fn read(file: &Path) -> Result<u32, String> {
    let text = match std::fs::read_to_string(file) {
        Ok(text) => text,
        Err(why) if why.kind() == ErrorKind::NotFound => return Ok(0),
        Err(why) => return Err(why.to_string()),
    };
    let table: toml::Table = text.parse().map_err(|why| format!("{why}"))?;
    let wins = table.get("wins").and_then(toml::Value::as_integer);
    wins.and_then(|wins| u32::try_from(wins).ok()).ok_or("wins has to be a whole number".into())
}

pub fn plugin(app: &mut App) {
    let options = app.world().resource::<Options>();
    let record = match (options.as_new(), options.hangar) {
        (false, _) => Record::kept_in(GARAGE.as_ref()),
        // A few to show what they look like.
        (true, true) => Record { wins: 23, file: None },
        (true, false) => Record::default(),
    };
    app.insert_resource(record).add_systems(Update, (count, paint_on).chain());
}

/// In a duel it is a win to destroy the rival, and in a battle to be on the side that is left.
fn count(sim: Res<Sim>, mut happened: MessageReader<Happened>, mut record: ResMut<Record>, mut was_won: Local<bool>) {
    for Happened(event) in happened.read() {
        let beaten = matches!(event.kind, EventKind::Destroyed { by: PLAYER }) && event.mech != PLAYER;
        if beaten && sim.fight() == Fight::Duel && sim.world.is_mech(event.mech) {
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

        // What can't be read is left alone.
        std::fs::write(folder.join(FILE), "wins = \"many\"").unwrap();
        let mut record = Record::kept_in(&folder);
        record.win();
        assert_eq!((record.wins, std::fs::read_to_string(folder.join(FILE)).unwrap().as_str()), (0, "wins = \"many\""));
        std::fs::remove_dir_all(folder).unwrap();
    }
}
