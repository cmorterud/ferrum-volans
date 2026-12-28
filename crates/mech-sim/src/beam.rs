//! The beam cannon: it charges while its mech braces, and then burns everything along a line, which
//! swings to the aim slowly. What stands behind something solid is safe.

use crate::combat::{Blow, Weapon, part_at, touch};
use crate::loadout::{Rig, Slot};
use crate::math::{Fp, Vec2Fp, Vec3Fp, fp_int, mul, per_tick, radians_per_tick, ticks};
use crate::mech::{Mech, Part};
use crate::swath::Swath;
use crate::tuning::Tuning;
use crate::twin::{JOINED, joined_blow};
use crate::units::Size;
use crate::world::{EventKind, World};

/// A beam that burnt during the last step.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Beam {
    /// Whose it is, by place in [`World::mechs`].
    pub owner: u8,
    /// Which of its weapons, by [`Slot::mount`].
    pub mount: u8,
    /// Which of those that burn side by side, from 0.
    pub strand: u8,
    pub from: Vec3Fp,
    /// Where it ends.
    pub to: Vec3Fp,
    /// Whether that is on something, and not just as far as it reaches.
    pub lands: bool,
}

/// Ticks from one bite of a beam to the next. In between, it only moves.
pub const BITE: u16 = 5;
/// How many times more a prop takes from it than a mech does.
const CUTS: i32 = 4;
/// Ticks until it can be charged again after it was let go before it fired.
pub(crate) const LET_GO: u16 = 30;
/// While it charges, it swings this many times faster than while it burns.
const LOOSE: i32 = 4;
/// So fast that there is no use in aiming ahead of anything.
pub(crate) const AT_ONCE: Fp = fp_int(30_000);

impl Rig {
    /// How a mech moves with a beam cannon charging or burning in its hands.
    pub(crate) fn braced(&self, weapon: Weapon) -> Tuning {
        /// It slides to that speed, where a mech that is too fast would otherwise brake hard.
        const SLIDE: Fp = fp_int(220);
        let mut body = self.body;
        let own = &self.weapons[Slot::RightHand.mount()];
        let share = match weapon {
            Weapon::Coil => own.coil_brace,
            Weapon::Twin => own.twin_brace,
            Weapon::Swell => own.swell_brace,
            _ => own.beam_brace,
        } / 100;
        for speed in [&mut body.walk_speed, &mut body.boost_speed, &mut body.climb_speed, &mut body.dash_speed] {
            *speed = mul(*speed, share);
        }
        body.quick_brake = body.quick_brake.min(SLIDE);
        body
    }
}

impl Mech {
    /// How full the charge of the weapon in both hands is, from 0 to 1, if it charges or burns. A coil runs
    /// out again as it burns.
    pub fn loaded(&self, rig: &Rig) -> Option<Fp> {
        self.beam?;
        let own = &rig.weapons[Slot::RightHand.mount()];
        let whole = match self.loadout.weapon(Slot::RightHand) {
            Weapon::Coil => return Some(self.wound(rig)),
            Weapon::Swell => return Some(self.still_burns(rig)),
            Weapon::Rail => own.rail_charge,
            Weapon::Twin => own.twin_join_charge,
            _ => own.beam_charge,
        };
        let left = Fp::from_num(self.weapons[Slot::RightHand.mount()].windup) / i32::from(ticks(whole).max(1));
        Some((Fp::ONE - left).clamp(Fp::ZERO, Fp::ONE))
    }

    /// Whether the beam from both its hands burns right now.
    pub fn burns(&self) -> bool {
        self.beam.is_some() && self.weapons[Slot::RightHand.mount()].windup == 0
    }
}

impl World {
    pub(crate) fn fire_beam(&mut self, index: usize, slot: Slot, pulled: bool) {
        let tuning = self.rigs[index].weapons[slot.mount()];
        let from = self.clear_of_walls(index, self.mechs[index].muzzle(slot));
        let mech = &mut self.mechs[index];
        // The afterburner puts it out.
        let held = pulled && !mech.charging && mech.burn_ticks == 0;
        let other = slot.other_hand().map_or(0, |other| mech.weapons[other.mount()].windup);
        let mount = &mut mech.weapons[slot.mount()];
        if !held {
            (mount.windup, mount.left) = (0, 0);
            mech.beam = None;
            return;
        }
        let whole = ticks(tuning.beam_burn).max(1);
        if mech.beam.is_none() {
            if mount.wait > 0 || other > 0 {
                return;
            }
            mount.windup = ticks(tuning.beam_charge).max(1);
            mount.left = whole;
            mount.next = 0;
            self.tell(index, EventKind::BeamCharging);
        }

        let want = self.aim(index, from, AT_ONCE);
        let mech = &mut self.mechs[index];
        let mount = &mut mech.weapons[slot.mount()];
        let charging = mount.windup > 0;
        let turn = radians_per_tick(tuning.beam_turn) * if charging { LOOSE } else { 1 };
        let way = mech.beam.map_or(want, |way| way.turned_toward(want, turn));
        mech.beam = Some(way);
        // Whatever ends it from here on, it cools for as long as it has burnt.
        let vent = ticks(tuning.beam_vent);
        let burnt = u32::from(whole.saturating_sub(mount.left));
        mount.wait = LET_GO.min(vent) + (u32::from(vent.saturating_sub(LET_GO)) * burnt / u32::from(whole)) as u16;
        if charging {
            mount.windup -= 1;
            if mount.windup == 0 {
                self.tell(index, EventKind::BeamFired);
            }
            return;
        }
        mount.left = mount.left.saturating_sub(1);
        let bites = mount.next == 0;
        if bites {
            mount.next = BITE;
        }
        if mount.left == 0 {
            mount.wait = vent;
            mech.beam = None;
        }
        mech.velocity = mech.velocity.with_flat(mech.velocity.flat() - way.flat().scaled(per_tick(tuning.beam_recoil)));
        self.burn_along(index, slot, 0, from, way, bites);
    }

    /// Everything on the line up to the first thing that holds, which is all of it when it `bites`.
    pub(crate) fn burn_along(&mut self, index: usize, slot: Slot, strand: u8, from: Vec3Fp, way: Vec3Fp, bites: bool) {
        let tuning = &self.rigs[index].weapons[slot.mount()];
        let weapon = self.mechs[index].loadout.weapon(slot);
        let joined = weapon == Weapon::Twin && strand == JOINED;
        let Blow { damage, impact, push, .. } = if joined { joined_blow(tuning) } else { weapon.blow(tuning) };
        let radius = match weapon {
            Weapon::Twin if joined => tuning.twin_join_size,
            Weapon::Beam => tuning.beam_size,
            Weapon::Swell => mul(tuning.swell_size, self.mechs[index].flooding().unwrap_or(Fp::ONE)),
            weapon => weapon.radius(),
        };
        let wide = matches!(weapon, Weapon::Beam | Weapon::Swell) && Swath::is_wide(radius);
        let line = way.scaled(match weapon {
            Weapon::Fan => tuning.fan_reach,
            Weapon::Coil => tuning.coil_reach,
            Weapon::Twin => tuning.twin_reach,
            Weapon::Swell => tuning.swell_reach,
            _ => tuning.beam_reach,
        });
        let wall = loop {
            let wall = self.first_touch(from, line);
            let Some((share, Some(prop))) = wall.filter(|_| bites) else { break wall };
            if !self.hit_prop(prop, damage * CUTS, from + line.scaled(share), line, index) {
                break wall;
            }
        };
        let share = wall.map_or(Fp::ONE, |(share, _)| share);
        let to = from + line.scaled(share);
        self.beams.push(Beam { owner: index as u8, mount: slot.mount() as u8, strand, from, to, lands: wall.is_some() });
        if !bites {
            return;
        }
        if wall.is_some_and(|(_, prop)| prop.is_none()) {
            self.break_wall(index, weapon, damage, to, way);
        }
        let swath = Swath { from, line: line.scaled(share), half: radius };
        if wide {
            self.lay_waste(index, weapon, &swath, (damage * CUTS, damage), wall.and_then(|(_, prop)| prop));
        }
        let damage = self.sped_up(index, damage);
        self.pass_line(index, from, line.scaled(share), radius, damage);
        self.hurt_drones_along(self.side(index), from, line.scaled(share), if wide { radius } else { Fp::ZERO }, damage);
        for victim in 0..self.crowd() {
            let unit = self.unit(victim);
            if unit.side == self.side(index) || !unit.alive {
                continue;
            }
            let there = touch(from - unit.position, line, unit.size, radius);
            let Some(there) = there.filter(|there| *there <= share) else { continue };
            let at = from + line.scaled(there);
            // What is built into something may have that in front of its middle, but not in front of the beam's.
            let straight = || touch(from - unit.position, line, unit.size, Fp::ONE).is_some();
            if wide && !self.lit_by(&swath, unit.middle(), unit.size.radius + Fp::ONE) && !straight() {
                continue;
            }
            let hit = (damage, impact);
            let past = if Swath::is_wide(radius) {
                self.past_a_wide_beam(victim, way, hit)
            } else {
                self.past_the_shields(victim, 0, at, hit)
            };
            match past {
                Some(hit) => self.seared(victim, index, weapon, at, hit, way.flat().normalized().scaled(push)),
                None => self.hold_the_moment(victim),
            }
        }
    }

    /// A hit by something that is there at once, and was never in flight.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn sear(&mut self, victim: usize, by: usize, weapon: Weapon, at: Vec3Fp, damage: Fp, impact: Fp, push: Vec2Fp) {
        if let Some(hit) = self.past_the_shields(victim, 0, at, (damage, impact)) {
            self.seared(victim, by, weapon, at, hit, push);
        }
    }

    /// What of it no shield has stopped.
    fn seared(&mut self, victim: usize, by: usize, weapon: Weapon, at: Vec3Fp, (damage, impact): (Fp, Fp), push: Vec2Fp) {
        let mut part = Part::Torso;
        if let Some(mech) = self.mechs.get_mut(victim) {
            part = part_at(mech, at);
            mech.part_damage[part as usize] += damage;
        }
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1);
        self.tell(victim, EventKind::Hit { id, weapon, at, part, damage, by });
        self.hurt(victim, by, damage, impact, push);
    }

    /// [`Mech::loaded`] of one of them.
    pub fn charge(&self, index: usize) -> Option<Fp> {
        self.mechs[index].loaded(&self.rig(index))
    }
}

/// Whether somebody's beam burns close by this mech, or is about to.
pub(crate) fn nearly_on(world: &World, me: usize) -> bool {
    /// Nobody gets out of the way of it sooner than this, in ticks.
    const SOON: u16 = 12;
    const CLOSE: Fp = fp_int(9);
    /// The same for a coil's, which is wider.
    const WIDE: Fp = fp_int(14);
    /// The same for one as wide as a house, on top of half of that.
    const ROOM: Fp = fp_int(6);
    let here = &world.mechs[me];
    world.mechs.iter().enumerate().filter(|(index, _)| world.side(*index) != world.side(me)).any(|(index, mech)| {
        let Some(way) = mech.beam else { return false };
        let weapon = mech.loadout.weapon(Slot::RightHand);
        let from = if weapon == Weapon::Twin { world.between_twins(index) } else { mech.muzzle(Slot::RightHand) };
        // It may stay wound for as long as it likes.
        if mech.winds() {
            return false;
        }
        let reach = |own: &Tuning| match weapon {
            Weapon::Rail => own.rail_reach,
            Weapon::Coil => own.coil_reach,
            Weapon::Twin => own.twin_reach,
            Weapon::Swell => own.swell_reach,
            _ => own.beam_reach,
        };
        let close = match weapon {
            Weapon::Coil | Weapon::Twin => WIDE,
            Weapon::Beam | Weapon::Swell => world.swath_of(index, 0).map_or(CLOSE, |half| half + ROOM),
            _ => CLOSE,
        };
        let line = way.scaled(world.rigs.get(index).map_or(Fp::ZERO, |rig| reach(&rig.weapons[0])));
        mech.weapons[Slot::RightHand.mount()].windup <= SOON && touch(from - here.position, line, Size::MECH, close).is_some()
    })
}
