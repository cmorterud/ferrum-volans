//! A pack of small jets that leaves the shoulders, circles whoever its mech has locked and fires in turn. With
//! nothing locked it stays around its own mech. Anything that hits one of them brings it down, and an
//! afterburner leaves them all behind.

use crate::combat::{Weapon, lead, stray};
use crate::loadout::Slot;
use crate::math::{Fp, Vec2Fp, Vec3Fp, cos_sin, fp_int, mul, per_tick, ticks, wide_mul};
use crate::world::{EventKind, World};

/// Half the length of one, more or less.
const SIZE: Fp = fp_int(3);
/// Ticks before one that has just left can fire.
const CLEAR: u16 = 40;
/// They don't fire from further off than this.
const FIRES: Fp = fp_int(170);

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Drone {
    /// Never used twice in one game, nor by a projectile.
    pub id: u32,
    /// Whose it is, by its place in [`World::mechs`].
    pub owner: u8,
    /// Its place in the pack.
    pub seat: u8,
    pub target: Option<u8>,
    pub position: Vec3Fp,
    pub velocity: Vec3Fp,
    pub armor: Fp,
    /// Ticks since it left.
    pub age: u16,
}

impl World {
    /// One of the pack, up and out of its side's rack.
    pub(crate) fn launch_drone(&mut self, index: usize, slot: Slot) {
        let tuning = self.rigs[index].weapons[slot.mount()];
        let mech = &mut self.mechs[index];
        let mount = &mut mech.weapons[slot.mount()];
        mount.left -= 1;
        mount.next = ticks(tuning.drone_gap);
        let seat = mount.left as u8;
        let side = if seat.is_multiple_of(2) { Fp::ONE } else { Fp::NEG_ONE };
        let up = fp_int(14 + i32::from(seat / 2) * 2);
        let from = mech.place(side * 4, up, Fp::ZERO);
        let way = (mech.place(mul(side, Fp::lit("1.1")), Fp::ONE, Fp::lit("-0.3")) - mech.position).normalized();
        let velocity = way.scaled(fp_int(60)) + mech.velocity;
        let position = self.clear_of_walls(index, from);
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1);
        let armor = tuning.drone_armor;
        self.drones.push(Drone { id, owner: index as u8, seat, target: None, position, velocity, armor, age: 0 });
        self.tell(index, EventKind::Released { at: position });
    }

    /// Moves them all, and lets those fire whose turn it is.
    pub(crate) fn fly_drones(&mut self) {
        if self.drones.is_empty() {
            return;
        }
        let mut pack = std::mem::take(&mut self.drones);
        pack.retain_mut(|drone| {
            let owner = usize::from(drone.owner);
            if self.mechs[owner].has_lamp() {
                return self.hang_lamp(drone);
            }
            let tuning = self.rigs[owner].weapons[Slot::Shoulders.mount()];
            drone.age += 1;
            if !self.mechs[owner].alive() || drone.age >= ticks(tuning.drone_life) || drone.armor == 0 {
                self.tell(owner, EventKind::DroneDown { at: drone.position });
                return false;
            }
            let mech = &self.mechs[owner];
            let locked = mech.lock_target.filter(|_| mech.locked).or(drone.target);
            drone.target = locked.filter(|target| self.unit(usize::from(*target)).alive);
            self.steer(drone, owner);
            let count = tuning.drone_count.to_num::<u32>().max(1);
            let gap = u32::from(ticks(tuning.drone_fire).max(1));
            let turn = self.tick.is_multiple_of(gap) && self.tick / gap % count == u32::from(drone.seat);
            if let Some(target) = drone.target.filter(|_| turn && drone.age > CLEAR) {
                let unit = self.unit(usize::from(target));
                let (from, to) = (drone.position, lead(drone.position, &unit, tuning.drone_bolt));
                if (to - from).length() < FIRES && self.in_sight(from, unit.middle()) {
                    let way = stray((to - from).normalized(), tuning.drone_spread, drone.id ^ (self.tick << 8));
                    self.launch(owner, Slot::Shoulders, from + way.scaled(SIZE), way.scaled(tuning.drone_bolt));
                }
            }
            true
        });
        self.drones = pack;
    }

    /// Toward its place on the circle, as hard as it can.
    fn steer(&self, drone: &mut Drone, owner: usize) {
        let tuning = &self.rigs[owner].weapons[Slot::Shoulders.mount()];
        let around = self.unit(drone.target.map_or(owner, usize::from));
        let wide = if drone.target.is_some() { tuning.drone_circle } else { tuning.drone_circle / 2 };
        // Once round in five seconds.
        let angle = u32::from(drone.seat) * 0x1_0000 / tuning.drone_count.to_num::<u32>().max(1) + u32::from(drone.age) * 218;
        let (cos, sin) = cos_sin(angle as u16);
        let high = if drone.seat.is_multiple_of(2) { fp_int(14) } else { fp_int(28) };
        let place = around.middle() + Vec3Fp::up(high) + Vec3Fp::ZERO.with_flat(Vec2Fp::new(mul(cos, wide), mul(sin, wide)));
        let gap = place - drone.position;
        // It flies along with what it circles.
        let mut want = gap.scaled(Fp::lit("1.8")) + around.velocity;
        if want.length_squared() > wide_mul(tuning.drone_speed, tuning.drone_speed) {
            want = want.normalized().scaled(tuning.drone_speed);
        }
        let (change, most) = (want - drone.velocity, per_tick(tuning.drone_thrust));
        let change = if change.length() > most { change.normalized().scaled(most) } else { change };
        drone.velocity = drone.velocity + change;
        let way = drone.velocity.per_tick();
        if self.arena.first_touch_nearby(&self.props, drone.position, way.scaled(fp_int(3))).is_some() {
            // Over whatever is in its way.
            drone.velocity = Vec3Fp::up(tuning.drone_speed / 2);
            return;
        }
        drone.position = drone.position + way;
    }

    /// The first enemy drone that a line passes, and how far along it.
    pub(crate) fn drone_on(&self, side: u8, from: Vec3Fp, line: Vec3Fp, wide: Fp) -> Option<(Fp, usize)> {
        let near = SIZE + wide;
        let long = line.length().max(Fp::DELTA);
        let way = line.normalized();
        let touches = self.drones.iter().enumerate().filter_map(|(place, drone)| {
            let gap = drone.position - from;
            let along = gap.dot(way);
            let off = gap - way.scaled(along);
            let there = self.side(usize::from(drone.owner)) != side && along >= 0 && along <= long;
            (there && off.length_squared() < wide_mul(near, near)).then(|| (along / long, place))
        });
        touches.min()
    }

    pub(crate) fn hurt_drone(&mut self, place: usize, damage: Fp) {
        let drone = &mut self.drones[place];
        drone.armor = (drone.armor - damage).max(Fp::ZERO);
    }

    /// What burns or pierces everything on a line does that to drones, too.
    pub(crate) fn hurt_drones_along(&mut self, side: u8, from: Vec3Fp, line: Vec3Fp, damage: Fp) {
        if let Some((_, wreck)) = self.wreck_on(from, line, SIZE) {
            self.hurt_wreck(wreck, damage, usize::from(side));
        }
        for place in 0..self.drones.len() {
            let gap = self.drones[place].position - from;
            let (long, way) = (line.length(), line.normalized());
            let along = gap.dot(way).clamp(Fp::ZERO, long);
            let near = (gap - way.scaled(along)).length_squared() < wide_mul(SIZE, SIZE);
            if near && self.side(usize::from(self.drones[place].owner)) != side {
                self.hurt_drone(place, damage);
            }
        }
    }
}

impl Weapon {
    /// Whether what it fires goes on through something small that it destroys.
    pub(crate) fn goes_on(self) -> bool {
        matches!(self, Self::Cannon | Self::Ward)
    }
}
