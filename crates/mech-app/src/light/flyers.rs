//! The light mechs that never stand on the ground: Skate, which hangs under two fans, and Garfish and Grouper, which fly
//! in open space. How each is held in the air, and how it comes down.
//!
//! None of them walks, so nothing here has to do with feet. A flier leans into the way it goes, its legs swing after it,
//! and it points its gun with both arms while its head stays level. Each tells what it is about to do by how it is held:
//! a Skate rears up before it dives, a Garfish stretches out along its gun, and a Grouper leans back behind its own.
//!
//! The models are those of `art/blender/flyers.py`, which has the same joints.

use super::falls::{Around, Blow, Cue};
use super::{Build, Doing, Drawn, PIECES, Stance, slot};
use bevy::prelude::*;
use mech_art::fx::Dice;
use mech_art::light_mechs::Models;
use mech_sim::TroopKind;
use std::f32::consts::TAU;

/// What one looks like from its joints. Heights are from its soles, as it was built: standing straight.
pub struct Shape {
    pub name: &'static str,
    /// What it leans about, and how high that is over the place where the simulation has it.
    core: f32,
    middle: f32,
    shoulders: f32,
    neck: f32,
    /// Its right hip: how far to the side, and how high.
    hip: Vec2,
    thigh: f32,
    /// The end of its gun, from between its shoulders.
    end: Vec3,
    /// The middle of its right fan.
    fan: Option<Vec3>,
    /// Its engines on the right side: the piece each is on, where its mouth is from that one's joint, and which way it blows.
    engines: &'static [(usize, Vec3, Vec3)],
    manner: Manner,
}

/// How one carries itself.
struct Manner {
    /// How far it leans forward as it hangs in place, and how much farther at full speed, in radians.
    lean: [f32; 2],
    /// How far it rolls toward where it goes sideways, and how far it turns that way.
    roll: f32,
    turn: f32,
    /// How far it leans just before it fires.
    ready: f32,
    /// How fast it goes from one way of holding itself to another. A heavy one takes long.
    ease: f32,
    /// How far down its gun points while it has no use for it.
    rests: f32,
    /// How far the thigh and the shin of each leg are bent back, left and right.
    legs: [[f32; 2]; 2],
    /// The same at full speed.
    fast: [f32; 2],
    /// How far a shot of its own throws it back, in meters.
    recoil: f32,
}

const SKATE: Shape = Shape {
    name: "skate",
    core: 7.35,
    middle: 5.8,
    shoulders: 9.8,
    neck: 10.5,
    hip: Vec2::new(0.805, 6.51),
    thigh: 2.625,
    end: Vec3::new(0.49, -1.73, -4.86),
    fan: Some(Vec3::new(4.27, 10.64, 1.12)),
    engines: &[],
    manner: Manner {
        lean: [0.6, 0.35],
        roll: 0.42,
        turn: 0.0,
        ready: 0.12,
        ease: 4.5,
        rests: 0.25,
        legs: [[-0.35, 1.05], [0.14, 0.49]],
        fast: [0.2, 0.2],
        recoil: 0.12,
    },
};

const GARFISH: Shape = Shape {
    name: "garfish",
    core: 7.77,
    middle: 7.0,
    shoulders: 10.434,
    neck: 11.1,
    hip: Vec2::new(0.74, 6.956),
    thigh: 2.997,
    end: Vec3::new(1.85, 0.0, -9.25),
    fan: None,
    engines: &[
        (slot::SHINS, Vec3::new(0.0, -4.25, 0.0), Vec3::NEG_Y),
        (slot::HULL, Vec3::new(0.56, -2.5, 1.6), Vec3::new(0.1, -0.94, 0.33)),
    ],
    manner: Manner {
        lean: [0.55, 0.5],
        roll: 0.75,
        turn: 0.7,
        ready: 0.95,
        ease: 9.0,
        rests: 0.45,
        legs: [[-0.6, 1.08], [0.17, 0.21]],
        fast: [0.12, 0.1],
        recoil: 0.7,
    },
};

const GROUPER: Shape = Shape {
    name: "grouper",
    core: 9.03,
    middle: 8.9,
    shoulders: 11.524,
    neck: 12.384,
    hip: Vec2::new(1.376, 6.88),
    thigh: 2.752,
    end: Vec3::new(1.12, -2.93, -9.93),
    fan: None,
    engines: &[
        (slot::SHINS, Vec3::new(0.0, -4.65, 0.0), Vec3::NEG_Y),
        (slot::HULL, Vec3::new(2.03, -2.4, 5.2), Vec3::new(0.09, -0.44, 0.89)),
    ],
    manner: Manner {
        lean: [0.16, 0.25],
        roll: 0.2,
        turn: 0.0,
        ready: -0.1,
        ease: 2.2,
        rests: 0.12,
        legs: [[-0.42, 0.8], [-0.16, 0.7]],
        fast: [0.25, 0.4],
        recoil: 1.3,
    },
};

pub fn shape(kind: TroopKind) -> Option<&'static Shape> {
    match kind {
        TroopKind::Skate => Some(&SKATE),
        TroopKind::Garfish => Some(&GARFISH),
        TroopKind::Grouper => Some(&GROUPER),
        _ => None,
    }
}

/// How fast a rotor turns, in radians a second. A pair of blades is then never where another was a frame ago.
const ROTOR: f32 = 34.0;
/// The most a gun is turned down and up.
const AIMS: [f32; 2] = [-1.3, 0.9];

/// How a flier is held, carried from frame to frame.
#[derive(Clone, Copy, Default)]
pub struct Flight {
    lean: f32,
    roll: f32,
    turn: f32,
    /// How far its legs are swung back and to the right of where they would hang, and how fast that grows.
    swing: Vec2,
    swings: Vec2,
    /// Its velocity a moment ago.
    late: Vec3,
    /// 0 hangs in place, and 1 goes as fast as it can.
    pace: f32,
    /// 1 points its gun at somebody, and that far up.
    holds: f32,
    aim: f32,
    /// How far its fans lean forward, and how far their rotors have turned.
    tilt: f32,
    spin: f32,
    /// How hard its engines push.
    pub push: f32,
    clock: f32,
    begun: bool,
}

/// What a flier has besides what any light mech does.
pub struct Airborne {
    /// It comes down at its target.
    pub dives: bool,
    /// Its last shot, from 1 to 0, and how far a hit makes it lean.
    pub kick: f32,
    pub hit: Vec2,
}

impl Flight {
    pub fn step(&mut self, shape: &Shape, doing: &Doing, air: &Airborne, seconds: f32) {
        let manner = &shape.manner;
        let going = doing.going / doing.top.max(1.0);
        let slow = |rate: f32| 1.0 - (-rate * seconds).exp();
        let (ahead, aside) = ((-going.z).clamp(-1.0, 1.0), going.x.clamp(-1.0, 1.0));
        let busy = doing.winding || air.dives || air.kick > 0.3;
        if !self.begun {
            (self.late, self.lean, self.begun) = (doing.going, manner.lean[0], true);
        }
        let mut want = Vec3::new(manner.lean[0] + manner.lean[1] * ahead, manner.roll * aside, manner.turn * -aside);
        if air.dives {
            want = Vec3::new(1.2, 0.0, 0.0);
        } else if doing.winding {
            want = Vec3::new(manner.ready, want.y * 0.3, 0.0);
        } else if doing.parked {
            want = Vec3::new(0.15, 0.0, 0.0);
        }
        // Going up it straightens, and going down it leans over more.
        want.x -= if air.dives { 0.0 } else { 0.35 * going.y.clamp(-1.0, 1.0) };
        let ease = slow(manner.ease * if busy { 1.4 } else { 1.0 });
        self.lean += (want.x - self.lean) * ease;
        self.roll += (want.y - self.roll) * ease;
        self.turn += (want.z - self.turn) * ease;
        self.pace += (going.length().min(1.2) - self.pace) * ease;
        // Its legs are heavy, so they come after it whenever it changes its mind.
        let drawn = doing.going - self.late;
        self.late += drawn * slow(5.0);
        let pull = Vec2::new(-drawn.z, -drawn.x) * 0.011 - Vec2::X * 0.4 * air.kick * manner.recoil.min(1.0);
        let seconds = seconds.min(0.05);
        self.swings += ((pull - self.swing) * 46.0 - self.swings * 6.0) * seconds;
        self.swing = (self.swing + self.swings * seconds).clamp(Vec2::splat(-0.7), Vec2::splat(0.7));
        self.holds += (if busy { 1.0 } else { 0.0 } - self.holds) * slow(8.0);
        self.aim += (doing.nod.clamp(AIMS[0], AIMS[1]) - self.aim) * slow(9.0);
        let tilt = if air.dives { 0.95 } else { 0.2 + 0.4 * ahead };
        self.tilt += (tilt - self.tilt) * slow(5.0);
        let faster = if doing.parked { 0.0 } else { 1.0 + 0.25 * going.y - 0.3 * self.holds * f32::from(u8::from(air.dives)) };
        self.spin = (self.spin + ROTOR * faster * seconds).rem_euclid(TAU);
        let push = if doing.parked { 0.0 } else { (0.25 + drawn.length() / doing.top.max(1.0) * 1.6 + 0.5 * self.pace).min(1.3) };
        self.push += (push - self.push) * slow(12.0);
        self.clock = (self.clock + seconds).rem_euclid(60.0);
    }

    /// Where its pieces are. `frame` is where the simulation has it, and the way it faces.
    pub fn at(&self, shape: &Shape, frame: Transform, air: &Airborne) -> Stance {
        let (x, y, z) = (Quat::from_rotation_x, Quat::from_rotation_y, Quat::from_rotation_z);
        let manner = &shape.manner;
        let shoved = Vec3::new(air.hit.x, 0.0, air.hit.y);
        let struck = Quat::from_scaled_axis(Vec3::Y.cross(shoved));
        let banked = struck * y(self.turn) * z(-self.roll);
        let body = banked * x(0.12 * air.kick * manner.recoil - self.lean);
        // It is never quite still.
        let bob = Vec3::new((self.clock * 1.1).sin() * 0.25, (self.clock * 1.7).sin() * 0.35, 0.0) * (1.0 - self.holds);
        let core = Vec3::Y * shape.middle + bob + shoved * 2.6 + Vec3::Z * manner.recoil * air.kick;
        let on_body = |at: Vec3| core + body * (at - Vec3::Y * shape.core);
        let place = |translation: Vec3, rotation: Quat| frame * Transform { translation, rotation, scale: Vec3::ONE };
        let shoulders = on_body(Vec3::Y * shape.shoulders);
        let mut places = [place(shoulders, body); PIECES];
        places[slot::HEAD] =
            place(on_body(Vec3::Y * shape.neck), struck * y(self.turn * 0.3) * z(-self.roll * 0.5) * x(self.aim * 0.6));
        // Its arms turn about its shoulders and roll with them, but the gun goes exactly where it is aimed.
        let rests = banked * x(-manner.rests);
        let way = x(self.aim) * Vec3::NEG_Z;
        let near = z(-self.roll) * x(self.aim);
        let aimed = Quat::from_rotation_arc(near * Vec3::NEG_Z, way) * near;
        places[slot::GUN] = place(shoulders, rests.slerp(aimed, self.holds * self.holds * (3.0 - 2.0 * self.holds)));
        let fast = (self.pace * 1.2 - 0.2).clamp(0.0, 1.0) * (1.0 - self.holds);
        let fast = if air.dives { 1.0 } else { fast };
        for (leg, side) in [-1.0_f32, 1.0].into_iter().enumerate() {
            let sways = (self.clock * 2.3 + side).sin() * 0.05;
            let bend = |joint: usize| manner.legs[leg][joint] + (manner.fast[joint] - manner.legs[leg][joint]) * fast;
            let hip = body * z(side * 0.08 + self.swing.y) * x(-(bend(0) + self.swing.x + sways));
            let at = on_body(shape.hip.extend(0.0) * Vec3::new(side, 1.0, 1.0));
            let knee = hip * x(-(bend(1) + self.swing.x * 0.8).max(0.0));
            places[slot::THIGHS + leg] = place(at, hip);
            places[slot::SHINS + leg] = place(at + hip * Vec3::NEG_Y * shape.thigh, knee);
            if let Some(fan) = shape.fan {
                let hub = on_body(fan * Vec3::new(side, 1.0, 1.0));
                let level = struck * z(-self.roll * 0.6) * x(-self.tilt);
                places[slot::FANS + leg] = place(hub, level);
                places[slot::ROTORS + leg] = place(hub, level * y(self.spin * side));
            }
        }
        Stance(places)
    }
}

impl Shape {
    /// How high over its place its gun is as it aims.
    pub fn gun_height(&self) -> f32 {
        self.middle + (self.shoulders - self.core) * 0.8 + self.end.y
    }

    /// The end of its gun in the world.
    pub fn gun_end(&self, stance: &Stance) -> Vec3 {
        // A little before it, or the muzzle would hide half of what glows there.
        stance.0[slot::GUN].transform_point(self.end + Vec3::NEG_Z * 0.5)
    }

    /// The mouth of every engine in the world, and which way it blows.
    pub fn engines(&self, stance: &Stance) -> impl Iterator<Item = (Vec3, Vec3)> {
        self.engines.iter().flat_map(move |&(on, at, way)| {
            [-1.0, 1.0].into_iter().enumerate().map(move |(leg, side)| {
                let place = stance.0[if on == slot::HULL { on } else { on + leg }];
                let mirror = Vec3::new(side, 1.0, 1.0);
                (place.transform_point(at * mirror), place.rotation * (way * mirror))
            })
        })
    }

    /// What it is put together from, and what is known of those pieces.
    pub fn pieces(&self, models: &Models, build: &mut Build) -> Vec<Drawn> {
        let name = self.name;
        let all = [
            (slot::HULL, false, format!("{name}_hull")),
            (slot::HEAD, false, format!("{name}_head")),
            (slot::HEAD, true, format!("{name}_eyes")),
            (slot::GUN, false, format!("{name}_gun")),
            (slot::GUN, true, format!("{name}_charge")),
            (slot::THIGHS, false, format!("{name}_thigh_L")),
            (slot::THIGHS + 1, false, format!("{name}_thigh_R")),
            (slot::SHINS, false, format!("{name}_shin_L")),
            (slot::SHINS + 1, false, format!("{name}_shin_R")),
            (slot::FANS, false, format!("{name}_fan")),
            (slot::FANS + 1, false, format!("{name}_fan")),
            (slot::ROTORS, false, format!("{name}_rotor")),
            (slot::ROTORS + 1, false, format!("{name}_rotor")),
        ];
        (build.boxes, build.corners) = ([None; PIECES], default());
        let pieces = all.into_iter().filter_map(|(slot, lit, name)| {
            let model = models.piece(&name)?;
            if !lit {
                build.boxes[slot] = Some(model.bounds);
                build.corners[slot].clone_from(&model.corners);
            }
            Some(Drawn { slot, lit, plain: false, mesh: model.mesh.clone(), shadow: model.shadow.clone() })
        });
        pieces.collect()
    }
}

/// One that has been shot down and hasn't burst yet.
pub struct Wreck {
    shape: &'static Shape,
    flight: Flight,
    /// Where the simulation has it, or would.
    pub at: Vec3,
    pub velocity: Vec3,
    /// How it is turned about its middle, and how it tumbles.
    turn: Quat,
    spin: Vec3,
    age: f32,
    /// When it bursts by itself, if the simulation doesn't say when.
    fuse: Option<f32>,
    /// The simulation says now.
    pub bursts: bool,
    /// The side whose fan was shot off, or whose engine still burns: -1 or 1. And where that fan is, from where it broke.
    side: f32,
    fan: Option<Loose>,
    puff: f32,
}

struct Loose {
    hub: Transform,
    velocity: Vec3,
    spin: Vec3,
}

/// Falling as fast as it really would makes them look small, as in falls.rs.
const GRAVITY: f32 = 24.0;

impl Wreck {
    /// `told` is whether the simulation says when it bursts.
    pub fn new(
        (shape, flight): (&'static Shape, Flight),
        blow: Blow,
        frame: Transform,
        velocity: Vec3,
        told: bool,
        dice: &mut Dice,
        cues: &mut Vec<Cue>,
    ) -> Self {
        let side = if dice.unit() < 0.5 { -1.0 } else { 1.0 };
        let middle = frame.translation + Vec3::Y * shape.middle;
        cues.push(Cue::Blast { at: middle, size: 4.2 });
        cues.push(Cue::Shards { at: middle, velocity: velocity * 0.4 + blow.way * 16.0, count: 4 });
        let spin = match shape.name {
            // The fan that is left drives it round.
            "skate" => Vec3::new(dice.range(-0.8, 0.8), side * dice.range(6.0, 8.5), dice.range(-0.6, 0.6)),
            "garfish" => (Vec3::Y.cross(blow.way) + dice.ball() * 0.8) * dice.range(3.0, 5.5),
            _ => Vec3::Y.cross(blow.way) * 0.7 + dice.ball() * 0.3,
        };
        Self {
            shape,
            flight,
            at: frame.translation,
            velocity: if told { velocity } else { velocity * 0.75 + blow.way * 12.0 },
            turn: frame.rotation,
            spin,
            age: 0.0,
            fuse: (!told).then(|| dice.range(0.8, 1.5)),
            bursts: false,
            side,
            fan: None,
            puff: 0.0,
        }
    }

    /// Whether what is left of it is to come apart now.
    pub fn is_over(&self, left: Option<f32>) -> bool {
        self.bursts || self.fuse.is_some_and(|fuse| self.age > fuse) || self.age > 4.0 || left.is_some_and(|left| left < 1.0)
    }

    /// The middle of it, and how hard it bursts.
    pub fn burst(&self) -> (Vec3, f32) {
        (self.at + Vec3::Y * self.shape.middle, if self.shape.name == "grouper" { 1.6 } else { 1.0 })
    }

    pub fn step(&mut self, seconds: f32, around: &Around, cues: &mut Vec<Cue>) -> Stance {
        self.age += seconds;
        self.puff -= seconds;
        let (shape, grows) = (self.shape, (self.age / 0.35).min(1.0));
        let puffs = self.puff < 0.0;
        if puffs {
            self.puff = 0.05;
        }
        self.turn = (Quat::from_scaled_axis(self.spin * grows * seconds) * self.turn).normalize();
        // It hangs limp: the arms come off the aim, and the legs go wherever it turns.
        let flight = &mut self.flight;
        flight.holds *= (-5.0 * seconds).exp();
        flight.swing = Vec2::new((self.age * 7.0).sin() * 0.45 + 0.2, (self.age * 5.0).cos() * 0.3) * grows;
        flight.spin = (flight.spin + ROTOR * 1.3 * seconds).rem_euclid(TAU);
        if self.fuse.is_some() {
            if !around.weightless {
                self.velocity.y -= GRAVITY * seconds;
            }
            self.at += self.velocity * seconds;
        }
        let middle = self.at + Vec3::Y * shape.middle;
        let frame = Transform::from_translation(middle - self.turn * Vec3::Y * shape.middle).with_rotation(self.turn);
        let air = Airborne { dives: false, kick: 0.0, hit: Vec2::ZERO };
        let mut stance = self.flight.at(shape, frame, &air);
        let leg = usize::from(self.side > 0.0);
        match shape.name {
            "skate" => {
                let hub = stance.0[slot::FANS + leg];
                let loose = self.fan.get_or_insert_with(|| Loose {
                    hub,
                    velocity: self.velocity * 0.7 + hub.rotation * Vec3::new(self.side * 12.0, 22.0, 0.0),
                    spin: hub.rotation * Vec3::new(5.0, 9.0, self.side * -6.0),
                });
                loose.velocity.y -= if around.weightless { 0.0 } else { GRAVITY * seconds };
                loose.hub.translation += loose.velocity * seconds;
                loose.hub.rotation = (Quat::from_scaled_axis(loose.spin * seconds) * loose.hub.rotation).normalize();
                if let Some((out, deep)) = (around.way_out)(loose.hub.translation) {
                    loose.hub.translation += out * deep;
                    loose.velocity = (loose.velocity - out * loose.velocity.dot(out) * 1.4) * 0.6;
                    loose.spin *= 0.6;
                }
                stance.0[slot::FANS + leg] = loose.hub;
                stance.0[slot::ROTORS + leg] = loose.hub;
                if puffs {
                    // From where the fan was.
                    let stump = hub.translation.lerp(stance.0[slot::HULL].translation, 0.45);
                    cues.push(Cue::Smoke { at: stump, velocity: self.velocity * 0.15, size: 3.0 });
                    cues.push(Cue::Fire { at: stump, size: 1.8 });
                }
            }
            "garfish" => {
                // One leg still burns, and pushes it round.
                let shin = stance.0[slot::SHINS + leg];
                let (at, along) = (shin.transform_point(shape.engines[0].1), shin.rotation * Vec3::NEG_Y);
                self.velocity -= along * 70.0 * seconds;
                if puffs {
                    cues.extend([0.8, 2.4].map(|far| Cue::Fire { at: at + along * far, size: 2.2 - 0.4 * far }));
                    cues.push(Cue::Smoke { at: at + along * 3.0, velocity: self.velocity * 0.15 + along * 12.0, size: 2.0 });
                }
            }
            _ => {
                // Its tanks have been hit, and blow off before they burst.
                let hull = stance.0[slot::HULL];
                if puffs {
                    for (side, way) in [(-1.0, Vec3::new(-0.8, 0.9, 0.3)), (1.0, Vec3::new(0.5, 0.7, 0.9))] {
                        let (tank, way) = (hull.transform_point(Vec3::new(side * 3.5, 1.4, 0.6)), hull.rotation * way);
                        cues.extend([1.5, 4.0, 6.5].map(|far| Cue::Fire { at: tank + way * far * grows, size: 1.6 + 0.25 * far }));
                        cues.push(Cue::Smoke { at: tank + way * 5.0, velocity: way * 20.0, size: 2.6 });
                    }
                    cues.push(Cue::Fire { at: hull.transform_point(Vec3::new(0.0, -1.0, 3.0)), size: 3.2 });
                }
            }
        }
        stance
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KINDS: [TroopKind; 3] = [TroopKind::Skate, TroopKind::Garfish, TroopKind::Grouper];

    fn flying(going: Vec3) -> Doing {
        Doing { going, top: 100.0, grounded: false, winding: false, nod: -0.4, in_space: true, parked: false }
    }

    fn calm() -> Airborne {
        Airborne { dives: false, kick: 0.0, hit: Vec2::ZERO }
    }

    /// Where the simulation has the end of its gun: right, up and ahead.
    fn muzzle(kind: TroopKind) -> Vec3 {
        use mech_sim::{Arena, Loadout, Tuning, World};
        let mut world = World::for_battle(Arena::flat(500), Tuning::default(), [&[Loadout::default()], &[]], 1);
        world.enlist(0, kind);
        let troop = &world.battle.as_ref().unwrap().troops[0];
        let from = crate::sim::vec3(troop.muzzle()) - crate::sim::vec3(troop.position);
        Quat::from_rotation_y(-crate::sim::yaw(troop.yaw)) * from
    }

    #[test]
    fn a_gun_that_is_aimed_ends_where_the_simulation_fires_it() {
        for kind in KINDS {
            let (shape, mut flight) = (shape(kind).unwrap(), Flight::default());
            let doing = Doing { winding: true, nod: 0.0, ..flying(Vec3::ZERO) };
            (0..240).for_each(|_| flight.step(shape, &doing, &calm(), 1.0 / 60.0));
            let end = shape.gun_end(&flight.at(shape, Transform::default(), &calm()));
            assert!(end.distance(muzzle(kind)) < 1.6, "{kind:?} fires from {} but its gun ends at {end}", muzzle(kind));
        }
    }

    #[test]
    fn it_points_its_gun_at_whom_it_fires_at_however_it_flies() {
        for kind in KINDS {
            let (shape, mut flight) = (shape(kind).unwrap(), Flight::default());
            let doing = Doing { winding: true, ..flying(Vec3::new(70.0, 0.0, -50.0)) };
            (0..240).for_each(|_| flight.step(shape, &doing, &calm(), 1.0 / 60.0));
            let gun = flight.at(shape, Transform::default(), &calm()).0[slot::GUN].rotation * Vec3::NEG_Z;
            assert!(gun.angle_between(Quat::from_rotation_x(-0.4) * Vec3::NEG_Z) < 0.03, "{kind:?} points at {gun}");
        }
    }

    #[test]
    fn nothing_jumps_as_it_darts_about() {
        for kind in KINDS {
            let (shape, mut flight, mut before) = (shape(kind).unwrap(), Flight::default(), None::<Stance>);
            for tick in 0..900 {
                let way = Quat::from_rotation_y((tick / 45) as f32 * 2.1) * Vec3::X;
                let doing = Doing { winding: tick % 200 > 150, ..flying(way * 100.0) };
                flight.step(shape, &doing, &calm(), 1.0 / 60.0);
                let stance = flight.at(shape, Transform::default(), &calm());
                if let Some(before) = before {
                    for piece in 0..slot::ROTORS {
                        let far = before.0[piece].translation.distance(stance.0[piece].translation);
                        assert!(far < 0.9, "{kind:?}: piece {piece} went {far} m in tick {tick}");
                    }
                }
                before = Some(stance);
            }
        }
    }

    #[test]
    fn a_wreck_bursts_when_it_is_told_or_by_itself() {
        let ground = |at: Vec3| (at.y < 0.0).then_some((Vec3::Y, -at.y));
        let around = Around { floor: &|_| 0.0, way_out: &ground, weightless: false };
        for kind in KINDS {
            let told = kind != TroopKind::Garfish;
            let (mut dice, mut cues) = (Dice(99), Vec::new());
            let (shape, blow) = (shape(kind).unwrap(), Blow { way: Vec3::X, power: 1.2 });
            let start = Transform::from_xyz(0.0, 90.0, 0.0);
            let mut wreck = Wreck::new((shape, Flight::default()), blow, start, Vec3::NEG_Z * 50.0, told, &mut dice, &mut cues);
            for tick in 0..100 {
                let stance = wreck.step(1.0 / 60.0, &around, &mut cues);
                assert!(stance.0.iter().all(|place| place.is_finite() && place.translation.length() < 400.0));
                assert!(!wreck.is_over(None) || !told && tick > 40, "{kind:?} burst at {tick}");
            }
            wreck.bursts = told;
            assert!(wreck.is_over(None));
        }
    }
}
