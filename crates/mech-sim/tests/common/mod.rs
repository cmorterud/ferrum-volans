//! What more than one of the tests needs.

use mech_sim::{Ace, Loadout, Slot};
use std::path::PathBuf;

/// A design from the files that the game reads, by its name there.
pub fn design(name: &str) -> Option<Loadout> {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../designs");
    let text = std::fs::read_to_string(folder.join(format!("{name}.toml"))).ok()?;
    let parts = text.split_once("[parts]").expect("it has parts").1;
    let mut made = Loadout::default();
    for line in parts.lines().skip(1).take_while(|line| !line.starts_with('[')).filter(|line| !line.is_empty()) {
        let (slot, item) = line.split_once(" = ").expect("a slot and what is in it");
        let slot = Slot::ALL.into_iter().find(|known| known.id() == slot).expect("a slot");
        made.set(slot, item.trim_matches('"')).unwrap_or_else(|why| panic!("{item}: {why:?}"));
    }
    Some(made)
}

/// What an ace flies.
pub fn forms(ace: Ace) -> Vec<Loadout> {
    (1..).map_while(|number: u32| design(&format!("aces/{}-{number}", ace.id()))).collect()
}
