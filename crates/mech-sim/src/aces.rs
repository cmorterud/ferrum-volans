//! Named rivals: who is at the controls of a mech, and what happens when they are beaten. An ace isn't
//! destroyed. They get away on their engines, trailing smoke, and come back in another machine.
//!
//! How each of them fights is in `style`. What their mechs are made of is up to whoever puts them in a fight.

use crate::acts::Turn;
use crate::greatsword::Vow;
use crate::level::Level;
use crate::loadout::Loadout;
use crate::math::{Fp, Vec2Fp, Vec3Fp, angle_of, approach, fp_int, per_tick, turn_toward, yaw_of};
use crate::mech::Mech;
use crate::world::{Checksum, World};
use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ace {
    /// Comes straight at whoever it is, and through them, and has to turn round after that.
    Marrow,
    /// Goes round and round a long way off, always the same way, and gives ground to whoever comes close.
    Odile,
    /// Stays out of sight until everything is loaded, comes out, spends it all at once, and is gone again.
    Hush,
    /// Does whatever the other one did half a second ago.
    Anneke,
    /// Hardly ever lands, and has to when the tank is empty.
    Merrin,
    /// Walks up to whoever it is and never shoots first. Whatever comes, the shield throws back.
    Patience,
    /// Never hurries and never hides. Stands between whoever it is and the open, and stops dead to fire.
    Volans,
    /// Walks at whoever it is with folded arms and has only its fists, until half of its armor is gone. Then it draws.
    Penitent,
    /// Stands in the open, waits, and fires once. A wall between them is no help.
    Verdict,
    /// Comes on behind a shield that opens only for the gun behind it. It turns slowly, and never steps back.
    Vigil,
    /// Runs at you with a long knife in each hand, and the less is left of it the faster. Then it has to stand and cool.
    Cinder,
    /// Raises its standards, and a lane is marked out with you in it. Then it comes down that with its lance.
    Marshal,
}

impl Ace {
    pub const ALL: [Self; 12] = [
        Self::Marrow,
        Self::Odile,
        Self::Hush,
        Self::Anneke,
        Self::Merrin,
        Self::Patience,
        Self::Volans,
        Self::Penitent,
        Self::Verdict,
        Self::Vigil,
        Self::Cinder,
        Self::Marshal,
    ];

    /// How well this one plays in a mission of this level. Whoever rains fire from above or from afar makes a coast full of
    /// guns harder, and an ace is not meant to.
    pub fn in_a_mission(self, level: Level) -> Level {
        let from_afar = matches!(self, Self::Merrin | Self::Odile | Self::Volans | Self::Penitent | Self::Verdict | Self::Vigil);
        if from_afar && level == Level::Hard { Level::Normal } else { level }
    }

    /// What picks it, in a file or on the command line. What it is called on the screen is on its mech.
    pub const fn id(self) -> &'static str {
        match self {
            Self::Marrow => "marrow",
            Self::Odile => "odile",
            Self::Hush => "hush",
            Self::Anneke => "anneke",
            Self::Merrin => "merrin",
            Self::Patience => "patience",
            Self::Volans => "volans",
            Self::Penitent => "penitent",
            Self::Verdict => "verdict",
            Self::Vigil => "vigil",
            Self::Cinder => "cinder",
            Self::Marshal => "marshal",
        }
    }

    pub fn named(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|ace| ace.id() == id)
    }
}

/// An ace in a fight.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rival {
    pub ace: Ace,
    /// Which mech they have, by its place in [`World::mechs`].
    pub mech: usize,
    /// What they come in, one after another, and then from the first again.
    forms: Vec<Loadout>,
    /// How often they have been beaten, earlier fights included.
    pub beaten: u32,
    /// Ticks until they have finished arriving. Until then they hold their fire.
    pub arrives: u16,
    /// Ticks that they can still be seen getting away for.
    pub(crate) leaves: u16,
    /// What half of their armor was worth to them: see [`World::turn`].
    pub(crate) turn: Turn,
    /// They are still on the way, and come as soon as one of these mechs is next replaced after this tick.
    due: Option<(u32, Range<usize>)>,
    /// They come once, and whoever had the mech before has it again after them.
    before: Option<Loadout>,
    /// What only Penitent has: see [`World::vow`].
    pub(crate) vow: Vow,
}

impl Rival {
    /// Which of their mechs they are in, or are coming back in.
    pub fn form(&self) -> usize {
        self.beaten as usize % self.forms.len()
    }

    pub fn loadout(&self) -> Loadout {
        self.forms[self.form()]
    }

    pub(crate) fn is_here(&self) -> bool {
        self.due.is_none()
    }

    /// Everything they may come in here from now on.
    pub fn to_come(&self) -> impl Iterator<Item = usize> {
        let all = if self.due.is_some() || self.before.is_some() { 1 } else { self.forms.len() };
        (0..all).map(|next| (self.beaten as usize + next) % self.forms.len())
    }

    pub(crate) fn add_to(&self, sum: &mut Checksum) {
        let Self { ace, mech, forms, beaten, arrives, leaves, turn, due, before, vow } = self;
        for value in [*ace as i64, *mech as i64, i64::from(*beaten), i64::from(*arrives)] {
            sum.add(value);
        }
        forms.iter().chain(before).for_each(|form| sum.loadout(form));
        sum.add(i64::from(*leaves));
        if let Some((after, among)) = due {
            [i64::from(*after), among.start as i64, among.end as i64].into_iter().for_each(|value| sum.add(value));
        }
        if *ace == Ace::Penitent {
            sum.fp(vow.drawn());
        }
        match turn {
            Turn::Whole => {}
            Turn::Turns(left) => sum.add(i64::from(*left)),
            Turn::Turned => sum.add(-1),
        }
    }
}

/// Ticks that a beaten ace can be seen getting away, and until they are back.
pub(crate) const LEAVES: u16 = 210;
const RETURNS: u16 = 330;
/// They come down from this high, this fast, and take so long over it and what comes after.
const DROP: Fp = fp_int(150);
const FALLS: Fp = fp_int(80);
pub(crate) const ARRIVAL: u16 = 170;

impl World {
    /// Puts an ace at the controls of a mech, which becomes the next of `forms` that they haven't been beaten in.
    /// For before the first step.
    ///
    /// # Panics
    /// If there are no forms, or no such mech.
    pub fn cast(&mut self, mech: usize, ace: Ace, forms: &[Loadout], beaten: u32) {
        assert!(!forms.is_empty(), "an ace needs a mech");
        let forms = forms.to_vec();
        let rival = Rival {
            ace,
            mech,
            forms,
            beaten,
            arrives: ARRIVAL,
            leaves: 0,
            turn: Turn::Whole,
            due: None,
            before: None,
            vow: Vow::Sealed,
        };
        let Mech { position, aim_yaw, .. } = self.mechs[mech];
        self.mechs[mech] = Mech::with_loadout(position, aim_yaw, &self.tuning, rival.loadout());
        self.rivals.retain(|other| other.mech != mech);
        self.rivals.push(rival);
        self.drop_in(mech);
    }

    /// Lets an ace turn up in the middle of a fight: when one of these mechs is next replaced after so many ticks, they
    /// are the one who comes, in the next of `forms` that they haven't been beaten in. Once they are, they are gone.
    ///
    /// # Panics
    /// If there are no forms.
    pub fn expect(&mut self, among: Range<usize>, ace: Ace, forms: &[Loadout], beaten: u32, after: u32) {
        assert!(!forms.is_empty(), "an ace needs a mech");
        let (mech, forms) = (among.start, forms.to_vec());
        let due = Some((self.tick + after, among));
        self.rivals.push(Rival {
            ace,
            mech,
            forms,
            beaten,
            arrives: ARRIVAL,
            leaves: 0,
            turn: Turn::Whole,
            due,
            before: None,
            vow: Vow::Sealed,
        });
    }

    /// The ace who flies this mech, if one does.
    pub fn rival(&self, mech: usize) -> Option<&Rival> {
        self.aces().find(|rival| rival.mech == mech)
    }

    /// Merrin gets nothing back up there. Having to come down is what gives everybody else their turn.
    pub(crate) fn tire_who_never_lands(&mut self) {
        for index in 0..self.rigs.len() {
            if self.rival(index).is_some_and(|rival| rival.ace == Ace::Merrin) {
                self.rigs[index].body.regen_air = Fp::ZERO;
            }
        }
    }

    /// All who are there.
    pub fn aces(&self) -> impl Iterator<Item = &Rival> {
        self.rivals.iter().filter(|rival| rival.due.is_none())
    }

    /// And those who are still to come.
    pub fn expected(&self) -> impl Iterator<Item = &Rival> {
        self.rivals.iter().filter(|rival| rival.due.is_some())
    }

    /// Who comes when this mech is replaced now: an ace's next one, or whoever it is again. An ace who only came once is
    /// gone after that.
    pub(crate) fn replacement(&mut self, mech: usize) -> Option<(Loadout, bool)> {
        let now = self.tick;
        if let Some(at) = self.rivals.iter().position(|rival| rival.mech == mech && rival.due.is_none()) {
            (self.rivals[at].vow, self.rivals[at].turn) = (Vow::Sealed, Turn::Whole);
            let Some(before) = self.rivals[at].before else { return Some((self.rivals[at].loadout(), true)) };
            self.rivals.remove(at);
            return Some((before, false));
        }
        let comes = |rival: &&mut Rival| rival.due.as_ref().is_some_and(|(after, among)| *after <= now && among.contains(&mech));
        let rival = self.rivals.iter_mut().find(comes)?;
        (rival.due, rival.mech, rival.before) = (None, mech, Some(self.mechs[mech].loadout));
        Some((rival.loadout(), true))
    }

    /// Whether this mech is an ace's that has been beaten and is still to be seen getting away.
    pub fn is_leaving(&self, mech: usize) -> bool {
        self.rival(mech).is_some_and(|rival| rival.leaves > 0)
    }

    /// Whether there is a mech to be seen: one that is in the fight, or an ace's on the way out of it.
    pub fn is_there(&self, mech: usize) -> bool {
        self.mechs[mech].alive() || self.is_leaving(mech)
    }

    /// Counts a defeat of an ace, and says how long they stay away. Nothing if nobody known flies this mech.
    pub(crate) fn beat(&mut self, mech: usize) -> Option<u16> {
        let acts = self.comes_and_goes(mech);
        // The last one doesn't get away.
        let last = self.plunge().is_some();
        let rival = self.rivals.iter_mut().find(|rival| rival.mech == mech && rival.due.is_none())?;
        rival.beaten += 1;
        rival.leaves = if acts { rival.ace.leaves() } else { LEAVES };
        rival.arrives = ARRIVAL;
        (!last).then_some(RETURNS)
    }

    /// Has an ace leave the fight as if they were beaten, but without that. Anybody else is just gone.
    pub(crate) fn withdraw(&mut self, mech: usize) {
        if let Some(rival) = self.rivals.iter_mut().find(|rival| rival.mech == mech && rival.due.is_none()) {
            (rival.leaves, rival.arrives) = (LEAVES, ARRIVAL);
            self.mechs[mech].down_ticks = RETURNS;
        } else if self.mechs[mech].alive() {
            self.hurt(mech, mech, fp_int(30_000), Fp::ZERO, Vec2Fp::ZERO);
        }
    }

    /// Whoever was beaten goes up and away from the middle of the fight. Nothing is in their way: they are out of it.
    pub(crate) fn get_away(&mut self) {
        const AWAY: Fp = fp_int(190);
        const UP: Fp = fp_int(170);
        const THRUST: Fp = fp_int(130);
        for index in 0..self.rivals.len() {
            let acts = self.comes_and_goes(self.rivals[index].mech);
            let rival = &mut self.rivals[index];
            let mech = &mut self.mechs[rival.mech];
            if rival.due.is_some() {
                continue;
            }
            if mech.alive() {
                rival.arrives = rival.arrives.saturating_sub(1);
                continue;
            }
            if rival.leaves == 0 {
                (mech.velocity, mech.burn_ticks) = (Vec3Fp::ZERO, 0);
                continue;
            }
            rival.leaves -= 1;
            if acts {
                self.walk_off(index);
                continue;
            }
            // It falls back for a moment, and then the engines catch.
            if rival.leaves > LEAVES - 25 {
                continue;
            }
            let from_middle = mech.position.flat();
            let gap = self.mission.as_ref().and_then(|mission| mission.blaze.as_ref()).is_some_and(|blaze| blaze.torn > 0);
            // There is a way out of a burning ship, and it is the shortest.
            let from_middle = if gap { Vec2Fp::new(Fp::ONE, Fp::ZERO) } else { from_middle };
            let out = if from_middle == Vec2Fp::ZERO { Vec2Fp::new(Fp::ONE, Fp::ZERO) } else { from_middle.normalized() };
            let step = per_tick(THRUST);
            let flat = mech.velocity.flat().approach(out.scaled(AWAY), step);
            mech.velocity = Vec3Fp { y: approach(mech.velocity.y, UP, step), ..mech.velocity }.with_flat(flat);
            mech.position = mech.position + mech.velocity.per_tick();
            (mech.grounded, mech.burn_ticks, mech.charge) = (false, 30, Fp::ONE);
            mech.body_yaw = turn_toward(mech.body_yaw, yaw_of(out), 700);
            (mech.aim_yaw, mech.burn_yaw) = (mech.body_yaw, mech.body_yaw);
            mech.burn_pitch = angle_of(AWAY, UP) as i16;
        }
    }

    /// Lets a mech that stands at its start come down to it from above, if there is nothing over it, or in a rival's own way.
    pub(crate) fn drop_in(&mut self, mech: usize) {
        if !self.enter(mech) {
            self.fall_in(mech);
        }
    }

    pub(crate) fn fall_in(&mut self, mech: usize) {
        // Without gravity there is no falling, and through the gate of a garrison one walks.
        if self.arena.space.is_some() || self.drop().is_some() {
            return;
        }
        let at = self.mechs[mech].position;
        let high = at + Vec3Fp::up(DROP);
        if self.first_touch(high, at + Vec3Fp::up(Fp::ONE) - high).is_none() {
            let mech = &mut self.mechs[mech];
            (mech.position, mech.velocity, mech.grounded) = (high, Vec3Fp::up(-FALLS), false);
        }
    }
}
