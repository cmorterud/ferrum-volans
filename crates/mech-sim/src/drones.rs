//! A pack of small jets that leaves the shoulders and circles whoever its mech has locked. Every few seconds it flies
//! into a row in front of them, lights its sights, flashes and fires all at once. In the flash its aim stands still, so
//! that one dash then gets clear of the whole volley. With nothing locked it stays around its own mech. Anything that
//! hits one of them brings it down, and an afterburner leaves them all behind.

use crate::combat::{Weapon, lead, stray};
use crate::loadout::Slot;
use crate::math::{Fp, Vec2Fp, Vec3Fp, cos_sin, fp_int, mul, per_tick, ticks, wide_mul};
use crate::tuning::Tuning;
use crate::units::Unit;
use crate::world::{EventKind, World};

/// Half the length of one, more or less.
const SIZE: Fp = fp_int(3);
/// Nor from so near that nobody could get out of the way: one that is late for the row sits the volley out.
const FAIR: Fp = fp_int(50);
/// Metres from one to the next in the row, how far from the target the row is, and how high over it.
const APART: Fp = fp_int(10);
const ROW: Fp = fp_int(85);
const OVER: Fp = fp_int(16);
/// How far round from the line between the two mechs the row is, as a binary angle: 32 degrees.
const ASIDE: i32 = 5_825;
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
    /// Ticks until the pack fires. All of them count the same.
    pub clock: u16,
    /// Where it is going to shoot, from the flash until it does.
    pub sights: Option<Vec3Fp>,
}

/// What the pack is about to do to somebody.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Volley {
    /// It flies into a row and lights its sights.
    Row,
    /// It has flashed, and its aim stands still.
    Flash,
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
        let owner = index as u8;
        // The first one sets the time for all of them.
        let clock = self.drones.iter().find(|other| other.owner == owner).map_or(ticks(tuning.drone_fire), |other| other.clock);
        self.drones.push(Drone { id, owner, seat, target: None, position, velocity, armor, age: 0, clock, sights: None });
        self.tell(index, EventKind::Released { at: position });
    }

    /// Moves them all, and lets those fire whose turn it is.
    pub(crate) fn fly_drones(&mut self) {
        if self.drones.is_empty() {
            return;
        }
        let gathered = self.gathered();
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
            self.take_part(drone, owner, gathered >> owner & 1 == 1);
            true
        });
        self.drones = pack;
    }

    /// Whose packs are together around their targets, a bit for each. The others put off their volley.
    fn gathered(&self) -> u64 {
        let near = |drone: &&Drone| {
            drone.target.is_some_and(|target| {
                (self.unit(usize::from(target)).middle() - drone.position).length_squared() < wide_mul(FIRES, FIRES)
            })
        };
        (0..self.mechs.len().min(64)).fold(0, |bits, owner| {
            let pack = || self.drones.iter().filter(|drone| usize::from(drone.owner) == owner);
            let all = pack().count();
            bits | u64::from(all > 0 && pack().filter(near).count() * 2 > all) << owner
        })
    }

    /// Its part in the next volley: it counts down, takes aim in the flash and fires with the others.
    fn take_part(&mut self, drone: &mut Drone, owner: usize, gathered: bool) {
        let tuning = self.rigs[owner].weapons[Slot::Shoulders.mount()];
        let (row, flash) = (ticks(tuning.drone_row), ticks(tuning.drone_flash));
        // They go into the row together, or not yet.
        if drone.clock <= row.max(flash) + 1 && drone.clock > row.max(flash) && !gathered {
            return;
        }
        drone.clock = drone.clock.saturating_sub(1);
        if let Some(target) = drone.target.filter(|_| drone.clock == flash) {
            let mut unit = self.unit(usize::from(target));
            // Where they are bound to be when the shots get there, if they go on as they do.
            unit.position = unit.position + unit.velocity.scaled(tuning.drone_flash);
            let to = lead(drone.position, &unit, tuning.drone_bolt);
            let far = (to - drone.position).length();
            if far > FAIR && far < FIRES && self.in_sight(drone.position, unit.middle()) {
                let miss = tuning.drone_spread + self.misses_by(owner, unit.velocity);
                let way = stray((to - drone.position).normalized(), miss, drone.id.wrapping_mul(31) ^ (self.tick << 8));
                drone.sights = Some(drone.position + way.scaled(far));
            }
        }
        if drone.clock > 0 {
            return;
        }
        drone.clock = ticks(tuning.drone_fire).max(1);
        if let Some(to) = drone.sights.take() {
            let way = (to - drone.position).normalized();
            self.launch(owner, Slot::Shoulders, drone.position + way.scaled(SIZE), way.scaled(tuning.drone_bolt));
        }
    }

    /// What the pack that this drone belongs to is about to do, if it has somebody to do it to.
    pub fn volley(&self, drone: &Drone) -> Option<Volley> {
        let mech = &self.mechs[usize::from(drone.owner)];
        let own = &self.rigs[usize::from(drone.owner)].weapons[Slot::Shoulders.mount()];
        if drone.target.is_none() || mech.has_lamp() {
            return None;
        }
        if drone.sights.is_some() {
            return Some(Volley::Flash);
        }
        (drone.clock <= ticks(own.drone_row)).then_some(Volley::Row)
    }

    /// Toward its place on the circle or in the row, as hard as it can.
    fn steer(&self, drone: &mut Drone, owner: usize) {
        let tuning = &self.rigs[owner].weapons[Slot::Shoulders.mount()];
        let around = self.unit(drone.target.map_or(owner, usize::from));
        let wide = if drone.target.is_some() { tuning.drone_circle } else { tuning.drone_circle / 2 };
        // Once round in five seconds.
        let angle = u32::from(drone.seat) * 0x1_0000 / tuning.drone_count.to_num::<u32>().max(1) + u32::from(drone.age) * 218;
        let (cos, sin) = cos_sin(angle as u16);
        let high = if drone.seat.is_multiple_of(2) { fp_int(14) } else { fp_int(28) };
        let circling = around.middle() + Vec3Fp::up(high) + Vec3Fp::ZERO.with_flat(Vec2Fp::new(mul(cos, wide), mul(sin, wide)));
        let in_row = self.volley(drone).is_some();
        let place = if in_row { self.place_in_the_row(drone, owner, &around, tuning) } else { circling };
        // They hurry to be in it, or some would fire from behind.
        let (speed, thrust) =
            if in_row { (tuning.drone_speed * 2, tuning.drone_thrust * 4) } else { (tuning.drone_speed, tuning.drone_thrust) };
        let gap = place - drone.position;
        // It flies along with what it circles.
        let mut want = gap.scaled(if in_row { fp_int(4) } else { Fp::lit("1.8") }) + around.velocity;
        if want.length_squared() > wide_mul(speed, speed) {
            want = want.normalized().scaled(speed);
        }
        let (change, most) = (want - drone.velocity, per_tick(thrust));
        let change = if change.length() > most { change.normalized().scaled(most) } else { change };
        drone.velocity = drone.velocity + change;
        let way = drone.velocity.per_tick();
        if self.first_touch_nearby(drone.position, way.scaled(fp_int(3))).is_some() {
            // Over whatever is in its way.
            drone.velocity = Vec3Fp::up(tuning.drone_speed / 2);
            return;
        }
        drone.position = drone.position + way;
    }

    /// In front of its target and to one side of its own mech, so that whoever fights that mech sees it, and side by side
    /// with the others. The next volley comes from the other side.
    fn place_in_the_row(&self, drone: &Drone, owner: usize, target: &Unit, tuning: &Tuning) -> Vec3Fp {
        let to_owner = (self.mechs[owner].position - target.position).flat();
        let ahead = if to_owner == Vec2Fp::ZERO { Vec2Fp::new(Fp::ONE, Fp::ZERO) } else { to_owner.normalized() };
        // The same number for all of them until they have fired.
        let volley = (self.tick + u32::from(drone.clock)) / u32::from(ticks(tuning.drone_fire).max(1));
        let (cos, sin) = cos_sin(if volley.is_multiple_of(2) { ASIDE } else { -ASIDE } as u16);
        let way = Vec2Fp::new(mul(ahead.x, cos) + mul(ahead.z, sin), mul(ahead.z, cos) - mul(ahead.x, sin));
        let seat = Fp::from_num(i32::from(drone.seat) * 2 + 1) / 2 - tuning.drone_count / 2;
        let beside = Vec2Fp::new(-way.z, way.x).scaled(mul(APART, seat));
        target.middle() + Vec3Fp::up(OVER).with_flat(way.scaled(ROW) + beside)
    }

    /// Whether a pack has taken aim at this unit and is about to fire.
    pub(crate) fn about_to_be_volleyed(&self, unit: usize) -> bool {
        self.drones.iter().any(|drone| drone.sights.is_some() && drone.target == Some(unit as u8))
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

    /// What burns or pierces everything on a line does that to drones, too, and all the more if it is `half` so wide.
    pub(crate) fn hurt_drones_along(&mut self, side: u8, from: Vec3Fp, line: Vec3Fp, half: Fp, damage: Fp) {
        let half = half.max(SIZE);
        if let Some((_, wreck)) = self.wreck_on(from, line, half) {
            self.hurt_wreck(wreck, damage, usize::from(side));
        }
        for place in 0..self.drones.len() {
            let gap = self.drones[place].position - from;
            let (long, way) = (line.length(), line.normalized());
            let along = gap.dot(way).clamp(Fp::ZERO, long);
            let near = (gap - way.scaled(along)).length_squared() < wide_mul(half, half);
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
