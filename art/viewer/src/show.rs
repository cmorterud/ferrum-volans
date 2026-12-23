//! What happens in front of the camera: a charged launch from start to finish, and set scenes.

use bevy::prelude::*;

use mech_art::{
    fx::{Fx, Kind, Puff},
    mech::{Drive, Mech},
    moves::{STEP, Spray},
};

/// How long the launch takes, standing start to standing still.
pub const LENGTH: f32 = 10.0;

const CHARGE: f32 = 1.6;
const GO: f32 = 3.5;
const DODGE: f32 = 5.1;
const BRAKE: f32 = 6.5;
const DOWN: f32 = 7.7;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Scene {
    Launch,
    Stand,
    Hover,
    Boost,
    Charge,
    Barrage,
}

pub struct Missile {
    from: Vec3,
    way: Vec3,
    to: Vec3,
    swirl: Vec3,
    start: f32,
    time: f32,
    done: bool,
}

impl Missile {
    /// Out of the rack, up and wide, then in on the target.
    fn at(&self, t: f32) -> Vec3 {
        let u = ((t - self.start) / self.time).clamp(0.0, 1.0);
        let u = u * (0.55 + 0.45 * u);
        let a = self.from + self.way * 95.0 + self.swirl;
        let b = self.to + (self.from - self.to) * 0.35 + self.swirl * 1.5 + Vec3::Y * 45.0;
        let v = 1.0 - u;
        self.from * v * v * v + a * 3.0 * v * v * u + b * 3.0 * v * u * u + self.to * u * u * u
    }
}

#[derive(Resource)]
pub struct Stage {
    pub scene: Scene,
    pub t: f32,
    pub damage: f32,
    pub home: Vec3,
    pub velocity: Vec3,
    pub target: Vec3,
    pub missiles: Vec<Missile>,
    pub kick: f32,
    spray: Spray,
}

fn ease(a: f32, b: f32, t: f32) -> f32 {
    let x = ((t - a) / (b - a)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Rises over `up` seconds from a, and falls over `down` seconds from b.
fn window(t: f32, a: f32, up: f32, b: f32, down: f32) -> f32 {
    ease(a, a + up, t) * (1.0 - ease(b, b + down, t))
}

impl Stage {
    pub fn new(scene: Scene, home: Vec3) -> Self {
        Self {
            scene,
            t: 0.0,
            damage: 0.0,
            home,
            velocity: Vec3::ZERO,
            target: Vec3::new(40.0, 40.0, -330.0),
            missiles: Vec::new(),
            kick: 0.0,
            spray: Spray::new(99),
        }
    }

    pub fn damaged(mut self, damage: f32) -> Self {
        self.damage = damage;
        self
    }

    /// Moves everything on by one fixed step.
    pub fn step(&mut self, m: &mut Mech, fx: &mut Fx) {
        let before = self.t;
        self.t += STEP;
        fx.now = self.t;
        self.spray.now = self.t;
        self.kick = (self.kick - STEP * 1.6).max(0.0);
        let t = self.t;
        let mut d = Drive { damage: self.damage, ..default() };
        let passed = |at: f32| before < at && t >= at;
        match self.scene {
            Scene::Stand => {
                d.heat = 0.12;
                m.at = self.home;
                m.grounded = true;
            }
            Scene::Charge => {
                m.at = self.home;
                m.grounded = true;
                self.charging(&mut d, ease(0.0, 1.8, t), m, fx);
            }
            Scene::Hover | Scene::Boost => {
                let boost = self.scene == Scene::Boost;
                d.hover = if boost { 0.0 } else { 1.0 };
                d.boost = if boost { 1.0 } else { 0.0 };
                d.thrust = if boost { 0.95 } else { 0.42 };
                d.heat = if boost { 0.95 } else { 0.6 };
                d.vanes = if boost { 1.0 } else { 0.55 };
                d.petals = if boost { 0.9 } else { 0.1 };
                d.shake = 0.12;
                m.grounded = false;
                m.at = self.home + Vec3::new(0.0, 22.0 + (t * 1.1).sin() * 0.8, 0.0);
            }
            Scene::Barrage => {
                d.hover = 1.0;
                d.aim = 1.0;
                d.barrels = 1.0;
                d.thrust = 0.5;
                d.heat = 0.75;
                d.vanes = 0.75;
                d.petals = 0.2;
                m.grounded = false;
                m.at = self.home + Vec3::new(0.0, 26.0 + (t * 1.1).sin() * 0.6, 0.0);
                self.barrage(before, m);
                self.guns(m, fx);
            }
            Scene::Launch => {
                let pull = ease(CHARGE, GO - 0.15, t) * (1.0 - ease(GO, GO + 0.12, t));
                if t < GO + 0.12 {
                    self.charging(&mut d, pull, m, fx);
                }
                d.launch = window(t, GO, 0.14, GO + 0.9, 0.7);
                d.boost = window(t, GO + 0.7, 0.6, BRAKE, 0.35);
                d.brake = window(t, BRAKE, 0.35, DOWN - 0.1, 0.2);
                d.land = window(t, DOWN - 0.12, 0.14, DOWN + 0.45, 1.5);
                let burn = window(t, GO, 0.05, BRAKE, 0.2);
                let after = window(t, GO, 0.05, GO + 1.2, 0.8);
                let stop = window(t, BRAKE + 0.1, 0.2, DOWN - 0.15, 0.2);
                d.thrust = d.thrust.max(burn * (0.8 + 0.6 * after)).max(stop * 0.9);
                d.heat = d.heat.max(burn).max((1.0 - ease(DOWN, DOWN + 2.6, t)) * ease(GO, GO + 0.1, t));
                d.vanes = d.vanes.max(ease(GO, GO + 0.1, t) * (1.0 - ease(DOWN + 0.6, DOWN + 2.0, t)));
                d.petals += burn * 0.9 + stop * 0.4;
                d.shake += after * 0.5 + 0.1 * burn;
                self.fly(t, m);
                if passed(GO) {
                    self.kick = 1.0;
                    self.spray.blast(m, fx, Vec3::new(0.0, -0.3, 1.0).normalize(), 1.0);
                }
                if passed(DODGE) {
                    self.kick = 0.7;
                    self.spray.dodge(m, fx, Vec3::X, 1.0);
                }
                if passed(DOWN) {
                    self.kick = 0.85;
                    self.spray.touch_down(m, fx, 0.85);
                }
                if t > DOWN && t < DOWN + 0.7 {
                    self.spray.skid(m, fx, 1.0 - (t - DOWN) / 0.7);
                }
            }
        }
        m.drive = d;
        // Flying on the spot, it is the air that goes by.
        m.going = if self.scene == Scene::Boost { Vec3::NEG_Z * 130.0 } else { self.velocity };
        m.step(STEP);
        self.spray.velocity = self.velocity;
        if self.scene != Scene::Boost {
            self.spray.wake(m, fx);
        }
        self.spray.sparks(m, fx, self.damage);
    }

    /// The build-up: it sinks, pinches its exhausts, opens its radiators and shakes.
    fn charging(&mut self, d: &mut Drive, pull: f32, m: &Mech, fx: &mut Fx) {
        d.charge = pull;
        d.heat = d.heat.max(pull);
        d.vanes = ease(0.25, 0.9, pull);
        d.petals = -0.9 * pull;
        d.thrust = 0.3 * pull;
        d.shake = 0.35 * pull * pull;
        self.kick = self.kick.max(0.16 * pull * pull);
        self.spray.charge(m, fx, pull);
    }

    fn fly(&mut self, t: f32, m: &mut Mech) {
        m.grounded = !(GO + 0.03..DOWN).contains(&t);
        let along = Vec3::NEG_Z;
        let f = t - GO;
        if f <= 0.0 {
            m.at = self.home;
            m.turn = Quat::IDENTITY;
            self.velocity = Vec3::ZERO;
            return;
        }
        // Speed: a kick far past cruising, settling to it, then hard braking and a short slide.
        let speed = 300.0
            * ease(-0.02, 0.2, f)
            * (1.0 - 0.58 * ease(0.5, 1.6, f))
            * (1.0 - ease(BRAKE - GO, DOWN - GO, f) * 0.88)
            * (1.0 - ease(DOWN - GO, DOWN - GO + 0.75, f));
        let side = 120.0 * window(t, DODGE, 0.06, DODGE + 0.16, 0.45);
        self.velocity = along * speed + Vec3::X * side;
        let rise = 34.0 * ease(0.0, 1.5, f) * (1.0 - ease(BRAKE - GO - 0.3, DOWN - GO, f).powf(1.3));
        let next = m.at + self.velocity * STEP;
        m.at = Vec3::new(next.x, if m.grounded { 0.0 } else { rise }, next.z);
        let bank = -side / 120.0 * 30.0;
        m.turn = Quat::from_rotation_z(bank.to_radians());
    }

    fn barrage(&mut self, before: f32, m: &Mech) {
        for i in 0..48 {
            let start = 0.35 + (i % 24) as f32 * 0.042 + (i / 24) as f32 * 1.7;
            if before < start && self.t >= start {
                let (side, s) = if i % 2 == 0 { ("rack_R", 1.0) } else { ("rack_L", -1.0) };
                let (ix, iz) = (((i / 2) % 4) as f32 - 1.5, ((i / 8) % 3) as f32 - 1.0);
                let from = m.point(side, Vec3::new((4.05 + ix * 0.5) * s, 15.7 + iz * 0.42, -1.2));
                let way = m.direction(side, Vec3::new(s * 0.18, 0.24, -1.0));
                let swirl = Vec3::new(
                    s * self.spray.dice.range(8.0, 75.0),
                    self.spray.dice.range(-14.0, 60.0),
                    self.spray.dice.spread(26.0),
                );
                let to = self.target + self.spray.dice.ball() * Vec3::new(44.0, 26.0, 24.0);
                self.missiles.push(Missile {
                    from,
                    way,
                    to,
                    swirl,
                    start: self.t,
                    time: self.spray.dice.range(2.0, 2.7),
                    done: false,
                });
            }
        }
    }

    /// The rotary cannon and the laser.
    fn guns(&mut self, m: &mut Mech, fx: &mut Fx) {
        let muzzle = m.gun(true).0;
        let way = (self.target + self.spray.dice.ball() * 4.0 - muzzle).normalize();
        if (self.t * 30.0) as u32 != ((self.t - STEP) * 30.0) as u32 {
            fx.puff(Puff {
                kind: Kind::Streak,
                born: self.t,
                life: 0.9,
                at: muzzle,
                velocity: way * 620.0,
                drag: 0.0,
                size: Vec2::new(0.8, 0.8),
                color: Vec3::new(12.0, 6.5, 2.0),
                hide: 0.0,
                seed: 0.0,
                weight: 0.0,
            });
            fx.puff(Puff {
                kind: Kind::Glow,
                born: self.t,
                life: 0.07,
                at: muzzle + way,
                velocity: Vec3::ZERO,
                drag: 0.0,
                size: Vec2::new(4.6, 3.0),
                color: Vec3::new(8.0, 5.0, 2.2),
                hide: 0.0,
                seed: 0.0,
                weight: 0.0,
            });
            for _ in 0..3 {
                fx.puff(Puff {
                    kind: Kind::Fire,
                    born: self.t,
                    life: 0.09,
                    at: muzzle,
                    velocity: (way + self.spray.dice.ball() * 0.4) * 38.0,
                    drag: 2.0,
                    size: Vec2::new(0.5, 1.7),
                    color: Vec3::splat(2.0),
                    hide: 0.3,
                    seed: self.spray.dice.unit(),
                    weight: 0.0,
                });
            }
        }
    }

    /// Everything drawn from where things are now rather than let loose earlier.
    pub fn draw(&mut self, m: &Mech, fx: &mut Fx) {
        self.spray.engines(m, fx);
        let t = self.t;
        let mut hits = Vec::new();
        for (i, s) in self.missiles.iter_mut().enumerate() {
            let age = t - s.start;
            let flying = age < s.time;
            if !flying && !s.done {
                s.done = true;
                hits.push(s.to);
            }
            let stop = s.start + s.time;
            let points: Vec<Vec3> =
                (0..34).map(|k| t.min(stop) - k as f32 * 0.036).take_while(|u| *u >= s.start).map(|u| s.at(u)).collect();
            let old = if flying { 1.0 } else { (1.0 - (age - s.time) / 0.9).max(0.0) };
            if points.len() > 1 && old > 0.0 {
                let way = (points[0] - points[1]).normalize_or(Vec3::NEG_Z);
                let nose = points[0];
                fx.trail(points, Vec2::new(0.25, 2.0), Vec3::new(0.7, 0.68, 0.68), 0.7 * old, i as f32 * 0.137);
                if !flying {
                    continue;
                }
                fx.streak(nose - way * 6.5, nose + way * 0.3, 0.55, Vec3::new(9.0, 4.4, 1.5));
                fx.glow(nose, 2.4, Vec3::new(1.5, 0.62, 0.2));
                fx.glow(nose, 0.7, Vec3::new(8.0, 6.0, 4.0));
            }
        }
        for h in hits {
            fx.explosion(h, self.spray.dice.range(6.0, 11.0), &mut self.spray.dice);
        }
        self.missiles.retain(|s| t - s.start < s.time + 1.0);
        if self.scene == Scene::Barrage && (2.3..3.6).contains(&(t % 4.2)) {
            let from = m.gun(false).0;
            let k = 1.0 - ((t % 4.2) - 2.95).abs() / 0.65;
            let k = (k * 4.0).min(1.0);
            fx.beam(from, self.target + Vec3::new(6.0, -4.0, 0.0), 2.4 * k, Vec3::new(1.2, 5.0, 8.0), t);
            fx.glow(from, 8.0 * k, Vec3::new(2.2, 5.0, 7.5));
            fx.glow(self.target + Vec3::new(6.0, -4.0, 4.0), 22.0 * k, Vec3::new(1.6, 4.0, 6.0));
        }
    }

    /// Where the camera goes for the launch: position, what it looks at, and lens angle in degrees.
    pub fn camera(&self, m: &Mech) -> (Vec3, Vec3, f32) {
        let t = self.t;
        let hips = m.at + Vec3::Y * 9.0;
        let s = self.kick * self.kick;
        let j = Vec3::new((t * 61.0).sin(), (t * 73.0 + 1.0).sin(), (t * 53.0 + 2.0).sin()) * s;
        let (eye, at, lens) = if t < CHARGE + 0.5 {
            let k = ease(0.0, CHARGE + 0.5, t);
            (self.home + Vec3::new(-15.0 + 4.0 * k, 4.2, -27.0 + 5.0 * k), self.home + Vec3::new(0.0, 10.0, 0.0), 42.0)
        } else if t < GO + 0.75 {
            // Low beside it for the build-up, then it is gone and the blast rolls over the lens.
            let gone = ease(GO, GO + 0.6, t);
            (
                self.home + Vec3::new(31.0, 5.0, 23.0),
                self.home + Vec3::new(0.0, 8.0, 0.0) + (m.at - self.home) * gone * 0.85,
                46.0 + 14.0 * gone,
            )
        } else if t < DOWN - 0.35 {
            // The camera falls behind while it is fast and closes up as it slows; the lens widens with speed.
            let lag = self.velocity * 0.06;
            let fast = ease(80.0, 300.0, self.velocity.length());
            let rattle = Vec3::new((t * 47.0).sin(), (t * 59.0 + 1.0).sin(), 0.0) * 0.16 * fast;
            (
                hips + Vec3::new(8.0, 6.0, 25.0) - lag * Vec3::new(1.0, 0.0, 1.0) + rattle,
                hips + Vec3::new(0.0, 3.0, -30.0),
                54.0 + 18.0 * fast + 8.0 * self.kick,
            )
        } else {
            let end = Vec3::new(m.at.x, 0.0, m.at.z);
            (end + Vec3::new(-17.0, 3.0, -30.0), end + Vec3::Y * (8.0 + m.at.y * 0.8), 46.0)
        };
        (eye + j * 1.1, at + j * 0.7, lens)
    }
}
