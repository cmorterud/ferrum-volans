//! What a mech is made of: one item in each slot, and what they add up to.
//!
//! An item changes some of the numbers in [`Tuning`] and has a weight. A heavier mech speeds up, turns
//! and stops slower, and hits shove it less. Every combination works. The items are in [`crate::parts`].
//!
//! Only what changes how a mech plays is here. Paint and pieces for show belong to the app, so they
//! can't reach the simulation.

use crate::combat::Weapon;
use crate::math::{Fp, fp_int, mul};
use crate::mech::Buttons;
use crate::parts::{DEFAULT, ITEMS};
use crate::tuning::{Param, Tuning, param};

/// Where an item goes on a mech.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Slot {
    Head,
    Torso,
    Arms,
    /// With the hips.
    Legs,
    Engines,
    // The weapons, in the order they fire within a tick.
    RightHand,
    Shoulders,
    LeftHand,
    // Two small things that go anywhere.
    Fitting1,
    Fitting2,
    /// What it can do once or twice in a fight.
    Core,
}

pub const SLOTS: usize = 11;
/// How many of the slots hold a weapon.
pub const MOUNTS: usize = 3;
/// Where the guns in a torso come after those: in [`Rig::weapons`], and as the mount of what they fire.
pub const CHEST: usize = MOUNTS;

/// What kind of slot an item is made for. Either hand takes any hand weapon, and one for both hands
/// takes up the two of them.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Fits {
    Head,
    Torso,
    Arms,
    Legs,
    Engines,
    Hand,
    BothHands,
    Shoulders,
    Fitting,
    Core,
    /// An empty place: a fitting or a core that isn't there.
    Nothing,
}

impl Slot {
    pub const ALL: [Self; SLOTS] = [
        Self::Head,
        Self::Torso,
        Self::Arms,
        Self::Legs,
        Self::Engines,
        Self::RightHand,
        Self::Shoulders,
        Self::LeftHand,
        Self::Fitting1,
        Self::Fitting2,
        Self::Core,
    ];
    pub const MOUNTS: [Self; MOUNTS] = [Self::RightHand, Self::Shoulders, Self::LeftHand];
    pub const FITTINGS: [Self; 2] = [Self::Fitting1, Self::Fitting2];

    /// Its name in a saved design.
    pub const fn id(self) -> &'static str {
        match self {
            Self::Head => "head",
            Self::Torso => "torso",
            Self::Arms => "arms",
            Self::Legs => "legs",
            Self::Engines => "engines",
            Self::RightHand => "right_hand",
            Self::Shoulders => "shoulders",
            Self::LeftHand => "left_hand",
            Self::Fitting1 => "fitting_1",
            Self::Fitting2 => "fitting_2",
            Self::Core => "core",
        }
    }

    pub const fn takes(self, fits: Fits) -> bool {
        match self {
            Self::Head => matches!(fits, Fits::Head),
            Self::Torso => matches!(fits, Fits::Torso),
            Self::Arms => matches!(fits, Fits::Arms),
            Self::Legs => matches!(fits, Fits::Legs),
            Self::Engines => matches!(fits, Fits::Engines),
            Self::RightHand | Self::LeftHand => matches!(fits, Fits::Hand | Fits::BothHands),
            Self::Shoulders => matches!(fits, Fits::Shoulders),
            Self::Fitting1 | Self::Fitting2 => matches!(fits, Fits::Fitting | Fits::Nothing),
            Self::Core => matches!(fits, Fits::Core | Fits::Nothing),
        }
    }

    pub const fn other_hand(self) -> Option<Self> {
        match self {
            Self::RightHand => Some(Self::LeftHand),
            Self::LeftHand => Some(Self::RightHand),
            _ => None,
        }
    }

    /// Everything that a mech somebody builds or has saved could have here. The hangar leaves out what is [`Item::put_away`].
    pub fn choices(self) -> impl Iterator<Item = &'static Item> {
        ITEMS.iter().filter(move |item| self.takes(item.fits) && !item.ready_made)
    }

    /// Its place among the weapons, in [`crate::Mech::weapons`] and [`Rig::weapons`].
    ///
    /// # Panics
    /// If it doesn't hold a weapon.
    pub fn mount(self) -> usize {
        Self::MOUNTS.iter().position(|mount| *mount == self).expect("a slot for a weapon")
    }

    /// The button that fires it.
    pub fn button(self) -> Buttons {
        [Buttons::RIGHT_HAND, Buttons::SHOULDERS, Buttons::LEFT_HAND][self.mount()]
    }
}

/// A part or a weapon.
#[derive(Debug)]
pub struct Item {
    /// Its name in a saved design, which never changes.
    pub id: &'static str,
    /// Its name on the screen.
    pub name: &'static str,
    pub about: &'static str,
    pub fits: Fits,
    /// How it fires, if it is a weapon.
    pub fires: Option<Weapon>,
    /// How it fires on the left hand's trigger, if it takes both hands.
    pub also_fires: Option<Weapon>,
    /// Tons.
    pub weight: i32,
    /// What it changes. A weapon's changes are its own, and a part's are the whole mech's, weapons included.
    pub changes: &'static [Change],
    /// What makes a rotary cannon into the guns inside this torso, if it has some behind its gates.
    pub chest: Option<&'static [Change]>,
    /// Belongs to one of the ready-made mechs and comes with it. Nobody can pick it for a mech of their own.
    pub ready_made: bool,
    /// Too much like another one for the hangar to offer it. It works like any other, and whoever wears it keeps it.
    pub put_away: bool,
}

/// One number that an item changes.
#[derive(Debug)]
pub struct Change {
    pub param: &'static Param,
    pub by: By,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum By {
    Times(Fp),
    /// For what is counted: missiles, waves, orbs.
    Plus(Fp),
}

impl Change {
    fn apply(&self, tuning: &mut Tuning) {
        let value = self.param.get(tuning);
        let changed = match self.by {
            By::Times(factor) => mul(value, factor),
            By::Plus(more) => value + more,
        };
        self.param.set(tuning, changed);
    }
}

/// Why an item can't go in a slot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Misfit {
    NoSuchItem,
    WrongSlot,
}

/// One item in each slot.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Loadout {
    /// Places in [`ITEMS`], by [`Slot`].
    items: [u8; SLOTS],
}

impl Default for Loadout {
    fn default() -> Self {
        let place = |id| ITEMS.iter().position(|item| item.id == id).expect("a default is one of the items");
        Self { items: DEFAULT.map(|id| place(id) as u8) }
    }
}

impl Loadout {
    pub fn get(&self, slot: Slot) -> &'static Item {
        &ITEMS[usize::from(self.items[slot as usize])]
    }

    /// Whether one weapon takes up both hands.
    pub fn two_handed(&self) -> bool {
        self.get(Slot::RightHand).fits == Fits::BothHands
    }

    /// Whether that weapon is held in both hands at once. Some are a pair: a gun in the right hand, and a shield or
    /// another gun in the left one.
    pub fn held_in_both(&self) -> bool {
        let pair = [Slot::RightHand, Slot::LeftHand].map(|hand| self.weapon(hand));
        self.two_handed() && !matches!(pair, [_, Weapon::Guard] | [Weapon::Twin, Weapon::Twin])
    }

    /// Puts the item with this id in a slot, or says why it can't go there and changes nothing.
    /// A weapon for both hands goes in both, and leaves both: the other hand then gets back what
    /// the default mech holds there. A fitting is only there once: it leaves the other place it was in.
    pub fn set(&mut self, slot: Slot, id: &str) -> Result<(), Misfit> {
        let place = ITEMS.iter().position(|item| item.id == id).ok_or(Misfit::NoSuchItem)?;
        if !slot.takes(ITEMS[place].fits) {
            return Err(Misfit::WrongSlot);
        }
        if let Some(other) = slot.other_hand() {
            if ITEMS[place].fits == Fits::BothHands {
                self.items[other as usize] = place as u8;
            } else if self.two_handed() {
                self.items[other as usize] = Self::default().items[other as usize];
            }
        }
        if Slot::FITTINGS.contains(&slot) {
            let empty = Self::default().items[slot as usize];
            for other in Slot::FITTINGS {
                if other != slot && self.items[other as usize] == place as u8 {
                    self.items[other as usize] = empty;
                }
            }
        }
        self.items[slot as usize] = place as u8;
        Ok(())
    }

    /// A number for what is in each slot, for sending it to another copy of this very build. A saved design has names.
    pub fn code(&self) -> [u8; SLOTS] {
        self.items
    }

    /// What such numbers stand for, wherever they come from. Nothing if there is no such mech.
    pub fn from_code(code: [u8; SLOTS]) -> Option<Self> {
        let mut made = Self::default();
        for slot in Slot::ALL {
            made.set(slot, ITEMS.get(usize::from(code[slot as usize]))?.id).ok()?;
        }
        // One hand can't hold half of what takes both, nor can a fitting be there twice.
        (made.items == code).then_some(made)
    }

    /// How the weapon in this slot fires.
    ///
    /// # Panics
    /// If it isn't a slot for a weapon.
    pub fn weapon(&self, slot: Slot) -> Weapon {
        let item = self.get(slot);
        let fires = if slot == Slot::LeftHand { item.also_fires.or(item.fires) } else { item.fires };
        fires.expect("a slot for a weapon")
    }

    /// Whether it is one of the ready-made mechs, which are what they are.
    pub fn is_ready_made(&self) -> bool {
        self.get(Slot::Torso).ready_made
    }

    /// Whether there are guns in its torso.
    pub fn has_chest_guns(&self) -> bool {
        self.get(Slot::Torso).chest.is_some()
    }

    /// Whether one of its parts moves with what it does. See [`crate::Moving`].
    pub fn moves(&self) -> bool {
        Slot::ALL.iter().any(|slot| self.get(*slot).changes.iter().any(|change| change.param.group == "moving"))
    }

    /// Whether it only ever hangs over the ground, and has no feet to stand on. It is no faster or slower for it.
    pub fn floats(&self) -> bool {
        self.get(Slot::Legs).id == "pendant"
    }

    /// Tons, all together.
    pub fn weight(&self) -> i32 {
        // What both hands hold is one thing.
        let held_twice = if self.two_handed() { self.get(Slot::LeftHand).weight } else { 0 };
        Slot::ALL.iter().map(|slot| self.get(*slot).weight).sum::<i32>() - held_twice
    }

    /// What it all adds up to, starting from the game's own numbers.
    pub fn rig(&self, game: &Tuning) -> Rig {
        self.rig_without(game, 0)
    }

    /// The same once it has lost this many tons.
    pub(crate) fn rig_without(&self, game: &Tuning, lost: i32) -> Rig {
        let mut body = *game;
        let parts = Slot::ALL.iter().map(|slot| self.get(*slot)).filter(|item| matches!(item.fires, None | Some(Weapon::Bare)));
        for change in parts.flat_map(|part| part.changes) {
            change.apply(&mut body);
        }
        let weight = fp_int((self.weight() - lost).max(1));
        let lightness = REFERENCE_WEIGHT / weight;
        // The default mech is left exactly as it is, to the last bit.
        if lightness != Fp::ONE {
            for &(param, share) in SLOWED_BY_WEIGHT {
                let slowed = mul(param.get(&body), Fp::ONE + mul(lightness - Fp::ONE, share));
                param.set(&mut body, slowed);
            }
            for param in [&param::space_accel, &param::space_brake] {
                let slowed = mul(param.get(&body), Fp::ONE + mul(lightness - Fp::ONE, body.space_weight));
                param.set(&mut body, slowed);
            }
            for param in DRAWN_OUT_BY_WEIGHT {
                let longer = mul(param.get(&body), weight / REFERENCE_WEIGHT);
                param.set(&mut body, longer);
            }
        }
        let with = |changes: &[Change]| {
            let mut weapon = body;
            changes.iter().for_each(|change| change.apply(&mut weapon));
            weapon
        };
        let [right, shoulders, left] = Slot::MOUNTS.map(|slot| with(self.get(slot).changes));
        let weapons = [right, shoulders, left, with(self.get(Slot::Torso).chest.unwrap_or_default())];
        Rig { body, weapons, weight, lightness }
    }
}

/// A mech's own numbers: what its loadout makes of the game's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rig {
    /// How it moves and what it can take.
    pub body: Tuning,
    /// The same with one weapon's changes on top, by [`Slot::mount`]. Only what belongs to how that
    /// weapon fires means anything here. At [`CHEST`] are the guns in its torso.
    pub weapons: [Tuning; MOUNTS + 1],
    /// Tons.
    pub weight: Fp,
    /// 1 for the default mech, and more for a lighter one. How far a hit shoves it.
    pub lightness: Fp,
}

/// What the default mech weighs, in tons.
pub const REFERENCE_WEIGHT: Fp = fp_int(100);

/// What more weight takes away from, and how much of the difference it takes: at 1, twice the
/// weight halves it. Engines push as hard whatever they push, so how fast it gets to a speed takes all of
/// it, and the speed itself only some.
const SLOWED_BY_WEIGHT: &[(&Param, Fp)] = &[
    (&param::walk_accel, Fp::ONE),
    (&param::boost_accel, Fp::ONE),
    (&param::air_accel, Fp::ONE),
    (&param::ground_brake, Fp::ONE),
    (&param::air_brake, Fp::ONE),
    (&param::quick_brake, Fp::ONE),
    (&param::burn_brace_brake, Fp::ONE),
    (&param::burn_accel, Fp::ONE),
    (&param::burn_coast_brake, Fp::ONE),
    (&param::climb_accel, Fp::ONE),
    (&param::hover_accel, Fp::ONE),
    (&param::cannon_recoil, Fp::ONE),
    (&param::rotary_recoil, Fp::ONE),
    (&param::shell_recoil, Fp::ONE),
    (&param::beam_recoil, Fp::ONE),
    (&param::scatter_recoil, Fp::ONE),
    (&param::cluster_recoil, Fp::ONE),
    (&param::rail_recoil, Fp::ONE),
    (&param::ward_recoil, Fp::ONE),
    (&param::dash_reverse, Fp::ONE),
    (&param::walk_speed, Fp::lit("0.5")),
    (&param::boost_speed, Fp::lit("0.5")),
    (&param::quick_speed, Fp::lit("0.5")),
    (&param::dash_speed, Fp::lit("0.5")),
    (&param::dash_turn, Fp::lit("0.5")),
    (&param::burn_speed, Fp::lit("0.5")),
    (&param::burn_turn, Fp::lit("0.5")),
    (&param::jump_speed, Fp::lit("0.5")),
    (&param::climb_speed, Fp::lit("0.5")),
    (&param::turn_speed, Fp::lit("0.5")),
];

/// What takes longer the more it weighs.
const DRAWN_OUT_BY_WEIGHT: &[&Param] = &[&param::boost_spool, &param::landing_time];
