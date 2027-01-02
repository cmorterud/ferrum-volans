//! The rail gun: it charges while its mech braces and a thin line shows where it points, and then one slug goes
//! through everything on that line, walls too.
//!
//! One that both hands hold can be braced (brace.rs), and then charges much sooner. Some have more than one round: the next can
//! be charged soon after the last, and once all of them are gone it takes long to load. And some point at where their target is
//! about to be, so that it is no use just to keep moving: whoever does has to do something else once the line stands still.

use crate::beam::{AT_ONCE, LET_GO};
use crate::combat::{Blow, Weapon, touch};
use crate::loadout::Slot;
use crate::math::{Fp, Vec3Fp, radians_per_tick, ticks};
use crate::world::{EventKind, World};

/// For its last ticks the line stands still. Whoever moves now is off it.
const HELD: u16 = 11;
/// Places on walls where it leaves a mark.
const MARKS: usize = 6;

impl World {
    pub(crate) fn fire_rail(&mut self, index: usize, slot: Slot, pulled: bool) {
        let tuning = self.rigs[index].weapons[slot.mount()];
        let from = self.clear_of_walls(index, self.mechs[index].muzzle(slot));
        let mech = &mut self.mechs[index];
        // The afterburner puts it out.
        let held = pulled && !mech.charging && mech.burn_ticks == 0;
        // A stance is no burst.
        let gun = slot.other_hand().filter(|other| mech.loadout.weapon(*other) != Weapon::Brace);
        let other = gun.map_or(0, |other| mech.weapons[other.mount()].left);
        let steady = mech.steadied(&self.rigs[index]) == 1;
        let mount = &mut mech.weapons[slot.mount()];
        if mech.beam.is_none() {
            if !held || mount.wait > 0 || other > 0 {
                return;
            }
            mount.windup = ticks(tuning.rail_charge).max(1);
            self.tell(index, EventKind::BeamCharging);
        } else if !held {
            mount.windup = 0;
            mount.wait = LET_GO;
            mech.beam = None;
            return;
        }
        let mech = &self.mechs[index];
        let locked = mech.locked && mech.lock_target.is_some();
        let want = if locked {
            // Where they will be if they go on like that, for those that look ahead.
            let far = mech.lock_target.map_or(Fp::ZERO, |target| (self.unit(usize::from(target)).position - from).length());
            let speed = if tuning.rail_leads > 0 { (far / tuning.rail_leads).clamp(Fp::ONE, AT_ONCE) } else { AT_ONCE };
            self.aim(index, from, speed)
        } else {
            self.bent(index, self.swayed(index, (self.looked_at_through_walls(index) - from).normalized()))
        };
        let mech = &mut self.mechs[index];
        let mount = &mut mech.weapons[slot.mount()];
        let turn = radians_per_tick(tuning.rail_turn);
        let way = match mech.beam {
            Some(way) if mount.windup <= HELD => way,
            Some(way) => way.turned_toward(want, turn),
            None => want,
        };
        // The line stands still for as long either way.
        let sooner = if steady { tuning.rail_steady.to_num::<u16>().max(1) } else { 1 };
        mount.windup = if mount.windup > HELD { mount.windup.saturating_sub(sooner).max(HELD) } else { mount.windup - 1 };
        if mount.windup > 0 {
            mech.beam = Some(way);
            return;
        }
        mech.beam = None;
        // How many of its rounds are gone.
        mount.left += 1;
        let empty = Fp::from_num(mount.left) >= tuning.rail_rounds;
        mount.wait = ticks(if empty { tuning.rail_reload } else { tuning.rail_next }).max(1);
        if empty {
            mount.left = 0;
        }
        self.pierce(index, slot, from, way);
        self.kick(index, way, tuning.rail_recoil);
    }

    /// Everybody and everything on the line, up to the ground or a shield.
    fn pierce(&mut self, index: usize, slot: Slot, from: Vec3Fp, way: Vec3Fp) {
        let tuning = self.rigs[index].weapons[slot.mount()];
        let Blow { damage, impact, push, .. } = Weapon::Rail.blow(&tuning);
        let line = way.scaled(tuning.rail_reach);
        let ground = self.arena.floor_touch(from, line);
        // A siege gun's field is as good as the ground to it.
        let field = self.field_on(self.side(index), from, line);
        let ground = ground.into_iter().chain(field).min();
        // It goes through walls, but not through a shield.
        let shield =
            self.shield_on(self.side(index), from, line).filter(|(share, _)| ground.is_none_or(|ground| *share < ground));
        let end = shield.map(|(share, _)| share).or(ground).unwrap_or(Fp::ONE);
        let to = from + line.scaled(end);
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1);
        self.tell(index, EventKind::Pierced { id, from, to });
        let through = self.arena.standing(&self.props).filter_map(|(solid, prop)| Some((solid.first_touch(from, line)?, prop)));
        let mut through: Vec<_> = through.filter(|(share, _)| *share < end).collect();
        through.sort_unstable();
        for &(share, prop) in &through {
            if let Some(prop) = prop {
                self.hit_prop(prop, damage, from + line.scaled(share), line, index);
            }
        }
        let walls = through.iter().filter(|(share, prop)| prop.is_none() && *share > 0).map(|(share, _)| *share).take(MARKS);
        let ground = ground.filter(|_| shield.is_none() && end < Fp::ONE);
        for share in walls.chain(ground) {
            self.wear_down(index, Weapon::Rail, damage, from + line.scaled(share) + way.scaled(Fp::ONE / 2), way);
            self.tell(index, EventKind::Burst { id, weapon: Weapon::Rail, at: from + line.scaled(share) });
        }
        if let Some((_, whose)) = shield {
            self.fended(whose, id, Weapon::Rail, index, to, way);
        }
        let damage = self.sped_up(index, damage);
        self.pass_line(index, from, line.scaled(end), Weapon::Rail.radius(), damage);
        self.hurt_drones_along(self.side(index), from, line.scaled(end), Fp::ZERO, damage);
        for victim in 0..self.crowd() {
            let unit = self.unit(victim);
            if unit.side == self.side(index) || !unit.alive {
                continue;
            }
            let fends = shield.is_some_and(|(_, whose)| whose == victim);
            let there = if fends { Some(end) } else { touch(from - unit.position, line, unit.size, Weapon::Rail.radius()) };
            let Some(there) = there.filter(|there| *there <= end) else { continue };
            let push = way.flat().normalized().scaled(push);
            self.sear(victim, index, Weapon::Rail, from + line.scaled(there), damage, impact, push);
        }
    }
}
