//! What happens in front of the camera: a charged launch from start to finish, and set scenes.

use bevy::prelude::*;

use crate::{
    fx::{Dice, Fx, Kind, Puff},
    mech::{Drive, Mech},
};

pub const STEP: f32 = 1.0 / 60.0;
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
    dice: Dice,
    owed: f32,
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
            dice: Dice(99),
            owed: 0.0,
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
                    self.blast(m, fx);
                }
                if passed(DODGE) {
                    self.dodge(m, fx);
                }
                if passed(DOWN) {
                    self.touch_down(m, fx);
                }
                if t > DOWN && t < DOWN + 0.7 {
                    self.skid(m, fx, 1.0 - (t - DOWN) / 0.7);
                }
            }
        }
        m.drive = d;
        m.step(STEP);
        self.wake(m, fx);
        self.sparks(m, fx);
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
        if pull < 0.05 {
            return;
        }
        for (p, _) in m.exhausts() {
            // Light drawn in to the throats, faster and faster.
            for _ in 0..(1.0 + 4.0 * pull) as usize {
                let o = self.dice.ball().normalize_or(Vec3::Y) * self.dice.range(4.0, 11.0);
                let life = 0.45 - 0.2 * pull;
                fx.puff(Puff {
                    kind: Kind::Streak,
                    born: self.t,
                    life,
                    at: p + o,
                    velocity: -o / life * 0.95,
                    drag: 0.0,
                    size: Vec2::new(0.1, 0.05),
                    color: Vec3::new(2.0, 3.2, 6.0) * pull * 1.6,
                    hide: 0.0,
                    seed: 0.0,
                    weight: 0.0,
                });
            }
            // Dust driven out along the deck.
            if self.dice.unit() < pull * 0.9 {
                let a = self.dice.range(0.0, std::f32::consts::TAU);
                let out = Vec3::new(a.cos(), 0.06, a.sin());
                fx.puff(Puff {
                    kind: Kind::Smoke,
                    born: self.t,
                    life: self.dice.range(0.8, 1.6),
                    at: Vec3::new(p.x, 0.8, p.z) + out * 2.0,
                    velocity: out * self.dice.range(18.0, 40.0) * pull,
                    drag: 2.2,
                    size: Vec2::new(1.2, 5.5),
                    color: Vec3::new(0.62, 0.6, 0.58),
                    hide: 0.34 * pull,
                    seed: self.dice.unit(),
                    weight: 0.0,
                });
            }
        }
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

    /// The moment it goes: flash, shock ring, a wall of dust and burning scraps.
    fn blast(&mut self, m: &Mech, fx: &mut Fx) {
        self.kick = 1.0;
        let c = Vec3::new(m.at.x, 0.6, m.at.z + 5.0);
        let base = Puff {
            kind: Kind::Ring,
            born: self.t,
            life: 0.75,
            at: c,
            velocity: Vec3::Y,
            drag: 0.0,
            size: Vec2::new(6.0, 85.0),
            color: Vec3::new(1.5, 1.35, 1.2),
            hide: 0.55,
            seed: 0.2,
            weight: 0.0,
        };
        fx.puff(base);
        fx.puff(Puff { life: 0.4, size: Vec2::new(3.0, 46.0), color: Vec3::new(5.0, 3.0, 1.4), hide: 0.1, seed: 0.7, ..base });
        fx.puff(Puff {
            at: c + Vec3::new(0.0, 8.0, 3.0),
            velocity: Vec3::new(0.0, 0.45, -1.0),
            life: 0.5,
            size: Vec2::new(5.0, 34.0),
            color: Vec3::splat(0.8),
            hide: 0.07,
            seed: 0.4,
            ..base
        });
        fx.puff(Puff {
            kind: Kind::Glow,
            life: 0.26,
            at: c + Vec3::Y * 4.0,
            size: Vec2::new(46.0, 20.0),
            color: Vec3::new(5.0, 2.9, 1.4),
            hide: 0.0,
            ..base
        });
        let dice = &mut self.dice;
        for i in 0..150 {
            let a = i as f32 * 2.399;
            let out = Vec3::new(a.cos(), 0.0, a.sin() + 0.45);
            let v = out * dice.range(14.0, 80.0) + Vec3::Y * dice.range(0.0, 9.0);
            fx.puff(Puff {
                kind: Kind::Smoke,
                life: dice.range(1.6, 4.2),
                at: c + out * dice.range(1.0, 6.0) + Vec3::Y * dice.range(0.0, 2.0),
                velocity: v,
                drag: 2.3,
                size: Vec2::new(2.0, dice.range(5.0, 10.0)),
                color: Vec3::new(0.66, 0.63, 0.6) * dice.range(0.75, 1.0),
                hide: 0.62,
                seed: dice.unit(),
                ..base
            });
        }
        for _ in 0..46 {
            let out = Vec3::new(dice.spread(0.8), dice.range(0.02, 0.4), 1.0);
            fx.puff(Puff {
                kind: Kind::Fire,
                life: dice.range(0.35, 0.95),
                at: c + dice.ball() * 2.5 + Vec3::Y * 2.0,
                velocity: out * dice.range(20.0, 85.0),
                drag: 2.6,
                size: Vec2::new(1.4, dice.range(2.8, 5.8)),
                color: Vec3::splat(1.0),
                hide: 0.85,
                seed: dice.unit(),
                ..base
            });
        }
        for _ in 0..140 {
            let out = Vec3::new(dice.spread(1.0), dice.range(0.02, 0.7), dice.spread(1.0) + 0.35).normalize();
            fx.puff(Puff {
                kind: Kind::Streak,
                life: dice.range(0.5, 1.7),
                at: c,
                velocity: out * dice.range(30.0, 150.0),
                drag: 1.0,
                size: Vec2::new(0.17, 0.05),
                color: Vec3::new(8.0, 3.6, 1.0),
                hide: 0.0,
                seed: 0.0,
                weight: 22.0,
                ..base
            });
        }
    }

    fn dodge(&mut self, m: &Mech, fx: &mut Fx) {
        self.kick = 0.7;
        for (part, y, z) in [("shoulder_L", 12.0, -0.5), ("shoulder_L", 12.0, 0.62)] {
            let p = m.point(part, Vec3::new(-5.8, y, z));
            let out = m.direction(part, Vec3::new(-0.85, -0.5, 0.0));
            for i in 0..12 {
                fx.puff(Puff {
                    kind: Kind::Fire,
                    born: self.t + i as f32 * 0.008,
                    life: self.dice.range(0.16, 0.34),
                    at: p,
                    velocity: out * self.dice.range(40.0, 110.0) + self.velocity,
                    drag: 3.0,
                    size: Vec2::new(0.9, 3.6),
                    color: Vec3::splat(1.8),
                    hide: 0.5,
                    seed: self.dice.unit(),
                    weight: 0.0,
                });
            }
            fx.puff(Puff {
                kind: Kind::Ring,
                born: self.t,
                life: 0.3,
                at: p + out * 2.0,
                velocity: out,
                drag: 0.0,
                size: Vec2::new(1.0, 13.0),
                color: Vec3::new(2.0, 2.2, 2.8),
                hide: 0.0,
                seed: 0.3,
                weight: 0.0,
            });
            fx.puff(Puff {
                kind: Kind::Glow,
                born: self.t,
                life: 0.25,
                at: p + out,
                velocity: self.velocity,
                drag: 0.0,
                size: Vec2::new(7.0, 3.0),
                color: Vec3::new(3.0, 2.4, 2.2),
                hide: 0.0,
                seed: 0.0,
                weight: 0.0,
            });
        }
    }

    fn touch_down(&mut self, m: &Mech, fx: &mut Fx) {
        self.kick = 0.85;
        let c = Vec3::new(m.at.x, 0.5, m.at.z);
        fx.puff(Puff {
            kind: Kind::Ring,
            born: self.t,
            life: 0.6,
            at: c,
            velocity: Vec3::Y,
            drag: 0.0,
            size: Vec2::new(4.0, 40.0),
            color: Vec3::splat(0.85),
            hide: 0.45,
            seed: 0.5,
            weight: 0.0,
        });
        for i in 0..60 {
            let a = i as f32 * 2.399;
            let out = Vec3::new(a.cos(), 0.05, a.sin());
            fx.puff(Puff {
                kind: Kind::Smoke,
                born: self.t,
                life: self.dice.range(1.2, 2.8),
                at: c + out * 2.0,
                velocity: out * self.dice.range(10.0, 42.0) + self.velocity * 0.5,
                drag: 2.4,
                size: Vec2::new(1.6, self.dice.range(4.0, 8.0)),
                color: Vec3::new(0.64, 0.62, 0.6),
                hide: 0.36,
                seed: self.dice.unit(),
                weight: 0.0,
            });
        }
    }

    /// Feet dragging on the deck: sparks and dust.
    fn skid(&mut self, m: &Mech, fx: &mut Fx, k: f32) {
        for (part, s) in [("foot_R", 1.0), ("foot_L", -1.0)] {
            let p = m.point(part, Vec3::new(1.98 * s, 0.1, 0.0));
            for _ in 0..(9.0 * k) as usize {
                let v =
                    self.velocity * 0.9 + Vec3::new(self.dice.spread(16.0), self.dice.range(2.0, 17.0), self.dice.spread(10.0));
                fx.puff(Puff {
                    kind: Kind::Streak,
                    born: self.t,
                    life: self.dice.range(0.2, 0.7),
                    at: p,
                    velocity: v,
                    drag: 0.8,
                    size: Vec2::new(0.08, 0.03),
                    color: Vec3::new(9.0, 4.5, 1.4),
                    hide: 0.0,
                    seed: 0.0,
                    weight: 30.0,
                });
            }
            fx.puff(Puff {
                kind: Kind::Smoke,
                born: self.t,
                life: 1.3,
                at: p + Vec3::Y * 0.5,
                velocity: self.velocity * 0.4 + self.dice.ball() * 5.0,
                drag: 2.0,
                size: Vec2::new(1.0, 4.0),
                color: Vec3::splat(0.6),
                hide: 0.3 * k,
                seed: self.dice.unit(),
                weight: 0.0,
            });
        }
    }

    /// What the engines leave hanging behind a moving mech.
    fn wake(&mut self, m: &Mech, fx: &mut Fx) {
        let p = m.drive.thrust;
        if p < 0.5 || self.scene == Scene::Boost {
            return;
        }
        for (at, way) in m.exhausts() {
            if at.y < 14.0 && way.y < -0.2 {
                // Close to the deck, the jet splashes.
                let hit = at + way * (at.y / -way.y);
                let a = self.dice.range(0.0, std::f32::consts::TAU);
                let out = Vec3::new(a.cos(), 0.08, a.sin());
                fx.puff(Puff {
                    kind: Kind::Smoke,
                    born: self.t,
                    life: 1.4,
                    at: hit + out * 2.0,
                    velocity: out * self.dice.range(20.0, 50.0),
                    drag: 2.4,
                    size: Vec2::new(2.0, 7.0),
                    color: Vec3::splat(0.62),
                    hide: 0.4,
                    seed: self.dice.unit(),
                    weight: 0.0,
                });
            }
            if p > 1.0 {
                fx.puff(Puff {
                    kind: Kind::Fire,
                    born: self.t,
                    life: 0.3,
                    at: at + way * 9.0 + self.dice.ball(),
                    velocity: self.velocity * 0.35 + way * 40.0,
                    drag: 1.0,
                    size: Vec2::new(1.6, 3.6),
                    color: Vec3::splat(1.0),
                    hide: 0.25,
                    seed: self.dice.unit(),
                    weight: 0.0,
                });
            }
        }
    }

    /// A damaged machine spits sparks and trails smoke.
    fn sparks(&mut self, m: &Mech, fx: &mut Fx) {
        if self.damage < 0.3 {
            return;
        }
        self.owed += STEP * self.damage * 5.0;
        let places = [
            ("torso", Vec3::new(1.6, 12.2, -1.3)),
            ("shoulder_L", Vec3::new(-4.8, 13.0, -1.6)),
            ("thigh_R", Vec3::new(2.4, 7.0, -0.8)),
            ("torso", Vec3::new(-1.2, 11.2, 1.0)),
            ("shin_L", Vec3::new(-2.3, 3.0, -1.0)),
        ];
        while self.owed > 1.0 {
            self.owed -= 1.0;
            let (part, q) = places[(self.dice.unit() * 4.99) as usize];
            let p = m.point(part, q);
            fx.puff(Puff {
                kind: Kind::Glow,
                born: self.t,
                life: 0.12,
                at: p,
                velocity: Vec3::ZERO,
                drag: 0.0,
                size: Vec2::new(1.4, 0.6),
                color: Vec3::new(5.0, 6.0, 9.0),
                hide: 0.0,
                seed: 0.0,
                weight: 0.0,
            });
            for _ in 0..14 {
                let v = (self.dice.ball() + Vec3::new(0.0, 0.3, -0.3)) * 11.0;
                fx.puff(Puff {
                    kind: Kind::Streak,
                    born: self.t,
                    life: self.dice.range(0.25, 0.8),
                    at: p,
                    velocity: v,
                    drag: 0.6,
                    size: Vec2::new(0.045, 0.02),
                    color: Vec3::new(8.0, 5.5, 3.0),
                    hide: 0.0,
                    seed: 0.0,
                    weight: 14.0,
                });
            }
        }
        for (part, q) in &places[..2] {
            if self.dice.unit() < self.damage * 0.45 {
                let p = m.point(part, *q);
                fx.puff(Puff {
                    kind: Kind::Smoke,
                    born: self.t,
                    life: 2.6,
                    at: p + self.dice.ball() * 0.3,
                    velocity: Vec3::new(0.8, 3.4, 1.6) + self.dice.ball() * 0.7,
                    drag: 0.4,
                    size: Vec2::new(0.5, 3.4),
                    color: Vec3::splat(0.09),
                    hide: 0.5 * self.damage,
                    seed: self.dice.unit(),
                    weight: 0.0,
                });
            }
        }
    }

    fn barrage(&mut self, before: f32, m: &Mech) {
        for i in 0..48 {
            let start = 0.35 + (i % 24) as f32 * 0.042 + (i / 24) as f32 * 1.7;
            if before < start && self.t >= start {
                let (side, s) = if i % 2 == 0 { ("rack_R", 1.0) } else { ("rack_L", -1.0) };
                let (ix, iz) = (((i / 2) % 4) as f32 - 1.5, ((i / 8) % 3) as f32 - 1.0);
                let from = m.point(side, Vec3::new((4.05 + ix * 0.5) * s, 15.7 + iz * 0.42, -1.2));
                let way = m.direction(side, Vec3::new(s * 0.18, 0.24, -1.0));
                let swirl = Vec3::new(s * self.dice.range(8.0, 75.0), self.dice.range(-14.0, 60.0), self.dice.spread(26.0));
                let to = self.target + self.dice.ball() * Vec3::new(44.0, 26.0, 24.0);
                self.missiles.push(Missile { from, way, to, swirl, start: self.t, time: self.dice.range(2.0, 2.7), done: false });
            }
        }
    }

    /// The rotary cannon and the laser.
    fn guns(&mut self, m: &mut Mech, fx: &mut Fx) {
        let muzzle = m.point("rotary_L", Vec3::new(-4.1, 7.35, -7.6));
        let way = (self.target + self.dice.ball() * 4.0 - muzzle).normalize();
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
                    velocity: (way + self.dice.ball() * 0.4) * 38.0,
                    drag: 2.0,
                    size: Vec2::new(0.5, 1.7),
                    color: Vec3::splat(2.0),
                    hide: 0.3,
                    seed: self.dice.unit(),
                    weight: 0.0,
                });
            }
        }
    }

    /// Everything drawn from where things are now rather than let loose earlier.
    pub fn draw(&mut self, m: &Mech, fx: &mut Fx) {
        let p = m.drive.thrust;
        for (at, way) in m.exhausts() {
            fx.flame(at, way, 1.2, p.min(1.5), self.t);
            let c = m.drive.charge;
            if c > 0.02 {
                let throb = 1.0 + 0.2 * (self.t * 60.0).sin();
                fx.glow(at + way * 0.6, 1.2 + 2.0 * c * throb, Vec3::new(2.4, 3.6, 7.0) * c);
                fx.glow(at, 6.5 * c * throb, Vec3::new(0.5, 0.7, 1.6) * c * c);
            }
        }
        if p > 0.1 {
            for (at, way, bore) in m.jets() {
                fx.flame(at, way, bore, (p * 0.62).min(0.8), self.t + at.x);
            }
        }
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
            fx.explosion(h, self.dice.range(6.0, 11.0), &mut self.dice);
        }
        self.missiles.retain(|s| t - s.start < s.time + 1.0);
        if self.scene == Scene::Barrage && (2.3..3.6).contains(&(t % 4.2)) {
            let from = m.point("lance_R", Vec3::new(4.1, 7.28, -10.6));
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
