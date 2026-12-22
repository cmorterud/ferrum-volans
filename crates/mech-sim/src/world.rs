//! The whole simulated state and its one operation: step.

use crate::arena::Arena;
use crate::combat::{Projectile, Weapon};
use crate::math::{Fp, Vec2Fp, Vec3Fp};
use crate::mech::{Buttons, Input, Mech, Part, Weapons};
use crate::props::{Ground, PropState};
use crate::tuning::Tuning;
use std::sync::Arc;

/// Something that happened during a step, for effects and sound. Never read by the simulation.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Event {
    /// Which mech, by its place in [`World::mechs`].
    pub mech: usize,
    pub kind: EventKind,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum EventKind {
    Jumped,
    Landed {
        speed: Fp,
    },
    QuickBoost {
        direction: Vec2Fp,
    },
    /// A launch, with how full the charge was.
    Afterburner {
        charge: Fp,
    },
    /// An afterburner ended against something, losing this much speed.
    HitWall {
        speed: Fp,
    },
    Burnout,
    Recovered,
    /// This mech finished a lock on another.
    LockedOn {
        target: usize,
    },
    /// This mech's cannon began to glow, and fires when it is done.
    CannonWindup,
    /// This mech fired. The projectile is in [`World::projectiles`] under this id from now until
    /// a `Hit` or `Burst` names it.
    Launched {
        id: u32,
        weapon: Weapon,
        at: Vec3Fp,
        direction: Vec3Fp,
    },
    /// This mech was struck by a projectile, which is gone.
    Hit {
        id: u32,
        weapon: Weapon,
        at: Vec3Fp,
        part: Part,
        damage: Fp,
        by: usize,
    },
    /// This mech's projectile ended on a wall or the ground, or in the air at the end of its flight.
    Burst {
        id: u32,
        weapon: Weapon,
        at: Vec3Fp,
    },
    /// This mech was caught by a burst that didn't strike it.
    Blasted {
        damage: Fp,
        by: usize,
    },
    Staggered,
    Destroyed {
        by: usize,
    },
    Respawned,
    /// This mech damaged a prop without breaking it.
    PropHit {
        prop: usize,
        at: Vec3Fp,
    },
    /// This mech broke a prop, by shooting it, running into it or setting off something near it.
    /// `at` is the middle of the prop and `way` the velocity of what broke it.
    PropBroken {
        prop: usize,
        at: Vec3Fp,
        way: Vec3Fp,
    },
}

/// Cloning copies everything that changes; the arena is shared.
#[derive(Clone, Debug)]
pub struct World {
    pub tick: u32,
    pub tuning: Tuning,
    pub arena: Arc<Arena>,
    pub mechs: Vec<Mech>,
    /// How each of the arena's props is doing, in the arena's order.
    pub props: Vec<PropState>,
    /// Everything in flight, oldest first.
    pub projectiles: Vec<Projectile>,
    pub(crate) next_id: u32,
    /// What the last step did.
    pub events: Vec<Event>,
}

impl World {
    /// One mech at each of the arena's first `mechs` spawns.
    pub fn new(arena: Arena, tuning: Tuning, mechs: usize) -> Self {
        let mechs = arena.spawns.iter().take(mechs).map(|&(at, yaw)| Mech::new(at, yaw, &tuning)).collect();
        let props = vec![PropState::default(); arena.props().len()];
        Self { tick: 0, tuning, arena: Arc::new(arena), mechs, props, projectiles: Vec::new(), next_id: 0, events: Vec::new() }
    }

    /// Advances 1/60 s. `inputs` has one entry per mech, in order.
    pub fn step(&mut self, inputs: &[Input]) {
        assert_eq!(inputs.len(), self.mechs.len(), "one input per mech");
        self.events.clear();
        let before: Vec<Vec3Fp> = self.mechs.iter().map(|mech| mech.position).collect();
        let mut smashed = Vec::new();
        for (index, (mech, &input)) in self.mechs.iter_mut().zip(inputs).enumerate() {
            if mech.alive() {
                let input = if mech.stagger_ticks > 0 { staggered(input) } else { input };
                let mut ground = Ground::new(&self.arena, &mut self.props, &self.tuning);
                mech.step(input, &self.tuning, &mut ground, |kind| self.events.push(Event { mech: index, kind }));
                smashed.extend(ground.smashed.into_iter().map(|(prop, way)| (prop, way, index)));
            }
        }
        for (prop, way, by) in smashed {
            self.break_prop(prop, way, by);
        }
        self.burn_fuses();
        self.fight(inputs, &before);
        self.tick += 1;
    }

    pub(crate) fn tell(&mut self, mech: usize, kind: EventKind) {
        self.events.push(Event { mech, kind });
    }

    /// One number for everything that can change a later step. Two machines that agree on it
    /// agree on the game.
    pub fn checksum(&self) -> u64 {
        let mut sum = Checksum::new();
        sum.add(i64::from(self.tick));
        for param in Tuning::PARAMS {
            sum.fp(param.get(&self.tuning));
        }
        sum.add(i64::from(self.next_id));
        for projectile in &self.projectiles {
            let Projectile { id, weapon, owner, target, committed, position, velocity, age } = projectile;
            sum.add(i64::from(*committed));
            sum.add(i64::from(*id));
            sum.add(*weapon as i64);
            sum.add(i64::from(*owner));
            sum.add(target.map_or(-1, i64::from));
            sum.vec3(*position);
            sum.vec3(*velocity);
            sum.add(i64::from(*age));
        }
        for PropState { damage, broken, fuse, lit_by } in &self.props {
            sum.fp(*damage);
            sum.add(i64::from(*broken) << 32 | i64::from(*fuse) << 8 | i64::from(*lit_by));
        }
        for mech in &self.mechs {
            // Taken apart by name, so that a new field does not compile until it is added here.
            let Mech {
                position,
                velocity,
                aim_yaw,
                aim_pitch,
                body_yaw,
                grounded,
                boosting,
                hovering,
                climbing,
                thrust,
                energy,
                burnout,
                quick_direction,
                quick_windup,
                quick_ticks,
                quick_cooldown,
                charging,
                charge,
                burn_ticks,
                burn_yaw,
                burn_pitch,
                coasting,
                landing_ticks,
                armor,
                part_damage,
                impact,
                stagger_ticks,
                down_ticks,
                kills,
                lock_target,
                lock,
                locked,
                weapons,
                quick_pressed,
                jump_pressed,
                ledge_grace,
                climb_wait,
                regen_wait,
                held,
            } = mech;
            let Weapons {
                cannon_wait,
                cannon_windup,
                missile_wait,
                missiles_left,
                missile_next,
                plasma_wait,
                waves_left,
                wave_next,
            } = weapons;
            sum.vec3(*position);
            sum.vec3(*velocity);
            sum.fp(*energy);
            sum.fp(*thrust);
            sum.fp(*charge);
            sum.fp(*armor);
            sum.fp(*impact);
            sum.fp(*lock);
            for damage in part_damage {
                sum.fp(*damage);
            }
            sum.add(lock_target.map_or(-1, i64::from));
            sum.fp(quick_direction.x);
            sum.fp(quick_direction.z);
            sum.add(i64::from(*aim_pitch));
            sum.add(i64::from(*burn_pitch));
            for flag in [grounded, boosting, hovering, climbing, burnout, charging, coasting, locked] {
                sum.add(i64::from(*flag));
            }
            for value in [
                aim_yaw,
                body_yaw,
                quick_windup,
                quick_ticks,
                quick_cooldown,
                burn_ticks,
                burn_yaw,
                landing_ticks,
                quick_pressed,
                jump_pressed,
                ledge_grace,
                climb_wait,
                regen_wait,
                stagger_ticks,
                down_ticks,
                kills,
                cannon_wait,
                cannon_windup,
                missile_wait,
                missiles_left,
                missile_next,
                plasma_wait,
                waves_left,
                wave_next,
            ] {
                sum.add(i64::from(*value));
            }
            sum.add(i64::from(held.0));
        }
        sum.0
    }
}

/// What a reeling mech makes of its orders: only a quick boost still works.
fn staggered(input: Input) -> Input {
    Input { buttons: Buttons(input.buttons.0 & Buttons::QUICK_BOOST.0), ..input }
}

/// FNV-1a, a byte at a time. Small, and pinned here so that no library update can change it.
struct Checksum(u64);

impl Checksum {
    fn new() -> Self {
        Self(0xCBF2_9CE4_8422_2325)
    }

    fn add(&mut self, value: i64) {
        for byte in value.to_le_bytes() {
            self.0 = (self.0 ^ u64::from(byte)).wrapping_mul(0x0100_0000_01B3);
        }
    }

    fn fp(&mut self, value: Fp) {
        self.add(i64::from(value.to_bits()));
    }

    fn vec3(&mut self, value: Vec3Fp) {
        self.fp(value.x);
        self.fp(value.y);
        self.fp(value.z);
    }
}
