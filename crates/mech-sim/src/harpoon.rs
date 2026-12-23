//! The harpoon: a spear on a line. Whoever it goes into is on the hook. For as long as the trigger is held the reel pulls
//! both of them together, and when that is done, or it is let go, the spear tears out again. A dash snaps the line once
//! the barbs have had their moment, and so does anything solid that comes in between. Stuck in a wall or the ground, it pulls its own mech there instead.

use crate::combat::Weapon;
use crate::loadout::Slot;
use crate::math::{Fp, Vec3Fp, fp_int, mul, per_tick, ticks};
use crate::world::{EventKind, World};

/// It holds on at least this long, in ticks, however short the pull on the trigger was.
const LEAST: u16 = 5;
/// This near, the line is in.
const NEAR: Fp = fp_int(24);
/// What is left of the pull on whoever does the reeling.
const GIVES: Fp = Fp::lit("0.45");

/// A line with something at the end of it.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// Where the spear is.
    pub at: Vec3Fp,
    /// Whom it is in, by [`World::unit`]. In nobody, it is in a wall.
    pub to: Option<u8>,
    /// Ticks since it struck.
    pub age: u16,
}

impl World {
    /// `windup` counts down to the shot. From then on it is a projectile, and once it is stuck a [`Line`].
    pub(crate) fn throw_harpoon(&mut self, index: usize, slot: Slot, pulled: bool) {
        let tuning = self.rigs[index].weapons[slot.mount()];
        if self.mechs[index].line.is_some() {
            self.reel_in(index, slot, pulled);
            return;
        }
        let mount = &mut self.mechs[index].weapons[slot.mount()];
        if mount.windup == 0 {
            if pulled && mount.wait == 0 {
                mount.windup = ticks(tuning.harpoon_windup).max(1);
                mount.wait = ticks(tuning.harpoon_reload).max(1);
                self.tell(index, EventKind::Primed { mount: slot.mount() as u8 });
            }
            return;
        }
        mount.windup -= 1;
        if mount.windup > 0 {
            return;
        }
        let from = self.clear_of_walls(index, self.mechs[index].muzzle(slot));
        let way = self.aim(index, from, tuning.harpoon_speed);
        self.launch(index, slot, from, way.scaled(tuning.harpoon_speed));
        self.projectiles.last_mut().expect("just launched").fuse = ticks(tuning.harpoon_reach / tuning.harpoon_speed).max(1);
        self.kick(index, way, tuning.harpoon_recoil);
    }

    /// It is stuck: in this unit, or in something that doesn't move.
    pub(crate) fn hook(&mut self, by: usize, at: Vec3Fp, to: Option<usize>) {
        let to = to.filter(|to| *to < self.first_fixture());
        let gone = to.is_some_and(|to| !self.unit(to).alive);
        let near = to.is_none() && (at - self.mechs[by].middle()).length() < NEAR * 2;
        if gone || near || !self.mechs[by].alive() || self.mechs[by].stagger_ticks > 0 || self.mechs[by].blade.open() {
            return;
        }
        self.mechs[by].line = Some(Line { at, to: to.map(|to| to as u8), age: 0 });
        self.tell(by, EventKind::Hooked { at, foe: to.is_some() });
    }

    /// Whether this unit is on somebody's hook.
    pub fn is_hooked(&self, unit: usize) -> bool {
        self.mechs.iter().any(|mech| mech.line.is_some_and(|line| line.to.map(usize::from) == Some(unit)))
    }

    fn reel_in(&mut self, index: usize, slot: Slot, pulled: bool) {
        let tuning = self.rigs[index].weapons[slot.mount()];
        let Some(mut line) = self.mechs[index].line else { return };
        line.age += 1;
        let middle = self.mechs[index].middle();
        let caught = line.to.map(usize::from);
        if let Some(caught) = caught {
            let unit = self.unit(caught);
            let starts = |event: &crate::world::Event| event.mech == caught && matches!(event.kind, EventKind::QuickBoost { .. });
            let dashes = line.age > ticks(tuning.harpoon_bites) && self.events.iter().any(starts);
            line.at = unit.middle();
            if !unit.alive || dashes || !self.in_sight(middle, line.at) {
                self.mechs[index].line = None;
                self.tell(index, EventKind::LineGone { at: line.at, torn: false });
                return;
            }
        }
        let gap = line.at - middle;
        let holds = pulled || line.age < LEAST;
        if !holds || line.age >= ticks(tuning.harpoon_hold) || gap.length() < NEAR {
            self.let_loose(index, slot, line);
            return;
        }
        self.mechs[index].line = Some(line);
        let way = gap.normalized();
        // Faster and faster, up to a speed that adds to neither's own.
        let pull = |velocity: Vec3Fp, way: Vec3Fp, share: Fp| {
            let lacks = (mul(tuning.harpoon_reel, share) - velocity.dot(way)).clamp(Fp::ZERO, per_tick(tuning.harpoon_haul));
            velocity + way.scaled(lacks)
        };
        let share = if caught.is_some() { GIVES } else { Fp::ONE };
        let mech = &mut self.mechs[index];
        mech.velocity = pull(mech.velocity, way, share);
        // Off the ground it would scrape along otherwise.
        mech.coasting |= caught.is_none();
        let first = self.mechs.len();
        if let Some(caught) = caught {
            if let Some(mech) = self.mechs.get_mut(caught) {
                mech.velocity = pull(mech.velocity, -way, Fp::ONE);
            } else if let Some(battle) = &mut self.battle {
                let troop = &mut battle.troops[caught - first];
                troop.velocity = pull(troop.velocity, -way, Fp::ONE);
            }
        }
    }

    /// The spear comes out, and takes with it what it was in: the more, the longer it was pulled at.
    fn let_loose(&mut self, index: usize, slot: Slot, line: Line) {
        let tuning = self.rigs[index].weapons[slot.mount()];
        let mech = &mut self.mechs[index];
        mech.line = None;
        let Some(caught) = line.to.map(usize::from) else {
            // Nothing to wind back but line.
            let mount = &mut mech.weapons[slot.mount()];
            mount.wait = mount.wait.min(ticks(tuning.harpoon_reload / 3));
            self.tell(index, EventKind::LineGone { at: line.at, torn: false });
            return;
        };
        let back = (mech.middle() - line.at).flat();
        self.tell(index, EventKind::LineGone { at: line.at, torn: true });
        // All of it after half a second.
        let share = Fp::lit("0.3") + Fp::lit("0.7") * i32::from(line.age.min(30)) / 30;
        let (damage, impact) = (mul(tuning.harpoon_tear, share), mul(tuning.harpoon_impact, share));
        let push = back.normalized().scaled(tuning.harpoon_push);
        self.sear(caught, index, Weapon::Harpoon, line.at, damage, impact, push);
    }
}
