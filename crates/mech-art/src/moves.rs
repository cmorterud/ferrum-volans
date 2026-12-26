//! What a moving mech throws off: jets, dust, sparks and shock rings. Whoever moves the mech says
//! what it is doing; this says what that looks like.

use crate::fx::{Burns, Dice, Fx, Kind, Puff};
use crate::mech::Mech;
use bevy::prelude::*;
use std::f32::consts::TAU;

/// The step that [`Spray`]'s steady effects count in.
pub const STEP: f32 = 1.0 / 60.0;

const DUST: Vec3 = Vec3::new(0.64, 0.62, 0.6);
/// Water that was thrown up.
pub(crate) const FOAM: Vec3 = Vec3::new(1.3, 1.02, 1.05);

/// One mech's effects, with where and when it is.
pub struct Spray {
    pub dice: Dice,
    pub now: f32,
    pub velocity: Vec3,
    /// The height of whatever is under its feet.
    pub floor: f32,
    /// Whether that is water. It flies up as spray, and falls back.
    pub wet: bool,
    /// What its engines burn in.
    pub burns: Burns,
    owed: f32,
    /// When the last dash began, and how hard.
    kicked: (f32, f32),
}

/// What lies on the ground, let loose: dust, or spray that goes up and comes down again.
fn loosened(wet: bool, puff: Puff) -> Puff {
    if !wet {
        return puff;
    }
    let up = 0.32 * puff.velocity.length() + 4.0;
    Puff { velocity: puff.velocity + Vec3::Y * up, weight: 26.0, life: puff.life * 0.6, color: FOAM, ..puff }
}

impl Spray {
    pub fn new(seed: u32) -> Self {
        Self {
            dice: Dice(seed),
            now: 0.0,
            velocity: Vec3::ZERO,
            floor: 0.0,
            wet: false,
            burns: Burns::default(),
            owed: 0.0,
            kicked: (f32::MIN, 0.0),
        }
    }

    fn puff(&self, kind: Kind, at: Vec3, life: f32, size: Vec2, color: Vec3) -> Puff {
        Puff { kind, born: self.now, life, at, velocity: Vec3::ZERO, drag: 0.0, size, color, hide: 0.0, seed: 0.0, weight: 0.0 }
    }

    fn near_floor(&self, m: &Mech, within: f32) -> bool {
        m.at.y - self.floor < within
    }

    fn round(&mut self, rise: f32) -> Vec3 {
        let a = self.dice.range(0.0, TAU);
        Vec3::new(a.cos(), rise, a.sin())
    }

    /// One step of the build-up to a launch: light drawn in to the exhausts, dust driven out.
    pub fn charge(&mut self, m: &Mech, fx: &mut Fx, pull: f32) {
        if pull < 0.05 {
            return;
        }
        for (p, ..) in m.exhausts() {
            for _ in 0..(1.0 + 4.0 * pull) as usize {
                let o = self.dice.ball().normalize_or(Vec3::Y) * self.dice.range(4.0, 11.0);
                let life = 0.45 - 0.2 * pull;
                let light = self.burns.light(Vec3::new(2.0, 3.2, 6.0)) * pull * 1.6;
                fx.puff(Puff {
                    velocity: -o / life * 0.95 + self.velocity,
                    ..self.puff(Kind::Streak, p + o, life, Vec2::new(0.1, 0.05), light)
                });
            }
            if self.dice.unit() < pull * 0.9 && self.near_floor(m, 12.0) {
                let out = self.round(0.06);
                let life = self.dice.range(0.8, 1.6);
                fx.puff(loosened(
                    self.wet,
                    Puff {
                        velocity: out * self.dice.range(18.0, 40.0) * pull,
                        drag: 2.2,
                        hide: 0.34 * pull,
                        seed: self.dice.unit(),
                        ..self.puff(Kind::Smoke, p.with_y(self.floor + 0.8) + out * 2.0, life, Vec2::new(1.2, 5.5), DUST)
                    },
                ));
            }
        }
    }

    /// The moment it launches: a flash, shock rings, and near the deck a wall of dust and fire.
    /// `away` is the way the exhaust goes. The fire comes out of the engines themselves, the way they point.
    pub fn blast(&mut self, m: &Mech, fx: &mut Fx, away: Vec3, power: f32) {
        self.kicked = (self.now, 1.25 * power);
        let low = self.near_floor(m, 25.0);
        let middle = m.at + Vec3::Y * 9.0 + away * 4.0;
        let c = if low { Vec3::new(m.at.x, self.floor + 0.6, m.at.z) + away * Vec3::new(5.0, 0.0, 5.0) } else { middle };
        let across = if low { Vec3::Y } else { away };
        let white = Vec3::new(1.5, 1.35, 1.2);
        fx.puff(Puff {
            velocity: across,
            hide: if low { 0.55 } else { 0.1 },
            seed: 0.2,
            ..self.puff(Kind::Ring, c, 0.75, Vec2::new(6.0, 85.0) * power, white)
        });
        let orange = self.burns.light(Vec3::new(5.0, 3.0, 1.4));
        fx.puff(Puff {
            velocity: across,
            hide: 0.1,
            seed: 0.7,
            ..self.puff(Kind::Ring, c, 0.4, Vec2::new(3.0, 46.0) * power, orange)
        });
        let behind = Vec2::new(5.0, 34.0) * power;
        fx.puff(Puff { velocity: -away, hide: 0.07, seed: 0.4, ..self.puff(Kind::Ring, middle, 0.5, behind, Vec3::splat(0.8)) });
        fx.puff(self.puff(
            Kind::Glow,
            if low { c + Vec3::Y * 4.0 } else { middle },
            0.26,
            Vec2::new(46.0, 20.0) * power,
            self.burns.light(Vec3::new(5.0, 2.9, 1.4)),
        ));
        let mouths = m.exhausts();
        for i in 0..46 {
            let (mouth, out, _) = mouths[i % 2];
            let way = out + self.dice.ball() * 0.35 + if low { Vec3::Y * 0.2 } else { Vec3::ZERO };
            let life = self.dice.range(0.35, 0.95);
            let at = mouth + out * self.dice.range(1.0, 7.0) + self.dice.ball();
            let size = Vec2::new(1.4, self.dice.range(2.8, 5.8));
            fx.puff(Puff {
                velocity: way * self.dice.range(20.0, 85.0) * power,
                drag: 2.6,
                hide: 0.85,
                seed: self.dice.unit(),
                ..self.puff(Kind::Fire, at, life, size, self.burns.fire(1.0))
            });
        }
        for _ in 0..140 {
            let way = if low {
                self.round(0.0) + away * 0.35 + Vec3::Y * self.dice.range(0.02, 0.7)
            } else {
                away + self.dice.ball() * 0.9
            };
            let life = self.dice.range(0.5, 1.7);
            fx.puff(Puff {
                velocity: way.normalize_or(away) * self.dice.range(30.0, 150.0) * power,
                drag: 1.0,
                weight: 22.0,
                ..self.puff(Kind::Streak, c, life, Vec2::new(0.17, 0.05), self.burns.light(Vec3::new(8.0, 3.6, 1.0)))
            });
        }
        if !low {
            return;
        }
        for i in 0..(150.0 * power) as usize {
            let a = i as f32 * 2.399;
            let out = Vec3::new(a.cos(), 0.0, a.sin()) + away * Vec3::new(0.45, 0.0, 0.45);
            let at = c + out * self.dice.range(1.0, 6.0) + Vec3::Y * self.dice.range(0.0, 2.0);
            let (life, grey) = (self.dice.range(1.6, 4.2), self.dice.range(0.75, 1.0));
            let size = Vec2::new(2.0, self.dice.range(5.0, 10.0));
            fx.puff(loosened(
                self.wet,
                Puff {
                    velocity: out * self.dice.range(14.0, 80.0) * power + Vec3::Y * self.dice.range(0.0, 9.0),
                    drag: 2.3,
                    hide: 0.62,
                    seed: self.dice.unit(),
                    ..self.puff(Kind::Smoke, at, life, size, DUST * grey)
                },
            ));
        }
    }

    /// A full launch goes faster than the air can make room for: a cone of pressed vapor snaps open round the mech, and is
    /// left behind. No fire in it, so that it doesn't hide where the mech goes.
    pub fn tear(&mut self, m: &Mech, fx: &mut Fx, way: Vec3, power: f32) {
        let middle = m.at + Vec3::Y * 9.0;
        // How far ahead of the mech each ring of it stands, how wide it gets, and how long it takes to.
        for (ahead, wide, life, hide) in [(0.0, 36.0, 0.42, 0.26), (-18.0, 78.0, 0.66, 0.2)] {
            fx.puff(Puff {
                velocity: way,
                hide: hide * power,
                seed: self.dice.unit(),
                ..self.puff(Kind::Ring, middle + way * ahead, life, Vec2::new(5.0, wide), Vec3::splat(1.15) * power)
            });
        }
        let (side, up) = way.any_orthonormal_pair();
        for i in 0..18 {
            let a = i as f32 * TAU / 18.0;
            let out = side * a.cos() + up * a.sin();
            let life = self.dice.range(0.3, 0.6);
            fx.puff(Puff {
                velocity: out * self.dice.range(45.0, 80.0) + way * self.velocity.length() * 0.35,
                drag: 3.0,
                hide: 0.2 * power,
                seed: self.dice.unit(),
                ..self.puff(Kind::Smoke, middle + out * 7.0 - way * 4.0, life, Vec2::new(1.5, 7.0), Vec3::splat(1.0))
            });
        }
    }

    /// One step of a full launch low over the ground: what lies there is torn up on both sides behind it.
    pub fn drag_along(&mut self, m: &Mech, fx: &mut Fx, power: f32) {
        if !self.near_floor(m, 16.0) {
            return;
        }
        let ahead = self.velocity.with_y(0.0).normalize_or_zero();
        let out = Vec3::new(-ahead.z, 0.0, ahead.x);
        let gone = self.velocity.length() * STEP;
        for side in [-1.0, 1.0] {
            let at = m.at.with_y(self.floor + 1.0) - ahead * self.dice.range(4.0, 4.0 + gone) + out * side * 4.0;
            let life = self.dice.range(0.5, 1.0);
            let size = Vec2::new(1.6, self.dice.range(5.0, 9.0));
            fx.puff(loosened(
                self.wet,
                Puff {
                    velocity: out * side * self.dice.range(24.0, 52.0) + ahead * 30.0 + Vec3::Y * self.dice.range(4.0, 16.0),
                    drag: 2.2,
                    hide: 0.4 * power,
                    seed: self.dice.unit(),
                    ..self.puff(Kind::Smoke, at, life, size, DUST)
                },
            ));
        }
    }

    /// The start of a dash: every nozzle that points the right way kicks, and what it blows goes the way that nozzle
    /// points. With less `power` it is the smaller one of a dash that turns back. [`Spray::engines`] draws the jets.
    pub fn dodge(&mut self, m: &Mech, fx: &mut Fx, way: Vec3, power: f32) {
        self.kicked = (self.now, power);
        let engines = m.exhausts().map(|(at, out, bore)| (at, out, bore, helps(out, -way).max(0.4)));
        let small = m.puffers().map(|(at, out, bore)| (at, out, bore, helps(out, -way)));
        for (at, out, bore, share) in engines.into_iter().chain(small).filter(|(.., share)| *share > 0.1) {
            let hard = share * power;
            // They leave the mech behind, so there is only as much of this as looks like gas torn off the jet.
            for _ in 0..(9.0 * hard) as usize {
                let life = self.dice.range(0.1, 0.24);
                let spark = self.burns.light(Vec3::new(7.0, 3.8, 1.5));
                fx.puff(Puff {
                    velocity: (out + self.dice.ball() * 0.16) * self.dice.range(70.0, 190.0) + self.velocity * 0.6,
                    drag: 2.0,
                    ..self.puff(Kind::Streak, at + out * bore * 3.0, life, Vec2::new(0.12, 0.04) * bore.sqrt(), spark)
                });
            }
        }
        if self.near_floor(m, 6.0) {
            self.dust(m, fx, 14, 34.0, 0.3);
        }
    }

    /// How much there still is of the kick that a dash begins with, from 1 to 0.
    fn kick(&self) -> f32 {
        const LASTS: f32 = 0.3;
        let left = 1.0 - (self.now - self.kicked.0).max(0.0) / LASTS;
        self.kicked.1 * left.max(0.0).powf(1.5)
    }

    /// Dust thrown out round the feet.
    pub fn dust(&mut self, m: &Mech, fx: &mut Fx, count: usize, speed: f32, hide: f32) {
        let c = Vec3::new(m.at.x, self.floor + 0.5, m.at.z);
        for i in 0..count {
            let a = i as f32 * 2.399;
            let out = Vec3::new(a.cos(), 0.05, a.sin());
            let (life, size) = (self.dice.range(1.2, 2.8), Vec2::new(1.6, self.dice.range(4.0, 8.0)));
            fx.puff(loosened(
                self.wet,
                Puff {
                    velocity: out * self.dice.range(0.25, 1.0) * speed + self.velocity * Vec3::new(0.5, 0.0, 0.5),
                    drag: 2.4,
                    hide,
                    seed: self.dice.unit(),
                    ..self.puff(Kind::Smoke, c + out * 2.0, life, size, DUST)
                },
            ));
        }
    }

    /// Feet meeting the deck. `hard` is 0 for a step down and 1 for a fall from the ceiling.
    pub fn touch_down(&mut self, m: &Mech, fx: &mut Fx, hard: f32) {
        let c = Vec3::new(m.at.x, self.floor + 0.5, m.at.z);
        if hard > 0.35 {
            fx.puff(Puff {
                velocity: Vec3::Y,
                hide: 0.45 * hard,
                seed: 0.5,
                ..self.puff(Kind::Ring, c, 0.6, Vec2::new(4.0, 18.0 + 24.0 * hard), Vec3::splat(0.85))
            });
        }
        self.dust(m, fx, (70.0 * hard) as usize, 44.0 * hard, 0.36);
    }

    /// One step of feet dragging on the deck: sparks and dust.
    pub fn skid(&mut self, m: &Mech, fx: &mut Fx, k: f32) {
        for (p, s) in m.feet() {
            if self.wet {
                self.plough(fx, p, s, k);
                continue;
            }
            for _ in 0..(9.0 * k) as usize {
                let v = Vec3::new(self.dice.spread(16.0), self.dice.range(2.0, 17.0), self.dice.spread(10.0));
                let life = self.dice.range(0.2, 0.7);
                fx.puff(Puff {
                    velocity: self.velocity * 0.9 + v,
                    drag: 0.8,
                    weight: 30.0,
                    ..self.puff(Kind::Streak, p, life, Vec2::new(0.08, 0.03), Vec3::new(9.0, 4.5, 1.4))
                });
            }
            fx.puff(Puff {
                velocity: self.velocity * 0.4 + self.dice.ball() * 5.0,
                drag: 2.0,
                hide: 0.3 * k,
                seed: self.dice.unit(),
                ..self.puff(Kind::Smoke, p + Vec3::Y * 0.5, 1.3, Vec2::new(1.0, 4.0), Vec3::splat(0.6))
            });
        }
    }

    /// One foot of a mech that has four coming down in a walk. `hard` is 0 to 1.
    pub fn tread(&mut self, fx: &mut Fx, at: Vec3, hard: f32) {
        for _ in 0..(2.0 + 7.0 * hard) as usize {
            let out = self.round(0.1);
            let size = Vec2::new(0.7, self.dice.range(1.8, 3.4) * (0.6 + hard));
            let life = self.dice.range(0.7, 1.5);
            fx.puff(loosened(
                self.wet,
                Puff {
                    velocity: out * self.dice.range(4.0, 15.0) * (0.5 + hard),
                    drag: 2.6,
                    hide: 0.16 + 0.2 * hard,
                    seed: self.dice.unit(),
                    ..self.puff(Kind::Smoke, at + out * 1.1 + Vec3::Y * 0.3, life, size, DUST)
                },
            ));
        }
    }

    /// One step of a foot going through water: a sheet of it to the side, and a tail that stands up behind.
    fn plough(&mut self, fx: &mut Fx, p: Vec3, side: f32, k: f32) {
        let speed = self.velocity.xz().length();
        let ahead = self.velocity.with_y(0.0).normalize_or_zero();
        let out = Vec3::new(-ahead.z, 0.0, ahead.x) * side;
        let p = p.with_y(self.floor + 0.3);
        let strong = (speed / 130.0).min(1.5) * (0.75 + 0.5 * k);
        for (way, up) in [(out * 0.9 - ahead * 0.1, 0.55), (ahead * -0.25 + out * 0.15, 1.0)] {
            let up = up * strong * self.dice.range(14.0, 27.0);
            let size = Vec2::new(1.0, self.dice.range(2.6, 4.6) * (0.6 + 0.5 * strong));
            fx.puff(Puff {
                velocity: self.velocity * 0.3 + way * strong * self.dice.range(10.0, 26.0) + Vec3::Y * up,
                drag: 0.5,
                weight: 30.0,
                hide: 0.5,
                seed: self.dice.unit(),
                ..self.puff(Kind::Smoke, p - ahead * 2.0, (up / 30.0 * 2.0).max(0.3), size, FOAM)
            });
        }
        let drop = out * self.dice.range(2.0, 24.0) * strong + Vec3::Y * self.dice.range(6.0, 30.0) * strong;
        fx.puff(Puff {
            velocity: self.velocity * 0.5 + drop,
            weight: 30.0,
            hide: 0.3,
            ..self.puff(Kind::Streak, p, 0.8, Vec2::new(0.13, 0.07), Vec3::new(1.3, 0.9, 0.75))
        });
    }

    /// One step of what the engines leave hanging behind a moving mech.
    pub fn wake(&mut self, m: &Mech, fx: &mut Fx) {
        let p = m.drive.thrust;
        if p < 0.5 {
            return;
        }
        for (at, way, _) in m.exhausts() {
            let height = at.y - self.floor;
            if height < 14.0 && way.y < -0.2 {
                // Close to the deck, the jet splashes.
                let hit = at + way * (height / -way.y);
                let out = self.round(0.08);
                fx.puff(loosened(
                    self.wet,
                    Puff {
                        velocity: out * self.dice.range(20.0, 50.0),
                        drag: 2.4,
                        hide: 0.4 * p.min(1.0),
                        seed: self.dice.unit(),
                        ..self.puff(Kind::Smoke, hit + out * 2.0, 1.4, Vec2::new(2.0, 7.0), Vec3::splat(0.62))
                    },
                ));
            }
            // For as long as it burns, thin sparks race away behind it.
            if self.dice.unit() < m.drive.launch * 0.7 {
                let from = at + way * 3.0 + self.dice.ball() * 0.7;
                let life = self.dice.range(0.12, 0.26);
                let spark = self.burns.light(Vec3::new(6.0, 3.2, 1.3));
                fx.puff(Puff {
                    velocity: self.velocity * 0.45 + way * 60.0 + self.dice.ball() * 9.0,
                    ..self.puff(Kind::Streak, from, life, Vec2::new(0.14, 0.04), spark)
                });
            }
            // Fire comes loose only while a launch throws out more than the engines can hold.
            let over = ((p - 1.0) / 0.4).clamp(0.0, 1.0);
            if self.dice.unit() < over {
                let behind = at + way * 9.0 + self.dice.ball();
                fx.puff(Puff {
                    velocity: self.velocity * 0.35 + way * 40.0,
                    drag: 1.0,
                    hide: 0.25,
                    seed: self.dice.unit(),
                    ..self.puff(Kind::Fire, behind, 0.3, Vec2::new(1.6, 3.6) * (0.5 + 0.5 * over), self.burns.fire(1.0))
                });
            }
        }
    }

    /// It is in a jet of fire that blows along `away`: flames lick round it, and sparks are torn off it.
    pub fn singe(&mut self, m: &Mech, fx: &mut Fx, away: Vec3, hard: f32) {
        let middle = m.at + Vec3::Y * 9.0;
        for _ in 0..(16.0 * hard) as u32 {
            let round = self.dice.ball();
            let at = middle + round * Vec3::new(4.5, 7.5, 4.5) - away * 2.0;
            let velocity = self.velocity * 0.7 + away * self.dice.range(16.0, 44.0) + round * 7.0;
            let life = self.dice.range(0.2, 0.45);
            fx.puff(Puff {
                velocity,
                drag: 2.4,
                hide: 0.35,
                seed: self.dice.unit(),
                ..self.puff(Kind::Fire, at, life, Vec2::new(1.0, 3.2), self.burns.fire(1.0))
            });
        }
        for _ in 0..(26.0 * hard) as u32 {
            let at = middle + self.dice.ball() * Vec3::new(3.5, 7.0, 3.5);
            let velocity = self.velocity * 0.6 + away * self.dice.range(40.0, 100.0) + self.dice.ball() * 16.0;
            let life = self.dice.range(0.25, 0.8);
            let spark = self.puff(Kind::Streak, at, life, Vec2::new(0.12, 0.04), Vec3::new(8.0, 3.4, 0.9));
            fx.puff(Puff { velocity, drag: 0.9, weight: 18.0, ..spark });
        }
    }

    /// One step of a damaged machine spitting sparks and trailing smoke.
    pub fn sparks(&mut self, m: &Mech, fx: &mut Fx, damage: f32) {
        self.embers(m, fx);
        if damage < 0.3 {
            return;
        }
        self.owed += STEP * damage * 5.0;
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
            fx.puff(self.puff(Kind::Glow, p, 0.12, Vec2::new(1.4, 0.6), Vec3::new(5.0, 6.0, 9.0)));
            for _ in 0..14 {
                let v = (self.dice.ball() + Vec3::new(0.0, 0.3, -0.3)) * 11.0;
                let life = self.dice.range(0.25, 0.8);
                fx.puff(Puff {
                    velocity: v + self.velocity * 0.6,
                    drag: 0.6,
                    weight: 14.0,
                    ..self.puff(Kind::Streak, p, life, Vec2::new(0.045, 0.02), Vec3::new(8.0, 5.5, 3.0))
                });
            }
        }
        for (part, q) in &places[..2] {
            if self.dice.unit() < damage * 0.45 {
                let p = m.point(part, *q) + self.dice.ball() * 0.3;
                fx.puff(Puff {
                    velocity: Vec3::new(0.8, 3.4, 1.6) + self.dice.ball() * 0.7,
                    drag: 0.4,
                    hide: 0.5 * damage,
                    seed: self.dice.unit(),
                    ..self.puff(Kind::Smoke, p, 2.6, Vec2::new(0.5, 3.4), Vec3::splat(0.09))
                });
            }
        }
    }

    /// Where a cloak burns, embers and a little smoke come off it, and the wind takes them.
    fn embers(&mut self, m: &Mech, fx: &mut Fx) {
        let Some(cloak) = &m.cloak else { return };
        for _ in 0..5 {
            let Some(at) = cloak.burning(&mut self.dice) else { continue };
            let p = m.at + at + self.dice.ball() * 0.3;
            let velocity = self.velocity * 0.35 + self.dice.ball() * 3.0 + Vec3::Y * 2.5;
            let life = self.dice.range(0.4, 1.3);
            let ember = self.puff(Kind::Streak, p, life, Vec2::new(0.05, 0.015), Vec3::new(9.0, 3.0, 0.5));
            fx.puff(Puff { velocity, drag: 1.3, weight: -1.5, ..ember });
            if self.dice.unit() < 0.3 {
                let flame = self.puff(Kind::Fire, p, 0.4, Vec2::new(0.35, 0.8), Vec3::splat(1.1));
                fx.puff(Puff { velocity: velocity * 0.6, drag: 1.5, hide: 0.4, seed: self.dice.unit(), ..flame });
            }
            if self.dice.unit() < 0.25 {
                let smoke = self.puff(Kind::Smoke, p, 1.5, Vec2::new(0.3, 1.7), Vec3::splat(0.07));
                fx.puff(Puff { velocity: velocity * 0.5, drag: 0.8, hide: 0.3, seed: self.dice.unit(), ..smoke });
            }
        }
    }

    /// The flames themselves, drawn from where the engines are this frame.
    pub fn engines(&self, m: &Mech, fx: &mut Fx) {
        let (p, c, push, kick) = (m.drive.thrust, m.drive.charge, m.drive.push, self.kick());
        let (mut reached, mut seed) = (0.0, 0.1);
        // The tongue of fire that a kick adds to a flame. It is one large sprite, and it stays on its nozzle.
        let mut tongue = |fx: &mut Fx, at: Vec3, way: Vec3, bore: f32, hard: f32| {
            seed += 0.17;
            fx.jet(
                at - way * bore * 0.6,
                way * bore * (5.0 + 17.0 * hard),
                bore * (1.3 + 1.9 * hard),
                hard,
                seed,
                self.now,
                self.burns,
            );
        };
        for (at, way, bore) in m.exhausts() {
            // Astern they burn with flames of their own, places/reentry.rs, and this is only what shows at their mouths.
            let share = 1.0 - 0.65 * m.drive.astern;
            // One that can't swing far enough holds back a little for the one that can.
            let helps = if push == Vec3::ZERO { 1.0 } else { helps(way, push) };
            reached += helps / 2.0;
            let share = share * (0.55 + 0.45 * helps);
            fx.flame(at, way, bore, p.min(1.5) * share, m.drive.white, self.now, self.burns);
            if kick > 0.02 {
                tongue(fx, at, way, bore, kick * share);
            }
            if c > 0.02 {
                let throb = 1.0 + 0.2 * (self.now * 60.0).sin();
                fx.glow(at + way * 0.6, 1.2 + 2.0 * c * throb, self.burns.light(Vec3::new(2.4, 3.6, 7.0)) * c);
                fx.glow(at, 6.5 * c * throb, self.burns.light(Vec3::new(0.5, 0.7, 1.6)) * c * c);
            }
        }
        // Those on the shoulders make up for whatever way the engines don't reach, and burn until they do.
        let lacks = ((1.0 - reached) * 1.6).clamp(0.0, 1.0);
        for (at, way, bore) in m.puffers() {
            let share = helps(way, push) * lacks.max(0.75 * kick) * (1.0 - m.drive.astern);
            let hard = share * (p.min(1.0) + 0.4 * kick);
            if hard > 0.06 {
                fx.flame(at, way, bore, hard, m.drive.white, self.now + at.x, self.burns);
                if kick > 0.02 {
                    tongue(fx, at, way, bore, kick * share);
                }
            }
        }
        if p > 0.1 {
            for (at, way, bore) in m.jets() {
                let share = if push == Vec3::ZERO { 1.0 } else { 0.35 + 0.65 * helps(way, push) };
                fx.flame(at, way, bore, (p * 0.62).min(0.8) * share, m.drive.white, self.now + at.x, self.burns);
            }
        }
    }
}

/// How much a nozzle that points `way` helps to blow along `push`, from 0 to 1.
fn helps(way: Vec3, push: Vec3) -> f32 {
    ((way.dot(push) - 0.3) / 0.55).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_points_the_right_way_helps_and_a_kick_dies_down() {
        assert_eq!((helps(Vec3::X, Vec3::X), helps(Vec3::Y, Vec3::X), helps(Vec3::NEG_X, Vec3::X)), (1.0, 0.0, 0.0));
        let mut spray = Spray::new(1);
        assert_eq!(spray.kick(), 0.0);
        spray.kicked = (2.0, 1.0);
        let kicks = [2.0, 2.1, 2.2, 2.3, 9.0].map(|now| {
            spray.now = now;
            spray.kick()
        });
        assert_eq!((kicks[0], kicks[3] < 0.001, kicks[4]), (1.0, true, 0.0));
        assert!(kicks.windows(2).all(|pair| pair[1] <= pair[0]));
    }
}
