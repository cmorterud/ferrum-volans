//! A hunt: one rival, looked up at a place of their own once they have stood down. See [`World::hunt`].
//!
//! Hush has to be found. Somewhere on the ice a lamp burns, and a line runs from it to whoever hung it up. Walk up to the
//! lamp and it goes out, and then Hush strikes. Follow the line, hit Hush first, and there is nothing in their hands
//! for a while. After the third lamp they fight like anybody.
//!
//! Everybody else has made up their mind to lose only once. The first time that nothing is left of their armor they get up
//! again, and nothing hurts them until they stand.

use crate::aces::Ace;
use crate::acts::Turn;
use crate::arena::Place;
use crate::math::{Fp, Vec2Fp, Vec3Fp, fp_int, mul, yaw_of};
use crate::world::{Checksum, EventKind, World};

/// Where the lamps hang, one after another. There is firm ground under each and nothing close by.
const LAMPS: [[i32; 3]; 3] = [[0, 15, 100], [-240, 15, -70], [170, 15, -330]];
/// Where Hush waits meanwhile: the first of two that nobody sees or is near.
const HIDES: [[[i32; 2]; 2]; 3] = [[[120, 70], [-120, 70]], [[-370, -150], [-120, -130]], [[170, -190], [40, -380]]];
/// How close somebody has to come for a lamp to go out.
const SNUFFED: Fp = fp_int(48);
/// Ticks until nobody is waited for any longer.
const BURNS: u32 = 2_700;
/// Ticks from one lamp to the next: long enough for all that Hush has.
const DARK: u32 = 420;
/// Ticks that somebody who was found doesn't know what to do.
const CAUGHT: u16 = 100;

/// Ticks that somebody who gets up again takes over it, and the share of their armor that they have then.
pub const RISES: u16 = 130;
const HOLDS_OUT: Fp = Fp::lit("0.45");

#[derive(Clone, Debug)]
pub struct Hunt {
    mech: usize,
    /// How many lamps have gone out, how many there are, and the tick at which the one that burns was lit, or will be.
    out: usize,
    lamps: usize,
    lit: u32,
    /// What was left of their armor when it was lit.
    armor: Fp,
    /// They have got up again, at this tick.
    rose: Option<u32>,
}

impl Hunt {
    pub(crate) fn add_to(&self, sum: &mut Checksum) {
        let Self { mech, out, lamps, lit, armor, rose } = self;
        for value in [*mech as i64, *out as i64, *lamps as i64, i64::from(*lit), rose.map_or(-1, i64::from)] {
            sum.add(value);
        }
        sum.fp(*armor);
    }
}

impl World {
    /// Makes a hunt of the duel with the rival who flies this mech, before it begins. Hush's first lamp burns already.
    pub fn hunt(&mut self, mech: usize) {
        let hides = self.rival(mech).is_some_and(|rival| rival.ace == Ace::Hush) && self.arena.place == Place::Glacier;
        let lamps = if hides { LAMPS.len() } else { 0 };
        self.hunt = Some(Hunt { mech, out: 0, lamps, lit: 0, armor: self.mechs[mech].armor, rose: None });
        if hides {
            let [[x, z], _] = HIDES[0];
            let at = Vec3Fp::ints(x, 0, z);
            let faces = yaw_of((self.mechs[0].position - at).flat());
            std::sync::Arc::make_mut(&mut self.arena).spawns[mech] = (at, faces);
            let own = &mut self.mechs[mech];
            (own.position, own.body_yaw, own.aim_yaw) = (at, faces, faces);
        }
    }

    /// Where a lamp burns, and since when.
    pub fn lamp(&self) -> Option<(Vec3Fp, u32)> {
        let hunt = self.hunt.as_ref().filter(|hunt| hunt.out < hunt.lamps && self.tick >= hunt.lit)?;
        let [x, y, z] = LAMPS[hunt.out];
        Some((Vec3Fp::ints(x, y, z), self.tick - hunt.lit))
    }

    /// Whether this is somebody who has to be found, and holds their fire until then.
    pub fn lies_low(&self, mech: usize) -> bool {
        self.lamp().is_some() && self.hunt.as_ref().is_some_and(|hunt| hunt.mech == mech)
    }

    /// Whether that is so for as long as there are lamps to light.
    pub(crate) fn hides_from_everybody(&self, mech: usize) -> bool {
        self.hunt.as_ref().is_some_and(|hunt| hunt.mech == mech && hunt.lamps > 0)
    }

    /// Ticks since a rival whom that didn't stop began to get up again, while they do.
    pub fn rises(&self, mech: usize) -> Option<u32> {
        let since = self.tick - self.hunt.as_ref().filter(|hunt| hunt.mech == mech)?.rose?;
        (since < u32::from(RISES)).then_some(since)
    }

    /// Has somebody get up again who is beaten for the first time. Says whether they do.
    pub(crate) fn gets_up(&mut self, mech: usize) -> bool {
        let now = self.tick;
        let acts = self.comes_and_goes(mech);
        let Some(hunt) = self.hunt.as_mut().filter(|hunt| acts && hunt.mech == mech && hunt.lamps == 0) else { return false };
        if hunt.rose.is_some() {
            return false;
        }
        hunt.rose = Some(now);
        let own = &mut self.mechs[mech];
        own.armor = mul(self.rigs[mech].body.armor_max, HOLDS_OUT);
        own.velocity = own.velocity.with_flat(Vec2Fp::ZERO);
        // On a knee for the first half of it.
        (own.impact, own.stagger_ticks) = (Fp::ZERO, RISES / 2);
        (own.beam, own.line) = (None, None);
        self.rivals.iter_mut().filter(|rival| rival.mech == mech).for_each(|rival| rival.turn = Turn::Turns(RISES));
        self.tell(mech, EventKind::Rises);
        true
    }

    /// Lights the lamps and puts them out.
    pub(crate) fn tend_the_lamps(&mut self) {
        let Some(hunt) = self.hunt.as_ref().filter(|hunt| hunt.out < hunt.lamps) else { return };
        let (mech, now) = (hunt.mech, self.tick);
        let fights = self.rival(mech).is_some_and(|rival| rival.arrives == 0) && self.mechs[mech].alive();
        let turned = self.turn(mech) != Turn::Whole;
        let armor = self.mechs[mech].armor;
        let (seeker, seeks) = (self.mechs[0].position, self.mechs[0].alive());
        let lamp = self.lamp();
        let hunt = self.hunt.as_mut().expect("there is one");
        if !fights || turned {
            // Nobody lies in wait with half of their armor gone.
            if turned {
                hunt.out = hunt.lamps;
            }
            return;
        }
        let Some((at, since)) = lamp else { return };
        if since == 0 {
            hunt.armor = armor;
            let (lamp, from) = (hunt.out, self.mechs[mech].position);
            if self.mechs[mech].grab.busy() {
                // Not out of somebody's hands.
                self.hunt.iter_mut().for_each(|hunt| hunt.lit = now + 1);
                return;
            }
            self.goes_to_ground(mech, lamp);
            self.tell(mech, EventKind::LampLit { at, from });
            return;
        }
        let found = armor < hunt.armor;
        let near = seeks && (seeker + Vec3Fp::up(fp_int(9)) - at).length() < SNUFFED;
        if !found && !near && since < BURNS {
            return;
        }
        (hunt.out, hunt.lit) = (hunt.out + 1, now + DARK);
        if found {
            let own = &mut self.mechs[mech];
            own.stagger_ticks = own.stagger_ticks.max(CAUGHT);
        }
        self.tell(mech, EventKind::LampOut { at, found });
    }

    /// Takes whoever lit a lamp to where they wait beside it. Where they were there is smoke, and nobody sees them go.
    fn goes_to_ground(&mut self, mech: usize, lamp: usize) {
        const NEAR: Fp = fp_int(100);
        let eyes = self.mechs[0].middle();
        let [first, second] = HIDES[lamp].map(|[x, z]| Vec3Fp::ints(x, 0, z));
        let hidden =
            |at: Vec3Fp| (at - self.mechs[0].position).length() > NEAR && !self.in_sight(eyes, at + Vec3Fp::up(fp_int(10)));
        let at = if hidden(first) || !hidden(second) { first } else { second };
        let own = &mut self.mechs[mech];
        (own.position, own.velocity, own.grounded) = (at, Vec3Fp::ZERO, true);
        (own.quick_ticks, own.dash_ticks, own.burn_ticks) = (0, 0, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_is_firm_ground_and_room_under_every_lamp() {
        let arena = Place::Glacier.arena();
        let room =
            |at: Vec2Fp| !arena.solids.iter().any(|solid| solid.max.y > 1 && solid.min.y < 30 && solid.under(at, fp_int(20)));
        let firm = |at: Vec2Fp| {
            let steps = [-15, 0, 15];
            let mut around = steps.into_iter().flat_map(|x| steps.map(|z| at + Vec2Fp::new(fp_int(x), fp_int(z))));
            around.all(|at| arena.ground_at(at) == 0)
        };
        for [x, _, z] in LAMPS {
            let at = Vec2Fp::new(fp_int(x), fp_int(z));
            assert!(room(at) && firm(at), "{x}, {z}");
        }
    }

    #[test]
    fn nobody_at_a_lamp_sees_where_hush_waits() {
        let world = World::new(Place::Glacier.arena(), crate::Tuning::default(), 2);
        for ([x, y, z], [x_to, z_to]) in LAMPS.into_iter().zip(HIDES).flat_map(|(lamp, hides)| hides.map(|hide| (lamp, hide))) {
            let (lamp, chest) = (Vec3Fp::ints(x, y, z), Vec3Fp::ints(x_to, 10, z_to));
            assert!(!world.in_sight(lamp, chest), "{x_to}, {z_to}");
            assert!((90..200).contains(&(chest - lamp).length().to_num::<i32>()), "{x_to}, {z_to}");
            assert!(!world.solids().any(|solid| solid.max.y > 1 && solid.under(chest.flat(), fp_int(8))), "{x_to}, {z_to}");
        }
    }
}
