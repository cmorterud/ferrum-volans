//! A comb of thin beams that sweeps once across its target from one side to the other. All of it lies in one plane, as
//! low as the target's feet were when it began, so the way out is over it.

use crate::beam::{AT_ONCE, BITE};
use crate::combat::degrees;
use crate::loadout::Slot;
use crate::math::{Fp, Vec2Fp, Vec3Fp, cos_sin, fp_int, mul, radians_per_tick, ticks};
use crate::tuning::Tuning;
use crate::world::{EventKind, World};

/// How high over the feet of its target it goes for.
const LOW: Fp = fp_int(3);

/// How far to the side of its middle a sweep is that burns for `left` more ticks, in degrees: it goes from the side of the hand
/// that holds the gun to the other.
fn swept(own: &Tuning, mount: usize, left: u16) -> Fp {
    let whole = ticks(own.fan_burn).max(1);
    let gone = Fp::from_num(whole.saturating_sub(left)) / i32::from(whole) - Fp::lit("0.5");
    let across = mul(own.fan_wide, gone);
    if mount == Slot::LeftHand.mount() { across } else { -across }
}

/// `way`, turned so many degrees to the side.
fn turned(way: Vec3Fp, angle: Fp) -> Vec3Fp {
    let (cos, sin) = cos_sin(degrees(angle) as u16);
    way.with_flat(Vec2Fp::new(mul(way.x, cos) + mul(way.z, sin), mul(way.z, cos) - mul(way.x, sin)))
}

impl World {
    pub(crate) fn fire_fan(&mut self, index: usize, slot: Slot, pulled: bool) {
        let at = slot.mount();
        let tuning = self.rigs[index].weapons[at];
        let whole = ticks(tuning.fan_burn).max(1);
        let mount = &mut self.mechs[index].weapons[at];
        if pulled && mount.wait == 0 {
            mount.wait = ticks(tuning.fan_reload).max(1);
            mount.windup = ticks(tuning.fan_windup);
            mount.left = whole;
            mount.next = 0;
            self.tell(index, EventKind::Primed { mount: at as u8 });
        }
        if self.mechs[index].weapons[at].left == 0 {
            return;
        }
        let from = self.clear_of_walls(index, self.mechs[index].muzzle(slot));
        let want = self.at_the_feet(index, from);
        let mech = &mut self.mechs[index];
        let mount = &mut mech.weapons[at];
        // While it only glows, it points wherever the aim is.
        if mount.windup > 0 {
            mount.windup -= 1;
            mech.sights[at] = want;
            return;
        }
        // Then its middle still turns after a target that runs, but no longer up and down.
        let now = if mech.sights[at] == Vec3Fp::ZERO { want } else { mech.sights[at] };
        let flat = want.flat().normalized().scaled(now.flat().length());
        let way = now.turned_toward(now.with_flat(flat).normalized(), radians_per_tick(tuning.fan_turn));
        mech.sights[at] = way;
        mount.left -= 1;
        let bites = mount.next == 0;
        if bites {
            mount.next = BITE;
        }
        let across = swept(&tuning, at, mount.left);
        let beams: i32 = tuning.fan_beams.to_num();
        for strand in 0..beams {
            let halves = strand * 2 - (beams - 1);
            let angle = across + tuning.fan_comb * halves / (2 * (beams - 1).max(1));
            self.burn_along(index, slot, strand as u8, from, turned(way, angle), bites);
        }
    }

    /// The way that the middle of the comb goes now, or will at first while the gun only glows. `way` is the middle of all of the
    /// sweep.
    pub(crate) fn combs(&self, index: usize, mount: usize, way: Vec3Fp) -> Vec3Fp {
        turned(way, swept(&self.rigs[index].weapons[mount], mount, self.mechs[index].weapons[mount].left))
    }

    /// The way to a locked target's feet, or else to whatever is in the middle of the view.
    fn at_the_feet(&self, index: usize, from: Vec3Fp) -> Vec3Fp {
        let mech = &self.mechs[index];
        match mech.lock_target.filter(|_| mech.locked) {
            Some(target) => {
                let feet = self.seems(index, usize::from(target)).position + Vec3Fp::up(LOW);
                self.bent(index, self.swayed(index, (feet - from).normalized()))
            }
            None => self.aim(index, from, AT_ONCE),
        }
    }

    /// Whether a sweep is about to reach this mech where it stands, and it is time to be over it.
    pub(crate) fn about_to_be_swept(&self, me: usize) -> bool {
        /// Ticks that a jump takes to get clear.
        const SOON: i32 = 16;
        let here = &self.mechs[me];
        self.beams.iter().any(|beam| {
            let owner = usize::from(beam.owner);
            let slot = Slot::MOUNTS[usize::from(beam.mount)];
            if self.side(owner) == self.side(me) || self.mechs[owner].loadout.weapon(slot) != crate::Weapon::Fan {
                return false;
            }
            let own = &self.rigs[owner].weapons[slot.mount()];
            let from = self.mechs[owner].muzzle(slot);
            let (way, there) = ((beam.to - from).flat().normalized(), (here.middle() - from).flat());
            // How far to the side of the beam it is, and how far the beam comes round in that time.
            let aside = mul(way.x, there.z) - mul(way.z, there.x);
            let aside = if slot == Slot::LeftHand { -aside } else { aside };
            let turns = own.fan_wide / own.fan_burn.max(Fp::lit("0.1")) * SOON / 60;
            let reach = mul(mul(turns, Fp::lit("0.01745")), there.length());
            aside > -4 && aside < reach + fp_int(6)
        })
    }
}
