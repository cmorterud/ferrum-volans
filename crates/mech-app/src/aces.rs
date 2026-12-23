//! The named rivals as the game shows them: what each is called and paints on their mechs, how a fight against
//! one begins and ends, and how often the player has beaten them. How they fight is in the simulation.

use crate::design::{Design, Designs};
use crate::editor::Editor;
use crate::menu::{self, Menu};
use crate::sim::Sim;
use bevy::prelude::*;
use mech_sim::{Ace, Loadout};
use std::sync::LazyLock;

/// What there is to say of an ace.
pub struct Billing {
    pub name: &'static str,
    /// How they fight, in as few words as fit on a plate in the menu.
    pub fights: &'static str,
    /// What is on the screen as they arrive.
    pub line: &'static str,
}

pub fn billing(ace: Ace) -> Billing {
    match ace {
        Ace::Marrow => Billing { name: "Marrow", fights: "Charges", line: "The shortest way is through you" },
        Ace::Odile => Billing { name: "Odile Tarn", fights: "Circles far off", line: "That is close enough" },
    }
}

/// What an ace comes in, one after another. They are files like any other design's.
pub fn mechs(ace: Ace) -> &'static [Design] {
    macro_rules! read {
        ($($file:literal)*) => {
            vec![$(Design::read(include_str!(concat!("../../../designs/aces/", $file, ".toml"))).expect($file)),*]
        };
    }
    static ALL: LazyLock<[Vec<Design>; Ace::ALL.len()]> = LazyLock::new(|| {
        Ace::ALL.map(|ace| match ace {
            Ace::Marrow => read!("marrow-1" "marrow-2" "marrow-3"),
            Ace::Odile => read!("odile-1" "odile-2" "odile-3"),
        })
    });
    &ALL[Ace::ALL.iter().position(|other| *other == ace).expect("all of them are in there")]
}

pub fn loadouts(ace: Ace) -> Vec<Loadout> {
    mechs(ace).iter().map(|design| design.loadout).collect()
}

pub fn plugin(app: &mut App) {
    app.add_systems(PostUpdate, dress);
}

/// Paints the rival's mech as the ace's. One that gets away does it in what it was beaten in, and the next is put
/// together once it is out of sight.
fn dress(sim: Res<Sim>, editor: Res<Editor>, menu: Res<Menu>, mut designs: ResMut<Designs>) {
    let mech = sim.fight().lead(1);
    let rival = sim.world.rival(mech).filter(|_| !menu::on_stage(menu, editor));
    if rival.is_some() && sim.world.is_leaving(mech) {
        return;
    }
    let wanted = rival.map(|rival| (rival.ace, rival.form()));
    if designs.guest != wanted {
        designs.guest = wanted;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_ace_has_mechs_of_their_own_with_their_name_on_them() {
        for ace in Ace::ALL {
            let billing = billing(ace);
            assert!(!billing.fights.is_empty() && !billing.line.is_empty());
            for (index, design) in mechs(ace).iter().enumerate() {
                assert_eq!(design.marks.name.as_deref(), Some(billing.name.to_uppercase().as_str()), "{}", design.name);
                assert!(design.marks.emblem == mechs(ace)[0].marks.emblem && design.marks.emblem.is_some());
                assert!(mechs(ace)[..index].iter().all(|other| other.loadout != design.loadout && other.name != design.name));
            }
        }
    }
}
