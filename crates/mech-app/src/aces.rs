//! The named rivals as the game shows them: what each is called and paints on their mechs, how a fight against
//! one begins and ends, and how often the player has beaten them. How they fight is in the simulation.

use crate::design::{Design, Designs};
use crate::editor::Editor;
use crate::menu::{self, Menu};
use crate::sim::{Role, Sim};
use bevy::prelude::*;
use mech_sim::{Ace, Loadout, Slot};
use std::sync::LazyLock;

/// What there is to say of an ace.
pub struct Billing {
    pub name: &'static str,
    /// How they fight, in as few words as fit on a plate in the menu.
    pub fights: &'static str,
    /// What is on the screen as they arrive.
    pub line: &'static str,
    /// As half of their armor is gone.
    pub turns: &'static str,
    /// And as they get away.
    pub leaves: &'static str,
}

/// What somebody who is hunted says as it begins, and when something doesn't go as anybody thought it would: they are found
/// before they have struck, or get up again.
pub fn hunted(ace: Ace) -> [&'static str; 2] {
    match ace {
        Ace::Hush => ["Come to the light", "Who showed you"],
        Ace::Patience => ["I had time to think about it", "No hurry. Once more"],
        Ace::Merrin => ["You climbed all this way", "I do not fall. I never have"],
        Ace::Penitent => ["Nobody has to watch this time", "Not yet. I am not done"],
        Ace::Verdict => ["Nobody told me to stop", "Overruled. Once more"],
        Ace::Vigil => ["Are you my relief", "My watch is not over"],
        Ace::Cinder => ["Did they send you to fetch me", "Still warm. Come closer"],
        // Nobody looks for those.
        _ => [billing(ace).line, billing(ace).turns],
    }
}

pub fn billing(ace: Ace) -> Billing {
    let [name, fights, line, turns, leaves] = match ace {
        Ace::Marrow => ["Marrow", "Charges", "The shortest way is through you", "Now I am awake", "Next time I will not brake"],
        Ace::Odile => ["Odile Tarn", "Circles far off", "That is close enough", "Closer, then", "Keep your distance"],
        Ace::Hush => ["Hush", "Hides and strikes", "You heard nothing", "Now you hear me", "There was nobody here"],
        Ace::Anneke => ["Anneke Twice", "Does as you do", "After you", "Twice, then", "I will remember that one"],
        Ace::Merrin => ["Merrin Gale", "Hardly lands", "Look up", "Fine. I am coming down", "Mind the thunder"],
        Ace::Patience => [
            "Old Patience",
            "Never shoots first",
            "Whenever you are ready",
            "I have waited long enough",
            "That will do for today",
        ],
        Ace::Volans => ["Volans", "Holds court", "You may approach", "Then I will come to you", "The audience is over"],
        Ace::Penitent => ["Penitent", "Keeps a vow", "Do not make me draw it", "You made me draw it", "I will bury it again"],
        Ace::Verdict => {
            ["Verdict", "Waits, and fires once", "Every shot has to be deserved", "Then you deserve two", "Nothing further"]
        }
        Ace::Vigil => {
            ["Vigil", "Never steps back", "This is as far as you go", "Not one step", "Somebody else has the next watch"]
        }
        Ace::Marshal => ["Marshal", "Has given the order", "Fall in", "Close the ranks", "In good order, then"],
        Ace::Cinder => {
            ["Cinder", "Was not meant to come back", "Stand closer. It's warm", "Less to carry", "Still not. Nobody told me how"]
        }
    };
    Billing { name, fights, line, turns, leaves }
}

/// What is on the screen as they arrive on the player's side.
pub fn for_us(ace: Ace) -> &'static str {
    match ace {
        Ace::Marrow => "The shortest way is through them",
        _ => billing(ace).line,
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
            Ace::Volans => read!("volans-1" "volans-2" "volans-3"),
            Ace::Penitent => read!("penitent-1" "penitent-2" "penitent-3"),
            Ace::Verdict => read!("verdict-1" "verdict-2" "verdict-3"),
            Ace::Vigil => read!("vigil-1" "vigil-2" "vigil-3"),
            Ace::Cinder => read!("cinder-1" "cinder-2" "cinder-3"),
            Ace::Marshal => read!("marshal-1" "marshal-2" "marshal-3"),
        })
    });
    &ALL[Ace::ALL.iter().position(|other| *other == ace).expect("all of them are in there")]
}

/// The parts that are theirs alone until somebody has beaten them, by their ids. After that anybody can wear them.
pub const fn spoils(ace: Ace) -> &'static [&'static str] {
    match ace {
        Ace::Volans => &["diadem", "corselet", "openhand", "procession", "regalia", "entourage", "vestment"],
        Ace::Penitent => &["cowl", "sackcloth", "penance", "pilgrim", "censer", "vow", "litany"],
        Ace::Verdict => &["blackcap", "tribunal", "bailiff", "gown", "adjournment", "foregone", "mantle"],
        Ace::Vigil => &["sallet", "gatehouse", "wardens", "footings", "curfew", "lychgate", "vespers"],
        Ace::Cinder => &["cresset", "athanor", "brands", "ashwalk", "flue", "misericords", "brazier"],
        Ace::Marshal => &["armet", "tabard", "epaulets", "parade", "cortege", "precedence", "ensigns"],
        // They wear what is in every hangar.
        Ace::Marrow | Ace::Odile | Ace::Hush | Ace::Anneke | Ace::Merrin | Ace::Patience => &[],
    }
}

/// Whose spoils something of this is, if any is.
pub fn owner(loadout: &Loadout) -> Option<Ace> {
    Slot::ALL.into_iter().find_map(|slot| owner_of(loadout.get(slot).id))
}

/// The same for one item.
pub fn owner_of(item: &str) -> Option<Ace> {
    Ace::ALL.into_iter().find(|ace| spoils(*ace).contains(&item))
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
            assert!([billing.fights, billing.line, billing.turns, billing.leaves].iter().all(|line| !line.is_empty()));
            for (index, design) in mechs(ace).iter().enumerate() {
                assert_eq!(design.marks.name.as_deref(), Some(billing.name.to_uppercase().as_str()), "{}", design.name);
                assert!(design.marks.emblem == mechs(ace)[0].marks.emblem && design.marks.emblem.is_some());
                assert!(mechs(ace)[..index].iter().all(|other| other.loadout != design.loadout && other.name != design.name));
            }
        }
    }
    #[test]
    fn what_can_be_won_is_all_there_and_all_of_it_is_worn_by_whoever_has_it() {
        for ace in Ace::ALL {
            for id in spoils(ace) {
                assert!(Slot::ALL.iter().any(|slot| slot.choices().any(|item| item.id == *id)), "{id}");
                assert!(mechs(ace).iter().all(|design| Slot::ALL.iter().any(|slot| design.loadout.get(*slot).id == *id)), "{id}");
                assert_eq!(owner_of(id), Some(ace));
            }
        }
        assert_eq!((owner(&mechs(Ace::Volans)[0].loadout), owner(&Loadout::default())), (Some(Ace::Volans), None));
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
