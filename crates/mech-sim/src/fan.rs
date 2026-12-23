//! A fan of thin beams. It starts as one, opens to the sides, and closes again, while its middle swings after
//! the aim slowly. All of it lies in one plane, so the way out is up.

use crate::beam::{AT_ONCE, BITE};
use crate::combat::degrees;
use crate::loadout::Slot;
use crate::math::{Vec2Fp, Vec3Fp, cos_sin, mul, radians_per_tick, ticks};
use crate::world::{EventKind, World};

impl World {
    pub(crate) fn fire_fan(&mut self, index: usize, slot: Slot, pulled: bool) {
        let tuning = self.rigs[index].weapons[slot.mount()];
        let hand = usize::from(slot == Slot::LeftHand);
        let whole = ticks(tuning.fan_burn).max(1);
        let mech = &mut self.mechs[index];
        let mount = &mut mech.weapons[slot.mount()];
        if pulled && mount.wait == 0 {
            mount.wait = ticks(tuning.fan_reload).max(1);
            mount.windup = ticks(tuning.fan_windup);
            mount.left = whole;
            mount.next = 0;
            self.tell(index, EventKind::Primed { mount: slot.mount() as u8 });
        }
        let mount = &self.mechs[index].weapons[slot.mount()];
        if mount.left == 0 {
            self.mechs[index].fans[hand] = Vec3Fp::ZERO;
            return;
        }
        let from = self.clear_of_walls(index, self.mechs[index].muzzle(slot));
        let want = self.aim(index, from, AT_ONCE);
        let mech = &mut self.mechs[index];
        let mount = &mut mech.weapons[slot.mount()];
        // While it only glows, it points wherever the aim is.
        let burns = mount.windup == 0;
        let way = if burns && mech.fans[hand] != Vec3Fp::ZERO {
            let (now, tilt) = (mech.fans[hand], radians_per_tick(tuning.fan_tilt));
            let up = want.y.clamp(now.y - tilt, now.y + tilt);
            let flat = want.flat().normalized().scaled(now.flat().length());
            now.turned_toward(Vec3Fp { y: up, ..want }.with_flat(flat).normalized(), radians_per_tick(tuning.fan_turn))
        } else {
            want
        };
        mech.fans[hand] = way;
        if !burns {
            mount.windup -= 1;
            return;
        }
        mount.left -= 1;
        let bites = mount.next == 0;
        if bites {
            mount.next = BITE;
        }
        // Half a turn of a sine, from closed to open to closed.
        let (_, open) = cos_sin((0x8000 * u32::from(whole - mount.left) / u32::from(whole)) as u16);
        let beams: i32 = tuning.fan_beams.to_num();
        for strand in 0..beams {
            let halves = strand * 2 - (beams - 1);
            let angle = mul(tuning.fan_wide, open) * halves / (2 * (beams - 1).max(1));
            let (cos, sin) = cos_sin(degrees(angle) as u16);
            let turned = Vec2Fp::new(mul(way.x, cos) + mul(way.z, sin), mul(way.z, cos) - mul(way.x, sin));
            self.burn_along(index, slot, strand as u8, from, way.with_flat(turned), bites);
        }
    }
}
