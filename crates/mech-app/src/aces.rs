//! The named rivals as the game shows them: what each is called and paints on their mechs, how a fight against
//! one begins and ends, and how often the player has beaten them. How they fight is in the simulation.

use crate::design::{Design, Designs};
use crate::editor::Editor;
use crate::menu::{self, Menu};
use crate::sim::{Role, Sim};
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
        Ace::Hush => Billing { name: "Hush", fights: "Hides and strikes", line: "You heard nothing" },
        Ace::Anneke => Billing { name: "Anneke Twice", fights: "Does as you do", line: "After you" },
        Ace::Merrin => Billing { name: "Merrin Gale", fights: "Hardly lands", line: "Look up" },
        Ace::Patience => Billing { name: "Old Patience", fights: "Never shoots first", line: "Whenever you are ready" },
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
            Ace::Hush => read!("hush-1" "hush-2" "hush-3"),
            Ace::Anneke => read!("anneke-1" "anneke-2" "anneke-3"),
            Ace::Merrin => read!("merrin-1" "merrin-2" "merrin-3"),
            Ace::Patience => read!("patience-1" "patience-2" "patience-3"),
        })
    });
    &ALL[Ace::ALL.iter().position(|other| *other == ace).expect("all of them are in there")]
}

/// Whether this one of their mechs is made of the same parts as the player's, whatever those are.
fn copies(ace: Ace, form: usize) -> bool {
    ace == Ace::Anneke && form == 0
}

/// What they are made of, against somebody in this.
pub fn loadouts(ace: Ace, player: Loadout) -> Vec<Loadout> {
    let made = mechs(ace).iter().enumerate();
    made.map(|(form, design)| if copies(ace, form) { player } else { design.loadout }).collect()
}

/// An ace who is there, and which of their mechs they have.
pub struct Guest {
    ace: Ace,
    pub role: Role,
    form: usize,
    /// That mech, if it was made after the player's.
    copy: Option<Design>,
}

impl Guest {
    fn new(ace: Ace, form: usize, role: Role, loadout: Loadout) -> Self {
        let copy = copies(ace, form).then(|| Design { loadout, ..mechs(ace)[form].clone() });
        Self { ace, role, form, copy }
    }

    pub fn design(&self) -> &Design {
        self.copy.as_ref().unwrap_or(&mechs(self.ace)[self.form])
    }
}

/// Who may come into the middle of this fight, in each of the mechs they may still have.
pub fn to_come(sim: &Sim) -> impl Iterator<Item = Guest> {
    let coming = sim.to_come().into_iter().flat_map(|(ace, forms)| forms.into_iter().map(move |form| (ace, form)));
    // They are always on the other side, and that is all that their role says about how they look.
    coming.map(|(ace, form)| Guest::new(ace, form, Role { side: 1, place: 0 }, loadouts(ace, sim.player().loadout)[form]))
}

pub fn plugin(app: &mut App) {
    app.add_systems(PostUpdate, dress);
}

/// Paints the rival's mech as the ace's. One that gets away does it in what it was beaten in, and the next is put
/// together once it is out of sight.
fn dress(sim: Res<Sim>, editor: Res<Editor>, menu: Res<Menu>, mut designs: ResMut<Designs>) {
    let rival = sim.ace().filter(|_| !menu::on_stage(menu, editor));
    if rival.is_some_and(|rival| sim.world.is_leaving(rival.mech)) {
        return;
    }
    let wanted = rival.map(|rival| (rival.ace, rival.form(), sim.fight().role(rival.mech), sim.world.mechs[rival.mech].loadout));
    let there = designs.guest.as_ref().map(|guest| (guest.ace, guest.form, guest.role, guest.design().loadout));
    if there != wanted {
        designs.guest = wanted.map(|(ace, form, role, loadout)| Guest::new(ace, form, role, loadout));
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
    #[test]
    fn only_the_first_mech_of_one_of_them_is_made_of_what_the_player_has() {
        let player = Design::find("undertow").unwrap().loadout;
        for ace in Ace::ALL {
            let own: Vec<_> = mechs(ace).iter().map(|design| design.loadout).collect();
            let made = loadouts(ace, player);
            assert_eq!(made[1..], own[1..]);
            assert_eq!(made[0], if ace == Ace::Anneke { player } else { own[0] });
        }
        let role = Role { side: 1, place: 0 };
        let guest = Guest::new(Ace::Anneke, 0, role, player);
        assert!(guest.design().loadout == player && guest.design().marks == mechs(Ace::Anneke)[0].marks);
        assert_eq!(Guest::new(Ace::Anneke, 1, role, player).design().loadout, mechs(Ace::Anneke)[1].loadout);
    }
}
