//! How a light mech goes down. It has three ways: it topples and burns where it lies until its magazine goes up, it
//! comes apart at once, or its thrusters run wild and carry it off. Each ends with its pieces lying about until it
//! comes back. They are the same pieces that walked, so the dead cost no more to draw than the living.
//!
//! The simulation knows nothing of this: for that it is gone the moment it is destroyed.

use super::flyers::Wreck;
use super::{Build, PIECES, Pose, Stance, slot};
use bevy::prelude::*;
use mech_art::fx::Dice;
use std::f32::consts::TAU;

/// Falling as fast as it really would makes them look small. It is the same for all that lies about, see loose.rs.
const GRAVITY: f32 = 24.0;
/// How far a wreck is burnt.
pub const CHARRED: f32 = 0.7;
/// Seconds that a wreck takes to go once it has to.
pub const GOES: f32 = 0.4;

/// What a fall does besides moving its pieces, for whoever draws and plays it.
#[derive(Clone, Copy, Debug)]
pub enum Cue {
    Blast {
        at: Vec3,
        size: f32,
    },
    /// Torn metal, thrown off at about this velocity.
    Shards {
        at: Vec3,
        velocity: Vec3,
        count: u32,
    },
    Smoke {
        at: Vec3,
        velocity: Vec3,
        size: f32,
    },
    Fire {
        at: Vec3,
        size: f32,
    },
    /// A thruster at full power, along this way.
    Jet {
        at: Vec3,
        along: Vec3,
    },
    /// Something heavy lands, from 0 to 1.
    Thud {
        at: Vec3,
        hard: f32,
    },
}

/// What it falls among.
pub struct Around<'a> {
    /// The height of what is under a place.
    pub floor: &'a dyn Fn(Vec3) -> f32,
    /// The way out of a wall or the ground, for a place in it, and how far.
    pub way_out: &'a dyn Fn(Vec3) -> Option<(Vec3, f32)>,
    pub weightless: bool,
}

/// What brought it down.
#[derive(Clone, Copy, Debug)]
pub struct Blow {
    /// The way it went.
    pub way: Vec3,
    /// How much it did, in what the whole mech can take.
    pub power: f32,
}

/// What it was up to then.
pub struct Hold {
    /// Whether it had ground under it.
    pub stands: bool,
    /// Whether it carries rockets.
    pub rockets: bool,
    /// Seconds until what it carries goes up, if that is settled. Until then it only goes over.
    pub fuse: Option<f32>,
}

pub enum Fall {
    Topple(Topple),
    Runaway(Runaway),
    Burst(Box<Burst>),
    /// One that flies, see flyers.rs.
    Wreck(Box<Wreck>),
}

/// The whole mech goes over like a tree, away from the blow.
pub struct Topple {
    at: Vec3,
    velocity: Vec3,
    /// How it faces, and in open space how it tumbles.
    turn: Quat,
    spin: Vec3,
    /// The way it goes over, how far it has, how fast, and how far it can.
    way: Vec3,
    tilt: f32,
    /// How far it turns meanwhile, to the left.
    twist: f32,
    speed: f32,
    most: f32,
    landed: bool,
    age: f32,
    /// When it blows up.
    fuse: f32,
    from: Pose,
    limp: Pose,
    puff: f32,
}

/// It flies off in a corkscrew.
pub struct Runaway {
    /// The middle of its hips.
    at: Vec3,
    velocity: Vec3,
    turn: Quat,
    spin: f32,
    age: f32,
    life: f32,
    from: Pose,
    limp: Pose,
    puff: f32,
}

/// All of its pieces fly by themselves.
pub struct Burst {
    pieces: [Flung; PIECES],
    age: f32,
    puff: f32,
    thud: bool,
}

#[derive(Clone, Copy, Debug, Default)]
struct Flung {
    /// The middle of the box round it, that middle as the piece itself has it, and half its size.
    middle: Vec3,
    off: Vec3,
    half: Vec3,
    turn: Quat,
    velocity: Vec3,
    spin: Vec3,
    resting: bool,
}

/// From 0 to 1, slow at both ends.
fn smooth(share: f32) -> f32 {
    let share = share.clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

/// The height of the lowest corner of a piece.
fn lowest(place: &Transform, corners: &[Vec3]) -> f32 {
    corners.iter().map(|corner| place.transform_point(*corner).y).fold(f32::MAX, f32::min)
}

/// Lays it on the ground at this height. As it goes over, its weight comes off its feet and onto its hull, for a share
/// of `down`, and whatever else would then be in the ground gives way.
fn lay(stance: &mut Stance, build: &Build, floor: f32, down: f32) {
    let low = |stance: &Stance, slot: usize| lowest(&stance.0[slot], &build.corners[slot]);
    let hull = low(stance, slot::HULL);
    let feet = (slot::THIGHS..PIECES).map(|slot| low(stance, slot)).fold(hull, f32::min);
    let lift = floor - feet.lerp(hull, down);
    stance.0.iter_mut().for_each(|place| place.translation.y += lift);
    for slot in slot::GUN..PIECES {
        stance.0[slot].translation.y += (floor - low(stance, slot)).max(0.0) * down;
    }
}

impl Fall {
    /// Picks one for how it was hit.
    pub fn new(
        blow: Blow,
        (frame, pose, build): (Transform, Pose, &Build),
        velocity: Vec3,
        &Hold { stands, rockets, fuse }: &Hold,
        around: &Around,
        dice: &mut Dice,
        cues: &mut Vec<Cue>,
    ) -> Self {
        // What does twice what it can take mostly leaves nothing standing.
        let whole = (blow.power - 0.7).clamp(0.12, 0.8);
        let luck = if fuse.is_some() { 1.0 } else { dice.unit() };
        let stands = stands || fuse.is_some();
        let (bones, longer) = (&build.bones, build.bones.longer());
        let wild = if rockets { 0.5 } else { 0.3 };
        let middle = frame.transform_point(pose.hull.translation);
        if luck < whole || !stands && !around.weightless && luck < 0.6 {
            return Self::Burst(Box::new(Burst::new(
                &pose.at(frame, build),
                build,
                (middle, 1.0),
                velocity + blow.way * 9.0,
                dice,
                cues,
            )));
        }
        // It hangs loose from then on, each a little otherwise.
        let mut limp = pose;
        let bend = [dice.range(0.2, 1.6), dice.range(0.2, 1.6)];
        limp.hull = Transform::from_xyz(0.0, bones.hips - 1.5 * longer, 0.0).with_rotation(Quat::from_euler(
            EulerRot::XYZ,
            dice.range(-0.25, 0.25),
            dice.range(-0.2, 0.2),
            dice.range(-0.12, 0.12),
        ));
        for (leg, side) in [-1.0, 1.0].into_iter().enumerate() {
            limp.ankles[leg] = Vec3::new(side * dice.range(1.7, 3.0), 0.75 + bend[leg], dice.range(-1.6, 1.6)) * longer;
            limp.toes[leg] = Quat::from_rotation_x(dice.range(-0.7, 0.2)) * Quat::from_rotation_z(side * dice.range(-0.4, 0.4));
        }
        limp.gun = limp.hull.rotation * Quat::from_rotation_x(dice.range(-0.45, 0.1));
        limp.slide = 0.0;
        cues.push(Cue::Blast { at: middle + Vec3::Y * 1.5, size: 4.6 });
        cues.push(Cue::Shards { at: middle, velocity: velocity * 0.5 + blow.way * 14.0, count: 4 });
        if (luck - whole) / (1.0 - whole) < wild || !stands && !around.weightless {
            return Self::Runaway(Runaway {
                at: middle,
                velocity: velocity * 0.6 + blow.way * 10.0 + Vec3::Y * 12.0,
                turn: frame.rotation,
                spin: dice.range(7.0, 11.0) * if dice.unit() < 0.5 { 1.0 } else { -1.0 },
                age: 0.0,
                life: dice.range(0.95, 1.6),
                from: pose,
                limp,
                puff: 0.0,
            });
        }
        let mut way = blow.way.with_y(0.0).normalize_or(frame.rotation * Vec3::Z);
        if (around.way_out)(frame.translation + way * 7.0 + Vec3::Y * 3.0).is_some() {
            way = -way;
        }
        // It twists as it goes, onto its back or its front, whichever is nearer: on its side it would hardly look down.
        let own = frame.rotation.inverse() * way;
        let back = if own.z >= 0.0 { 1.0_f32 } else { -1.0 };
        let twist = (own.x * back).atan2(own.z * back);
        // Who is tall comes to lie flat. Else its hull is much longer than it is high, so it doesn't end up on end: it drops onto its nose or its engines as
        // its legs give way, and they stay stretched out on the side it came from.
        let most = if build.upright { dice.range(1.3, 1.45) } else { dice.range(0.42, 0.62) };
        let level = Quat::from_rotation_x(-most * back);
        for (leg, side) in [-1.0, 1.0].into_iter().enumerate() {
            if build.upright {
                let long = (bones.thigh + bones.shin) * dice.range(0.88, 0.98);
                let spread = Vec3::new(side * (bones.hip + dice.range(0.1, 1.4)), -long, dice.range(-0.4, 0.4));
                limp.ankles[leg] = limp.hull.translation + spread;
                limp.toes[leg] =
                    Quat::from_rotation_x(-dice.range(0.2, 0.7)) * Quat::from_rotation_z(side * dice.range(-0.5, 0.2));
                continue;
            }
            let flat = Vec3::new(side * dice.range(0.5, 2.2), dice.range(-1.5, -1.0), -back * dice.range(2.6, 4.0));
            limp.ankles[leg] = limp.hull.translation + level * (Vec3::X * side * 1.5 + flat);
            limp.toes[leg] =
                level * Quat::from_rotation_x(back * dice.range(0.7, 1.2)) * Quat::from_rotation_z(side * dice.range(-0.5, 0.5));
        }
        limp.hull.rotation *= Quat::from_rotation_z(dice.range(-0.3, 0.3));
        if build.upright {
            // Its gun is too long to end up on its point, so it comes to lie along the ground.
            limp.gun = level * Quat::from_rotation_x(dice.range(-0.35, -0.15));
        }
        Self::Topple(Topple {
            at: frame.translation,
            velocity: velocity * 0.6 + blow.way.with_y(0.0) * 5.0 * blow.power.min(1.5),
            turn: frame.rotation,
            spin: Vec3::Y.cross(way) * dice.range(0.8, 1.8) + dice.ball() * 0.5,
            way,
            twist,
            tilt: 0.04,
            speed: 0.45 + 0.7 * blow.power.min(1.2),
            most,
            landed: false,
            age: 0.0,
            fuse: fuse.unwrap_or_else(|| dice.range(1.9, 4.2)),
            from: pose,
            limp,
            puff: 0.0,
        })
    }

    /// Moves it on. `left` is how many seconds it may still lie there, if that is known.
    pub fn step(
        &mut self,
        seconds: f32,
        left: Option<f32>,
        build: &Build,
        around: &Around,
        dice: &mut Dice,
        cues: &mut Vec<Cue>,
    ) -> Stance {
        let (stance, middle, velocity) = match self {
            Self::Topple(topple) => {
                let stance = topple.step(seconds, build, around, cues);
                // It has to be over before it comes back.
                if topple.age < topple.fuse && left.is_none_or(|left| left > 1.3) {
                    return stance;
                }
                (stance, stance.0[slot::HULL].transform_point(Vec3::Y * 1.6), topple.velocity)
            }
            Self::Runaway(wild) => {
                let stance = wild.step(seconds, build, around, cues);
                let struck = wild.age > 0.25 && (around.way_out)(wild.at).is_some();
                if wild.age < wild.life && !struck && left.is_none_or(|left| left > 1.0) {
                    return stance;
                }
                (stance, wild.at, wild.velocity * if struck { 0.1 } else { 0.4 })
            }
            Self::Wreck(wreck) => {
                let stance = wreck.step(seconds, around, cues);
                if !wreck.is_over(left) {
                    return stance;
                }
                (stance, wreck.burst().0, wreck.velocity * 0.4)
            }
            Self::Burst(burst) => return burst.step(seconds, left, around, cues),
        };
        let strong = match self {
            Self::Topple(_) => 0.75,
            Self::Wreck(wreck) => wreck.burst().1,
            _ => 1.05,
        };
        let mut burst = Burst::new(&stance, build, (middle, strong), velocity, dice, cues);
        let stance = burst.step(0.0, left, around, cues);
        *self = Self::Burst(Box::new(burst));
        stance
    }
}

impl Topple {
    /// What it carries blows up now.
    pub fn goes_up(&mut self) {
        self.fuse = 0.0;
    }

    fn step(&mut self, seconds: f32, build: &Build, around: &Around, cues: &mut Vec<Cue>) -> Stance {
        self.age += seconds;
        self.at += self.velocity * seconds;
        let pose = self.from.toward(&self.limp, smooth(self.age / 0.6));
        let stance = if around.weightless {
            self.velocity *= (-0.12 * seconds).exp();
            self.turn = Quat::from_scaled_axis(self.spin * smooth(self.age / 0.5) * seconds) * self.turn;
            let round = self.turn * self.from.hull.translation;
            let start = self.at + self.from.hull.translation;
            pose.at(Transform::from_translation(start - round).with_rotation(self.turn), build)
        } else {
            self.velocity *= (-3.5 * seconds).exp();
            self.speed += (0.5 + 4.6 * self.tilt.sin()) * seconds;
            self.tilt += self.speed * seconds;
            if self.tilt >= self.most {
                if !self.landed {
                    self.landed = true;
                    let at = self.at + self.way * 3.5;
                    cues.push(Cue::Thud { at: at.with_y((around.floor)(at)), hard: 0.7 });
                }
                self.tilt = self.most;
                // It bounces once or twice, and then lies.
                self.speed = if self.speed > 0.35 { self.speed * -0.28 } else { 0.0 };
            }
            let over = Quat::from_axis_angle(Vec3::Y.cross(self.way), self.tilt);
            let twist = Quat::from_rotation_y(self.twist * smooth(1.2 * self.tilt / self.most));
            let mut stance = pose.at(Transform::from_translation(self.at).with_rotation(over * twist * self.turn), build);
            lay(&mut stance, build, (around.floor)(self.at), smooth(self.tilt / self.most));
            stance
        };
        self.puff -= seconds;
        if self.puff < 0.0 {
            self.puff = 0.17;
            let at = stance.0[slot::HULL].transform_point(Vec3::new(0.0, 2.2, 0.6));
            cues.push(Cue::Smoke { at, velocity: self.velocity * 0.4 + Vec3::Y * 7.0, size: 2.6 });
            cues.push(Cue::Fire { at, size: 1.9 });
        }
        stance
    }
}

impl Runaway {
    fn step(&mut self, seconds: f32, build: &Build, around: &Around, cues: &mut Vec<Cue>) -> Stance {
        self.age += seconds;
        let push = self.turn * Vec3::new(0.12, 0.85, -0.5).normalize();
        let fall = if around.weightless { 0.0 } else { GRAVITY };
        self.velocity += (push * 58.0 - Vec3::Y * fall) * seconds;
        self.at += self.velocity * seconds;
        // Ever steeper, so that its way winds up and then comes round.
        let turns = Vec3::new(-0.7 - 1.6 * self.age, self.spin * smooth(self.age / 0.5), 0.35 * self.spin * self.age);
        self.turn *= Quat::from_scaled_axis(turns * seconds);
        let pose = self.from.toward(&self.limp, smooth(self.age / 0.4));
        let frame = Transform::from_translation(self.at - self.turn * pose.hull.translation).with_rotation(self.turn);
        let engine = self.at + self.turn * Vec3::new(0.0, 1.2, 2.2) * build.bones.longer();
        cues.push(Cue::Jet { at: engine, along: -push });
        self.puff -= seconds;
        if self.puff < 0.0 {
            self.puff = 0.045;
            cues.push(Cue::Smoke { at: engine - push * 3.0, velocity: self.velocity * 0.15 - push * 9.0, size: 2.4 });
        }
        pose.at(frame, build)
    }
}

impl Burst {
    /// Blows up one that flies, and was hit too hard to come down in one piece.
    pub fn whole(stance: &Stance, build: &Build, velocity: Vec3, dice: &mut Dice, cues: &mut Vec<Cue>) -> Self {
        Self::new(stance, build, (stance.0[slot::HULL].translation, 1.0), velocity, dice, cues)
    }

    /// Blows it apart from `middle`, `strong` times as hard as usual.
    fn new(
        stance: &Stance,
        build: &Build,
        (middle, strong): (Vec3, f32),
        velocity: Vec3,
        dice: &mut Dice,
        cues: &mut Vec<Cue>,
    ) -> Self {
        cues.push(Cue::Blast { at: middle, size: 9.0 * strong });
        cues.push(Cue::Shards { at: middle, velocity: velocity * 0.5, count: 5 });
        let mut pieces = [Flung::default(); PIECES];
        for ((flung, place), bounds) in pieces.iter_mut().zip(&stance.0).zip(&build.boxes) {
            let Some((low, high)) = *bounds else { continue };
            let off = (low + high) / 2.0;
            let at = place.transform_point(off);
            let away = (at - middle).normalize_or(Vec3::Y) + dice.ball() * 0.5 + Vec3::Y * 0.55;
            // What is large flies less far.
            let light = 1.0 / (1.0 + (high - low).element_product() / 40.0);
            *flung = Flung {
                middle: at,
                off,
                half: (high - low) / 2.0 * 0.88,
                turn: place.rotation,
                // And what had come off before is out of reach.
                velocity: velocity * 0.8
                    + away
                        * dice.range(11.0, 21.0)
                        * (0.45 + 0.75 * light)
                        * strong
                        * if at.distance(middle) > 18.0 { 0.1 } else { 1.0 },
                spin: dice.ball() * TAU * (0.35 + 1.1 * light),
                resting: false,
            };
        }
        Self { pieces, age: 0.0, puff: 0.0, thud: false }
    }

    fn step(&mut self, seconds: f32, left: Option<f32>, around: &Around, cues: &mut Vec<Cue>) -> Stance {
        self.age += seconds;
        let mut thud = None;
        for flung in &mut self.pieces {
            if flung.half != Vec3::ZERO
                && let Some(hard) = flung.step(seconds, around)
                && hard > 12.0
                && flung.half.element_product() > 6.0
            {
                thud = Some((flung.middle, hard));
            }
        }
        if let Some((at, hard)) = thud.filter(|_| !self.thud) {
            self.thud = true;
            cues.push(Cue::Thud { at, hard: (hard / 45.0).min(0.6) });
        }
        self.puff -= seconds;
        if self.puff < 0.0 && self.age < 3.2 {
            // At first every piece trails smoke, and then only the hull burns out.
            let flying = self.age < 0.9;
            self.puff = if flying { 0.07 } else { 0.24 };
            let trails: &[usize] = if flying { &[slot::HULL, slot::GUN, slot::SHINS] } else { &[slot::HULL] };
            for piece in trails.iter().map(|slot| &self.pieces[*slot]).filter(|piece| piece.half != Vec3::ZERO) {
                let size = if flying { 1.3 } else { 2.2 };
                cues.push(Cue::Smoke { at: piece.middle, velocity: piece.velocity * 0.2 + Vec3::Y * 4.0, size });
            }
            cues.push(Cue::Fire { at: self.pieces[slot::HULL].middle, size: 1.5 });
        }
        let size = left.map_or(1.0, |left| (left / GOES).clamp(0.0, 1.0));
        Stance(self.pieces.map(|piece| Transform {
            translation: piece.middle - piece.turn * piece.off * size,
            rotation: piece.turn,
            scale: Vec3::splat(size),
        }))
    }
}

impl Flung {
    /// How high its middle is over what it touches.
    fn height(&self) -> f32 {
        ((self.turn.inverse() * Vec3::Y).abs() * self.half).element_sum()
    }

    /// Says how fast it was when it struck something.
    fn step(&mut self, seconds: f32, around: &Around) -> Option<f32> {
        if around.weightless {
            self.velocity *= (-0.35 * seconds).exp();
            self.spin *= (-0.2 * seconds).exp();
            self.middle += self.velocity * seconds;
            self.turn = Quat::from_scaled_axis(self.spin * seconds) * self.turn;
            return None;
        }
        if self.resting {
            self.settle(seconds, around);
            return None;
        }
        self.velocity.y -= GRAVITY * seconds;
        self.middle += self.velocity * seconds;
        self.turn = (Quat::from_scaled_axis(self.spin * seconds) * self.turn).normalize();
        let foot = self.middle - Vec3::Y * self.height();
        let (out, deep) = (around.way_out)(foot).or_else(|| (around.way_out)(self.middle))?;
        let into = -self.velocity.dot(out);
        self.middle += out * deep;
        if into <= 0.0 {
            return None;
        }
        self.velocity += out * into * 1.28;
        self.velocity *= 0.66;
        self.spin *= 0.6;
        self.resting = out.y > 0.5 && self.velocity.length() < 5.0;
        Some(into)
    }

    /// Lets it down on the side that is nearest to the ground.
    fn settle(&mut self, seconds: f32, around: &Around) {
        let up = self.turn.inverse() * Vec3::Y;
        let axis = [Vec3::X, Vec3::Y, Vec3::Z].into_iter().max_by(|a, b| {
            // Rather on a broad side than on end.
            let good = |axis: Vec3| up.dot(axis).abs() / (0.4 + self.half.dot(axis) / self.half.max_element());
            good(*a).total_cmp(&good(*b))
        });
        let side = axis.unwrap_or(Vec3::Y);
        let now = self.turn * side * up.dot(side).signum();
        let rest = Quat::from_rotation_arc(now, Vec3::Y) * self.turn;
        if self.turn.angle_between(rest) < 0.004 {
            return;
        }
        let floor = (around.floor)(self.middle);
        self.turn = self.turn.slerp(rest, 1.0 - (-9.0 * seconds).exp());
        self.middle.y = floor + self.height();
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Gait, blocks};
    use super::*;
    use mech_sim::TroopKind;

    fn falls(count: u32, weightless: bool, mut check: impl FnMut(&Fall, &Stance, &Build, f32)) -> [u32; 3] {
        let ground = |at: Vec3| (at.y < 0.0).then_some((Vec3::Y, -at.y));
        let around = Around { floor: &|_| 0.0, way_out: &ground, weightless };
        let mut kinds = [0; 3];
        for seed in 1..=count {
            let kind = [TroopKind::Rocketeer, TroopKind::Lancer, TroopKind::Drummer, TroopKind::Stoker][seed as usize % 4];
            let (build, mut dice, mut cues) = (blocks::build(kind), Dice(seed * 7_919), Vec::new());
            let pose = Gait::default().pose(&build);
            let blow = Blow { way: Quat::from_rotation_y(seed as f32) * Vec3::X, power: 0.3 + (seed % 5) as f32 * 0.4 };
            let start = (Transform::default(), pose, &build);
            let how = Hold { stands: true, rockets: kind == TroopKind::Rocketeer, fuse: None };
            let mut fall = Fall::new(blow, start, Vec3::ZERO, &how, &around, &mut dice, &mut cues);
            kinds[match fall {
                Fall::Topple(_) => 0,
                Fall::Runaway(_) => 1,
                Fall::Burst(_) | Fall::Wreck(_) => 2,
            }] += 1;
            for tick in 0..480 {
                let age = tick as f32 / 60.0;
                let stance = fall.step(1.0 / 60.0, Some(8.0 - age), &build, &around, &mut dice, &mut cues);
                check(&fall, &stance, &build, age);
            }
            assert!(cues.iter().any(|cue| matches!(cue, Cue::Blast { size, .. } if *size > 6.0)), "it never blew up");
        }
        kinds
    }

    #[test]
    fn all_three_ways_come_up_and_end_on_the_ground() {
        let kinds = falls(120, false, |fall, stance, build, age| {
            let pieces = stance.0.iter().zip(&build.corners);
            let low = pieces.map(|(place, corners)| lowest(place, corners)).fold(f32::MAX, f32::min);
            assert!(low.is_finite() && low > -1.6 * build.bones.longer(), "{low} m at {age} s");
            assert!(stance.0.iter().all(|place| place.translation.length() < 400.0));
            // Nothing is left hanging in the air.
            if let (Fall::Topple(topple), true) = (fall, age > 2.5) {
                let high = stance.0[slot::HULL].translation.y;
                // A Drummer lies on its drum.
                let most = if build.kind == TroopKind::Drummer { 5.5 } else { 2.9 * build.bones.longer() };
                assert!(topple.landed && high < most, "{:?}: its hips are still {high} m up", build.kind);
            }
            if let (Fall::Burst(burst), true) = (fall, age > 7.0) {
                for piece in &burst.pieces {
                    let high = piece.middle.y - piece.height();
                    assert!(high < 0.6, "{high} m over the ground at {age} s, {piece:?}, which blew up {} s ago", burst.age);
                }
            }
        });
        assert!(kinds.iter().all(|count| *count > 12), "{kinds:?}");
    }

    #[test]
    fn in_open_space_nothing_lands() {
        falls(40, true, |_, stance, _, _| assert!(stance.0.iter().all(|place| place.translation.is_finite())));
    }

    #[test]
    fn whoever_topples_does_not_jump_first() {
        let mut before: Option<Stance> = None;
        falls(60, false, |fall, stance, _, age| {
            if !matches!(fall, Fall::Topple(_)) {
                before = None;
                return;
            }
            if let Some(before) = before.filter(|_| age > 0.0) {
                let far = before.0[slot::HULL].translation.distance(stance.0[slot::HULL].translation);
                assert!(far < 0.6, "{far} m in one tick at {age} s");
            }
            before = Some(*stance);
        });
    }
}
