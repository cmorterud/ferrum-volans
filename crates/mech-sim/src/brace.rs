//! What the other trigger does for a gun that both hands hold: its mech braces for it. That makes it slow, or stops it, and in
//! return the gun is the better for it. How is up to the gun: a rifle that is braced shoots further and harder (rifle.rs),
//! and a great cannon charges sooner (swell.rs). A dash, the afterburner and a stagger all throw it off.

use crate::combat::Weapon;
use crate::loadout::{Rig, Slot};
use crate::math::{Fp, mul, ticks};
use crate::mech::Mech;
use crate::tuning::Tuning;
use crate::world::{EventKind, World};

/// The mount whose `left` counts how long it has been braced.
const STANCE: usize = 2;
/// How many times faster it comes out of it than it goes in.
const LET_DOWN: u16 = 3;

impl Mech {
    fn can_brace(&self) -> bool {
        self.loadout.weapon(Slot::LeftHand) == Weapon::Brace
    }

    /// How firmly it is braced, from 0 to 1. Only at 1 its gun is the better for it.
    pub fn steadied(&self, rig: &Rig) -> Fp {
        if !self.can_brace() || self.weapons[STANCE].left == 0 {
            return Fp::ZERO;
        }
        let whole = ticks(rig.weapons[STANCE].brace_settle).max(1);
        (Fp::from_num(self.weapons[STANCE].left) / i32::from(whole)).min(Fp::ONE)
    }

    /// Slower on its feet, and further sighted, for as long as it is.
    pub(crate) fn settle_down(&self, body: &mut Tuning, weapons: &[Tuning]) {
        /// It slides to that speed, where a mech that is too fast would otherwise brake hard.
        const SLIDE: Fp = Fp::lit("220");
        /// Much of how it moves is a share of these, so it creeps rather than stop altogether.
        const CREEPS: Fp = Fp::ONE;
        let mut slowed = |share: Fp| {
            for speed in [&mut body.walk_speed, &mut body.boost_speed, &mut body.climb_speed] {
                *speed = mul(*speed, share / 100).max(CREEPS);
            }
            body.quick_brake = body.quick_brake.min(SLIDE);
        };
        if self.can_brace() && self.weapons[STANCE].left > 0 {
            slowed(weapons[STANCE].brace_speed);
            body.lock_range = mul(body.lock_range, weapons[STANCE].brace_sees / 100);
        } else if self.swells() {
            slowed(weapons[Slot::RightHand.mount()].swell_burden);
        }
    }
}

impl World {
    /// Braced for as long as the trigger is held and nothing throws it off.
    pub(crate) fn brace(&mut self, index: usize, slot: Slot, held: bool) {
        let whole = ticks(self.rigs[index].weapons[slot.mount()].brace_settle).max(1);
        let mech = &mut self.mechs[index];
        let thrown = mech.dashing() || mech.charging || mech.burn_ticks > 0;
        let mount = &mut mech.weapons[slot.mount()];
        let was = mount.left;
        mount.left = match (thrown, held) {
            (true, _) => 0,
            (_, true) => (was + 1).min(whole),
            _ => was.saturating_sub(LET_DOWN),
        };
        if was < whole && mount.left == whole {
            self.tell(index, EventKind::Braced);
        }
    }
}
