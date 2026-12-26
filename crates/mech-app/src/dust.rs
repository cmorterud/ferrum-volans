//! Dust, and what flies about in it, where something as large as a house comes down.

use bevy::prelude::*;
use mech_art::{
    fx::{Dice, Fx, Kind, Puff},
    loose::{Loose, Thing},
};
use std::f32::consts::TAU;

pub struct Dust {
    /// What the ground throws up here.
    pub tint: Vec3,
    pub dice: Dice,
}

impl Dust {
    pub fn puff(&mut self, fx: &mut Fx, at: Vec3, velocity: Vec3, size: Vec2, life: f32, drag: f32) {
        let shade = self.dice.range(0.75, 1.15);
        fx.puff(Puff {
            kind: Kind::Smoke,
            born: fx.now,
            life: life * self.dice.range(0.8, 1.2),
            at,
            velocity,
            drag,
            size: size * self.dice.range(0.8, 1.2),
            color: self.tint * shade,
            hide: 0.62,
            seed: self.dice.unit(),
            weight: 0.0,
        });
    }

    pub fn debris(&mut self, fx: &Fx, loose: &mut Loose, at: Vec3, count: u32, speed: f32, size: f32) {
        for _ in 0..count {
            let turn = self.dice.range(0.0, TAU);
            let out = Vec3::new(turn.cos(), self.dice.range(0.7, 1.8), turn.sin());
            let away = out * speed * self.dice.range(0.5, 1.0);
            loose.throw(Thing::Chunk, at + out * 12.0, away, size * self.dice.range(0.5, 1.3), false, fx.now);
        }
    }

    /// A house or a tower comes down in its own dust.
    pub fn come_down(&mut self, fx: &mut Fx, min: Vec3, max: Vec3) {
        let size = max - min;
        let wide = size.x.max(size.z);
        for index in 0..(size.y / 14.0).ceil().clamp(2.0, 12.0) as u32 {
            let share = Vec3::new(self.dice.unit(), index as f32 * 14.0 / size.y.max(28.0), self.dice.unit());
            let at = min + size * share;
            let velocity = self.dice.ball() * Vec3::new(20.0, 5.0, 20.0) + Vec3::Y * 4.0;
            self.puff(fx, at, velocity, Vec2::new(0.5, 1.3) * wide, 4.4, 0.8);
        }
    }

    /// Something long comes down between two places.
    pub fn crash(&mut self, fx: &mut Fx, loose: &mut Loose, from: Vec3, to: Vec3, size: f32) {
        let along = (to - from).normalize_or(Vec3::X);
        let side = along.cross(Vec3::Y);
        let count = (from.distance(to) / 13.0) as u32;
        for index in 0..count {
            let at = from.lerp(to, index as f32 / count as f32);
            for way in [side, -side] {
                let velocity = way * self.dice.range(24.0, 82.0) + Vec3::Y * self.dice.range(6.0, 40.0);
                self.puff(fx, at + way * 14.0 + Vec3::Y * 5.0, velocity, Vec2::new(0.35, 1.0) * size, 4.2, 0.9);
            }
            if index % 3 == 0 {
                self.debris(fx, loose, at, 3, 40.0, 3.2);
            }
        }
    }

    /// The same of something as large as a tower, `half` as wide each way: a wall of dust goes out from under both of its sides and
    /// its end, and what stands over it for a while hides where it lies.
    pub fn flatten(&mut self, fx: &mut Fx, from: Vec3, to: Vec3, half: f32) {
        let along = (to - from).normalize_or(Vec3::X);
        let side = along.cross(Vec3::Y);
        let count = (from.distance(to) / 7.0).clamp(10.0, 26.0) as u32;
        for index in 0..count {
            let share = (index as f32 + self.dice.unit()) / count as f32;
            let at = from.lerp(to, share) + Vec3::Y * 4.0;
            // Its top comes down faster than its foot.
            let hard = 0.45 + 0.55 * share;
            for way in [side, -side] {
                let fast = way * self.dice.range(70.0, 125.0) * hard + along * 24.0 * share + self.dice.ball() * 10.0;
                let fast = fast.with_y(self.dice.range(3.0, 12.0));
                self.puff(fx, at + way * half, fast, Vec2::new(14.0, 50.0), 3.2, 1.3);
            }
            let up = self.dice.ball() * 16.0 + Vec3::Y * self.dice.range(14.0, 46.0) * hard;
            let aside = side * half * self.dice.range(-0.8, 0.8);
            self.puff(fx, at + aside, up, Vec2::new(20.0, 62.0), 4.8, 1.0);
        }
        for index in 0..8 {
            let out = along + side * (index as f32 / 3.5 - 1.0);
            let fast = (out * self.dice.range(60.0, 110.0)).with_y(self.dice.range(4.0, 14.0));
            self.puff(fx, to + out * 4.0 + Vec3::Y * 4.0, fast, Vec2::new(14.0, 48.0), 3.2, 1.3);
        }
    }

    /// A wall of dust that shoots out along both sides of a box that has just landed, and what stands over it for a while.
    pub fn slam(&mut self, fx: &mut Fx, min: Vec3, max: Vec3) {
        let size = (max - min).with_y(0.0);
        let round = 2.0 * (size.x + size.z);
        let count = (round / 9.0).clamp(16.0, 46.0) as u32;
        for index in 0..count {
            // Once round its sides.
            let mut far = (index as f32 + self.dice.unit()) / count as f32 * round;
            let mut edge = (Vec3::ZERO, Vec3::NEG_Z);
            for (corner, along, long, out) in [
                (Vec3::ZERO, Vec3::X, size.x, Vec3::NEG_Z),
                (Vec3::X * size.x, Vec3::Z, size.z, Vec3::X),
                (size, Vec3::NEG_X, size.x, Vec3::Z),
                (Vec3::Z * size.z, Vec3::NEG_Z, size.z, Vec3::NEG_X),
            ] {
                if far <= long {
                    edge = (corner + along * far, out);
                    break;
                }
                far -= long;
            }
            let at = min + edge.0 + Vec3::Y * 4.0;
            let fast = edge.1 * self.dice.range(52.0, 88.0) + self.dice.ball() * 9.0;
            let fast = fast.with_y(self.dice.range(2.0, 9.0));
            self.puff(fx, at, fast, Vec2::new(11.0, 34.0), 2.6, 1.5);
            if index % 2 == 0 {
                let inside = min + size * Vec3::new(self.dice.unit(), 0.0, self.dice.unit()) + Vec3::Y * 6.0;
                let up = self.dice.ball() * 12.0 + Vec3::Y * self.dice.range(12.0, 34.0);
                self.puff(fx, inside, up, Vec2::new(18.0, 46.0), 4.0, 1.1);
            }
        }
    }
}
