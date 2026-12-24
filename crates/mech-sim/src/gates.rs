//! The guns in a torso, behind gates that have to open first. While they are open every hit does more, so
//! it matters when. One press opens them. They close by themselves once the drums are empty, or on another
//! press, or when the mech is staggered.

use crate::loadout::CHEST;
use crate::math::ticks;
use crate::world::{EventKind, World};

impl World {
    pub(crate) fn fire_chest(&mut self, index: usize, pressed: bool) {
        let tuning = self.rigs[index].weapons[CHEST];
        let mech = &mut self.mechs[index];
        let (was_open, staggered) = (mech.gates_open(), mech.stagger_ticks > 0);
        let chest = &mut mech.chest;
        chest.wait = chest.wait.saturating_sub(1);
        chest.next = chest.next.saturating_sub(1);
        if was_open && (pressed || staggered) {
            // What is left in the drums is lost.
            (chest.windup, chest.left) = (0, 0);
        } else if pressed && !staggered && chest.wait == 0 {
            chest.wait = ticks(tuning.rotary_reload).max(1);
            chest.windup = ticks(tuning.rotary_windup).max(1);
            chest.left = tuning.rotary_rounds.to_num();
            chest.next = 0;
        }
        if chest.windup > 0 {
            chest.windup -= 1;
        } else if chest.left > 0 {
            let fires = chest.next == 0;
            // One and then the other.
            let left = chest.left.is_multiple_of(2);
            let from = mech.chest_muzzle(left);
            let from = self.clear_of_walls(index, from);
            self.stream(index, CHEST, from);
            if fires {
                let chest = &mut self.mechs[index].chest;
                chest.left -= 1;
                chest.next = ticks(tuning.rotary_gap).max(1);
                self.fire_loosely(index, CHEST, from);
            }
        }
        let open = self.mechs[index].gates_open();
        if open != was_open {
            self.tell(index, EventKind::Gates { open });
        }
    }
}
