//! Flames, blasts, smoke and beams. Everything is a quad in one mesh, sorted and rebuilt each
//! frame, so a sky full of missiles is still a single draw.

use crate::places::keelrest::{SWALLOWS, WATER};
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    light::{NotShadowCaster, NotShadowReceiver},
    mesh::Indices,
    prelude::*,
    render::render_resource::{Extent3d, PrimitiveTopology, TextureDimension, TextureFormat},
};
pub use mech_paints::fx::FxMaterial;
use std::sync::LazyLock;

/// Small repeatable random numbers.
#[derive(Clone)]
pub struct Dice(pub u32);

impl Dice {
    pub fn unit(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
        let x = ((self.0 >> ((self.0 >> 28) + 4)) ^ self.0).wrapping_mul(277_803_737);
        ((x >> 22) ^ x) as f32 / u32::MAX as f32
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }
    pub fn spread(&mut self, a: f32) -> f32 {
        self.range(-a, a)
    }
    pub fn ball(&mut self) -> Vec3 {
        loop {
            let v = Vec3::new(self.spread(1.0), self.spread(1.0), self.spread(1.0));
            if v.length_squared() < 1.0 {
                return v;
            }
        }
    }
}

fn smoothstep(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Glow = 0,
    Smoke = 1,
    Fire = 2,
    Streak = 3,
    Ring = 4,
    Beam = 5,
    Trail = 6,
    /// The flash of a shot: a hot middle with spikes.
    Star = 7,
    /// Lightning from where it is let loose to that place plus its velocity. It jumps, and doesn't move.
    Arc = 8,
    /// A tongue of burning gas that opens out along its velocity, which is its length.
    Jet = 9,
    /// A swarm of bubbles, in water.
    Bubbles = 10,
    /// One great bubble with a skin that bends the light, which is what a blast makes of the water round it.
    Hollow = 11,
}

/// What an engine burns in: the usual orange, or a color of its own, which is one at its brightest.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Burns(pub Option<Vec3>);

impl Burns {
    /// Light of the usual fire as this one gives it. It is as bright, and what was near white stays pale.
    pub fn light(self, usual: Vec3) -> Vec3 {
        let (Some(color), brightest) = (self.0, usual.max_element()) else { return usual };
        if brightest <= 0.0 {
            return usual;
        }
        color.lerp(Vec3::ONE, usual.min_element() / brightest * 0.8) * brightest
    }

    /// The color of a puff of fire, so many times as bright as usual. The shader knows what fire looks like, and
    /// less than no red tells it that this one burns in a color of its own.
    pub fn fire(self, bright: f32) -> Vec3 {
        self.0.map_or(Vec3::splat(bright), |color| (color * bright).max(Vec3::splat(0.001)) * Vec3::new(-1.0, 1.0, 1.0))
    }
}

#[derive(Clone, Copy)]
enum Shape {
    /// Faces the camera, turned by an angle.
    Billboard(f32),
    /// Runs from tail to head, turned about its length to face the camera.
    Along(Vec3, Vec3),
    /// Lies flat across a direction.
    Flat(Vec3),
}

#[derive(Clone, Copy)]
pub struct Sprite {
    kind: Kind,
    at: Vec3,
    size: f32,
    shape: Shape,
    color: Vec4,
    seed: f32,
    age: f32,
    ends: Vec2,
}

/// Something let loose at a moment that then goes its own way.
#[derive(Clone, Copy)]
pub struct Puff {
    pub kind: Kind,
    pub born: f32,
    pub life: f32,
    pub at: Vec3,
    pub velocity: Vec3,
    /// How quickly it loses its speed, per second.
    pub drag: f32,
    pub size: Vec2,
    pub color: Vec3,
    pub hide: f32,
    pub seed: f32,
    /// Falls, for sparks and scraps.
    pub weight: f32,
}

/// More than this and the oldest go early, so that the heaviest fighting still draws in time.
const MOST: usize = 2_600;
/// The color of bubbles, and of water that has nothing in it, and how much of each color a metre of that swallows.
const FOAM: Vec3 = Vec3::new(0.5, 0.74, 0.78);
/// How many times over smoke and fire may cover the screen. They are the dearest thing there is to
/// draw, so when a fight fills the view with them, some of them thin out.
const LAYERS: f32 = 5.0;

/// For so many seconds a flash lights up what is in the water.
const FLASHES: f32 = 0.4;

struct Ribbon {
    points: Vec<Vec3>,
    width: Vec2,
    color: Vec3,
    hide: f32,
    seed: f32,
}

impl Ribbon {
    /// Joined quads that share their edges, so the ribbon bends without gaps.
    fn quads(&self, eye: Vec3, out: &mut Vec<([Vec3; 4], Sprite)>) {
        let n = self.points.len();
        let edge = |i: usize| {
            let d = self.points[i.saturating_sub(1)] - self.points[(i + 1).min(n - 1)];
            let t = i as f32 / (n - 1) as f32;
            (d.cross(eye - self.points[i]).normalize_or(Vec3::X) * self.width.x.lerp(self.width.y, t.sqrt()), t)
        };
        let mut before = edge(0);
        for i in 1..n {
            let now = edge(i);
            let t = before.1;
            let fade = (1.0 - t).powf(1.3) * (t * 12.0 + 0.2).min(1.0);
            let hot = Vec3::new(2.6, 0.9, 0.2) * (1.0 - t * 5.0).max(0.0);
            let (a, b) = (self.points[i], self.points[i - 1]);
            let sprite = Sprite {
                kind: Kind::Trail,
                at: (a + b) / 2.0,
                size: 0.0,
                shape: Shape::Billboard(0.0),
                color: (self.color + hot).extend(self.hide * fade),
                seed: self.seed,
                age: t,
                ends: Vec2::new(i as f32, i as f32 - 1.0),
            };
            out.push(([a - now.0, a + now.0, b + before.0, b - before.0], sprite));
            before = now;
        }
    }
}

#[derive(Resource, Default)]
pub struct Fx {
    pub now: f32,
    /// Where it was last seen from.
    eye: Vec3,
    /// The share of all smoke and fire that goes undrawn, because there is too much of it to see through.
    thinned: f32,
    ribbons: Vec<Ribbon>,
    sprites: Vec<Sprite>,
    puffs: Vec<Puff>,
    /// Toward the sun, which is drawn along with everything else that glows.
    pub sun: Vec3,
    /// How far down the crevasses go, in a place that has some.
    pub floor: f32,
    /// The color of what lies on the ground here, if that isn't plain dust.
    pub lies: Option<Vec3>,
    /// In open space nothing falls, whatever it weighs.
    pub weightless: bool,
    /// There is nothing below, not even a deck that smoke and light would end at.
    pub bottomless: bool,
    /// All of it is under water. Nothing burns for long there, smoke is bubbles, and light doesn't get far.
    pub drowned: bool,
    /// The lamp that bubbles and silt are seen by down there: where it is, which way it shines and how bright.
    pub lamp: Option<(Vec3, Vec3, f32)>,
    /// What flashed a moment ago: where, when, and how large it was. That lights up the water round it.
    flashes: Vec<(Vec3, f32, f32)>,
}

impl Fx {
    /// The color of what flies up from the ground.
    pub fn dust(&self) -> Vec3 {
        self.lies.unwrap_or(Vec3::new(0.64, 0.62, 0.59))
    }

    pub fn puff(&mut self, p: Puff) {
        if self.drowned {
            self.sink(p);
        } else {
            self.puffs.push(p);
        }
    }

    /// The same under water, where whatever burns goes out at once and leaves steam, and everything is soon stopped.
    fn sink(&mut self, p: Puff) {
        let bubbles = Puff {
            kind: Kind::Bubbles,
            life: p.life.clamp(0.7, 2.4) * 1.25,
            drag: p.drag * 2.0 + 1.5,
            color: FOAM,
            // They rise, and faster and faster.
            weight: -7.0,
            ..p
        };
        let puff = match p.kind {
            // What was blown off the ground stays in the water for a long time.
            Kind::Smoke if p.color.normalize_or_zero().dot(self.dust().normalize_or_zero()) > 0.9985 => Puff {
                life: p.life * 1.8,
                drag: p.drag * 1.6 + 1.2,
                velocity: p.velocity * 0.8,
                weight: 0.0,
                hide: p.hide * 0.75,
                ..p
            },
            Kind::Smoke => Puff { hide: p.hide * 0.8, ..bubbles },
            Kind::Fire => {
                let late = Puff { born: p.born + p.life * 0.2, hide: p.hide * 0.7, size: p.size * 1.05, ..bubbles };
                self.puffs.push(late);
                // No flames: only their light, for a moment, in the middle of the steam.
                let color = Vec3::new(1.0, 0.44, 0.14) * p.color.max_element().min(2.0) * 0.5;
                Puff { kind: Kind::Glow, life: p.life * 0.36, size: p.size * 0.9, drag: p.drag * 1.6, hide: 0.0, color, ..p }
            }
            Kind::Streak => Puff { life: p.life * 0.4, drag: p.drag * 3.0 + 4.0, weight: p.weight * 0.15, ..p },
            Kind::Glow | Kind::Star => {
                if p.size.max_element() > 5.0 && p.life < 1.0 {
                    self.flashes.push((p.at, p.born, p.size.max_element()));
                }
                // The water round it shines as well.
                Puff { life: p.life * 1.3, size: p.size * 1.25, ..p }
            }
            Kind::Ring => Puff { color: FOAM * 0.25 * p.color.max_element().min(1.5), hide: p.hide * 0.5, ..p },
            _ => p,
        };
        self.puffs.push(puff);
    }

    /// A blast under water: a flash, a hollow that it tears open, which the water slams shut again so hard that it bursts a
    /// second time, and then a cloud of bubbles on its way up.
    fn burst(&mut self, at: Vec3, size: f32, dice: &mut Dice) {
        let born = self.now;
        // Right beside whoever looks, it must not take all of the picture.
        let seen = (at.distance(self.eye) / (size * 6.0)).clamp(0.12, 1.0);
        // The larger, the longer until the water is back.
        let shuts = 0.16 + 0.016 * size;
        let base = Puff {
            kind: Kind::Hollow,
            born,
            life: shuts,
            at,
            velocity: Vec3::ZERO,
            drag: 2.0,
            size: Vec2::ONE,
            color: FOAM,
            hide: seen.sqrt(),
            seed: dice.unit(),
            weight: 0.0,
        };
        let flash = Puff { kind: Kind::Glow, life: 0.17, hide: 0.0, color: Vec3::new(3.6, 3.3, 2.5) * seen, ..base };
        self.sink(Puff { size: Vec2::new(size * 2.7, size * 1.5), ..flash });
        self.sink(Puff { kind: Kind::Star, life: 0.1, size: Vec2::new(size * 1.1, size * 1.5), ..flash });
        self.puffs.push(Puff { size: Vec2::new(size * 0.3, size * 1.15), ..base });
        self.puffs.push(Puff { born: born + shuts, life: shuts * 0.7, size: Vec2::new(size * 1.15, size * 0.24), ..base });
        let again = born + shuts * 1.7;
        self.sink(Puff {
            born: again,
            life: 0.12,
            size: Vec2::new(size * 1.3, size * 0.9),
            color: Vec3::new(1.4, 2.2, 2.6) * seen,
            ..flash
        });
        self.puffs.push(Puff {
            born: again,
            life: shuts * 0.8,
            size: Vec2::new(size * 0.24, size * 0.72),
            hide: 0.8 * seen,
            ..base
        });
        // The blow itself, which is through the water before anything else has moved.
        self.puffs.push(Puff { life: 0.3, size: Vec2::new(size * 0.8, size * 5.5), hide: 0.13 * seen, ..base });
        for index in 0..13 {
            let way = dice.ball();
            self.puffs.push(Puff {
                kind: Kind::Bubbles,
                born: if index < 5 { born + shuts * 0.5 } else { again + dice.range(0.0, 0.18) },
                at: at + way * size * 0.55,
                velocity: way * size * dice.range(0.8, 2.6) + Vec3::Y * size * 0.25,
                drag: 1.9,
                life: dice.range(1.4, 3.4),
                size: Vec2::new(size * 0.28, size * dice.range(0.5, 1.05)),
                hide: 0.8,
                seed: dice.unit(),
                weight: -dice.range(4.0, 9.0),
                ..base
            });
        }
        for _ in 0..14 {
            let way = dice.ball().normalize_or_zero();
            self.puffs.push(Puff {
                kind: Kind::Streak,
                velocity: way * size * dice.range(8.0, 20.0),
                drag: 7.0,
                life: dice.range(0.2, 0.5),
                size: Vec2::new(size * 0.03, size * 0.01),
                color: Vec3::new(8.0, 4.6, 1.8),
                hide: 0.0,
                seed: dice.unit(),
                ..base
            });
        }
    }

    /// How well something is seen down there that has no light of its own.
    fn lit(&self, at: Vec3) -> f32 {
        let mut bright = 0.16;
        if let Some((from, way, strong)) = self.lamp {
            let off = at - from;
            let far = off.length().max(0.1);
            bright += 1.15 * strong * smoothstep(0.86, 0.96, off.dot(way) / far) * (-far / 95.0).exp();
        }
        for (from, born, size) in &self.flashes {
            let fades = 1.0 - (self.now - born) / FLASHES;
            let reach = size * 2.2;
            bright += 1.9 * fades.clamp(0.0, 1.0).powi(2) * reach * reach / (reach * reach + from.distance_squared(at));
        }
        bright
    }

    /// What burns and smokes this near is older by so many seconds all at once, so that it is soon gone.
    pub fn hurry(&mut self, at: Vec3, reach: f32, seconds: f32) {
        for puff in &mut self.puffs {
            if puff.at.distance_squared(at) < reach * reach {
                puff.born -= seconds;
            }
        }
    }

    /// Drops what was drawn for a moment nobody will see.
    pub fn forget(&mut self) {
        self.sprites.clear();
        self.ribbons.clear();
    }

    pub fn glow(&mut self, at: Vec3, size: f32, color: Vec3) {
        self.push(Kind::Glow, at, size, Shape::Billboard(0.0), color.extend(0.0), 0.0, 0.0);
    }

    #[allow(clippy::too_many_arguments)]
    fn push(&mut self, kind: Kind, at: Vec3, size: f32, shape: Shape, color: Vec4, seed: f32, age: f32) {
        self.sprites.push(Sprite { kind, at, size, shape, color, seed, age, ends: Vec2::new(0.0, 1.0) });
    }

    pub fn streak(&mut self, tail: Vec3, head: Vec3, width: f32, color: Vec3) {
        // Whatever goes this fast through water leaves a thread of bubbles.
        let dice = (self.now * 60.0 + head.x * 3.7 + head.z * 1.3).rem_euclid(1.0);
        if self.drowned && dice < 0.45 && tail.distance_squared(head) > 1.0 {
            self.puffs.push(Puff {
                kind: Kind::Bubbles,
                born: self.now,
                life: 0.45 + dice,
                at: tail.lerp(head, dice * 2.0),
                velocity: Vec3::ZERO,
                drag: 1.0,
                size: Vec2::new(width * 1.5 + 0.1, width * 2.5 + 0.7),
                color: FOAM,
                hide: 0.55,
                seed: dice * 2.0,
                weight: -3.0,
            });
        }
        self.push(Kind::Streak, (tail + head) / 2.0, width, Shape::Along(tail, head), color.extend(0.0), 0.0, 0.0);
    }

    pub fn beam(&mut self, from: Vec3, to: Vec3, width: f32, color: Vec3, time: f32) {
        if self.drowned {
            // Each part of it is as far off as it is, and the water round it boils.
            const PARTS: usize = 10;
            for part in 0..PARTS {
                let [a, b] = [part, part + 1].map(|end| from.lerp(to, end as f32 / PARTS as f32));
                self.push(Kind::Beam, (a + b) / 2.0, width, Shape::Along(a, b), (color * 0.8).extend(0.0), 0.3, time);
                let dice = (self.now * 97.0 + part as f32 * 0.37 + from.x).rem_euclid(1.0);
                if dice < 0.3 && from.distance_squared(to) > 400.0 {
                    self.puffs.push(Puff {
                        kind: Kind::Bubbles,
                        born: self.now,
                        life: 0.9 + 3.0 * dice,
                        at: a.lerp(b, dice * 3.3),
                        velocity: Vec3::Y * 2.0,
                        drag: 1.0,
                        size: Vec2::new(width * 0.8, width * 1.6 + 2.4),
                        color: FOAM,
                        hide: 0.7,
                        seed: dice * 3.3,
                        weight: -8.0,
                    });
                }
            }
            return;
        }
        self.push(Kind::Beam, from.lerp(to, 0.1), width, Shape::Along(from, to), color.extend(0.0), 0.3, time);
    }

    /// A ribbon of smoke through points from newest to oldest.
    pub fn trail(&mut self, points: Vec<Vec3>, width: Vec2, color: Vec3, hide: f32, seed: f32) {
        let (color, hide) = if self.drowned { (FOAM * self.lit(points[0]) * 0.8, hide * 0.5) } else { (color, hide) };
        self.ribbons.push(Ribbon { points, width, color, hide, seed });
    }

    /// An engine's flame: a chain of glows with bright knots where the shocks cross.
    /// `white` is how much hotter than usual it burns, from 0 to 1.
    #[allow(clippy::too_many_arguments)]
    pub fn flame(&mut self, at: Vec3, along: Vec3, bore: f32, power: f32, white: f32, time: f32, burns: Burns) {
        // Under water it is short and nearly white.
        let (power, white) = if self.drowned { (power * 0.55, white.max(0.35)) } else { (power, white) };
        let burn = |usual: Vec3, hotter: Vec3| burns.light(usual).lerp(hotter, white);
        if power < 0.02 {
            return;
        }
        let length = bore * (2.5 + 19.0 * power);
        // Fewer from far away and end on, where they lie over each other. They are brighter to match.
        let seen = (self.eye - at).normalize_or(Vec3::Y).cross(along).length();
        let n = (46.0 * (0.3 + 0.7 * seen) * (70.0 / self.eye.distance(at).max(70.0)).max(0.3)).round() as i32;
        let share = 46.0 / n as f32;
        let flick = 1.0 + 0.06 * (time * 91.0).sin() + 0.05 * (time * 57.0 + 1.0).sin();
        for i in 0..n {
            let t = i as f32 / n as f32;
            let p = at + along * length * flick * t.powf(1.15);
            let knots = 0.55 + 0.75 * (0.5 + 0.5 * (t * 30.0 / (1.0 + power)).cos()).powi(3);
            let taper = (1.0 - t).powf(0.75);
            let core = burn(Vec3::new(2.6, 3.4, 5.2), Vec3::new(6.5, 7.0, 8.0)) * (1.0 - t * 1.6).max(0.0);
            let sheath = burn(Vec3::new(3.4, 0.95, 0.2), Vec3::new(2.2, 2.9, 4.4)) * (0.35 + 0.65 * t) * (1.0 - t);
            let size = bore * (0.75 + 0.75 * t) * (0.45 + 0.55 * taper);
            self.glow(p, size, (core * knots + sheath * 0.5) * power.powf(0.7) * 0.42 * share);
            self.glow(p, size * 2.1, sheath * power * 0.13 * share);
        }
        self.glow(at, bore * (2.0 + 3.0 * power), burns.light(Vec3::new(3.0, 2.6, 2.6)) * power * 0.7);
        self.glow(at, bore * (6.0 + 9.0 * power), burn(Vec3::new(1.2, 0.5, 0.2), Vec3::new(1.4, 1.8, 2.8)) * power * 0.14);
    }

    /// A tongue of fire that is fixed to a nozzle for as long as it is drawn: narrow and white at the root, wide and
    /// ragged at its end, which is `reach` from there. `wide` is half of how wide that is, `hard` how bright it is.
    #[allow(clippy::too_many_arguments)]
    pub fn jet(&mut self, at: Vec3, reach: Vec3, wide: f32, hard: f32, seed: f32, time: f32, burns: Burns) {
        // The seed is also where it is in the clouds, so the fire runs outward as that changes.
        let seed = (seed - time * 0.16).rem_euclid(1.0);
        let reach = if self.drowned { reach * 0.5 } else { reach };
        let color = burns.fire(1.5 * hard.min(1.2)).extend(0.3 * hard.min(1.0));
        self.push(Kind::Jet, at, wide, Shape::Along(at, at + reach), color, seed, 0.0);
    }

    /// A fireball with sparks, smoke, a flash and a shock ring.
    pub fn explosion(&mut self, at: Vec3, size: f32, dice: &mut Dice) {
        if self.drowned {
            return self.burst(at, size, dice);
        }
        let born = self.now;
        let base = Puff {
            kind: Kind::Fire,
            born,
            life: 1.0,
            at,
            velocity: Vec3::ZERO,
            drag: 3.0,
            size: Vec2::ONE,
            color: Vec3::ONE,
            hide: 1.0,
            seed: 0.0,
            weight: 0.0,
        };
        let color = Vec3::new(5.0, 3.0, 1.4);
        self.puff(Puff { kind: Kind::Glow, life: 0.16, size: Vec2::new(size * 2.9, size * 1.5), color, hide: 0.0, ..base });
        // The first bright burst, over in a moment.
        for _ in 0..4 {
            let d = dice.ball();
            self.puff(Puff {
                at: at + d * size * 0.2,
                velocity: d * size * 3.0,
                life: dice.range(0.3, 0.5),
                size: Vec2::new(size * 0.4, size * dice.range(0.9, 1.15)),
                color: Vec3::splat(1.35),
                seed: dice.unit(),
                ..base
            });
        }
        // Then clouds that burn from orange to black as they roll outward and climb.
        for _ in 0..8 {
            let d = (dice.ball() + Vec3::Y * 0.25).normalize_or(Vec3::Y) * dice.range(0.55, 1.0);
            self.puff(Puff {
                at: at + d * size * 0.3,
                velocity: d * size * 3.6,
                life: dice.range(0.7, 1.5),
                size: Vec2::new(size * 0.3, size * dice.range(0.55, 0.9)),
                color: Vec3::splat(0.95),
                hide: 0.95,
                seed: dice.unit(),
                weight: -5.0,
                ..base
            });
        }
        for _ in 0..4 {
            let d = dice.ball();
            self.puff(Puff {
                kind: Kind::Smoke,
                born: born + dice.range(0.15, 0.4),
                at: at + d * size * 0.7,
                velocity: d * size * 0.7 + Vec3::Y * size * 0.35,
                drag: 0.8,
                life: dice.range(1.6, 2.8),
                size: Vec2::new(size * 0.6, size * dice.range(1.0, 1.4)),
                color: Vec3::splat(0.11),
                hide: 0.6,
                seed: dice.unit(),
                ..base
            });
        }
        for _ in 0..30 {
            let d = dice.ball().normalize_or_zero();
            self.puff(Puff {
                kind: Kind::Streak,
                velocity: d * size * dice.range(5.0, 17.0),
                drag: 1.6,
                life: dice.range(0.4, 1.3),
                size: Vec2::new(size * 0.035, size * 0.012),
                color: Vec3::new(9.0, 4.0, 1.1),
                hide: 0.0,
                seed: dice.unit(),
                weight: 12.0,
                ..base
            });
        }
    }

    /// Leaves out what can't be seen, what is so near that it would only blind, and some of the smoke
    /// and fire when there is too much.
    fn thin(&mut self, sprites: &mut Vec<Sprite>, camera: &Transform, lens: &Projection, seconds: f32) {
        let (tall, aspect) = match lens {
            Projection::Perspective(lens) => ((lens.fov / 2.0).tan(), lens.aspect_ratio),
            _ => (0.5, 1.6),
        };
        let (eye, ahead) = (camera.translation, camera.forward().as_vec3());
        let cloud = |s: &Sprite| matches!(s.kind, Kind::Smoke | Kind::Fire | Kind::Bubbles);
        let mut layers = 0.0;
        let thinned = self.thinned;
        sprites.retain_mut(|s| {
            let off = s.at - eye;
            let reach = match s.shape {
                Shape::Along(tail, head) => tail.distance(head) / 2.0 + s.size,
                _ => s.size * 1.5,
            };
            if off.dot(ahead) < -reach {
                return false;
            }
            if !cloud(s) {
                return true;
            }
            let near = smoothstep(0.5, 1.6, off.length() / s.size.max(0.01));
            s.color.w *= near;
            if s.color.w < 0.012 {
                return false;
            }
            let high = s.size / (off.length().max(0.1) * tall);
            layers += (high * high * std::f32::consts::FRAC_PI_4 / aspect).min(1.0);
            // The same ones each frame, and they fade, so nothing flickers.
            s.color.w *= smoothstep(0.0, 0.2, (s.seed * 7.13).fract() - thinned * 1.2 + 0.2);
            s.color.w >= 0.012
        });
        let wanted = (1.0 - LAYERS / layers.max(LAYERS)).min(0.8);
        self.thinned += (wanted - self.thinned) * (seconds * 9.0).min(1.0);
        if self.thinned < 0.01 {
            self.thinned = 0.0;
        }
    }

    fn live(&mut self) {
        let now = self.now;
        self.puffs.retain(|p| now < p.born + p.life);
        let extra = self.puffs.len().saturating_sub(MOST);
        self.puffs.drain(..extra);
        for i in 0..self.puffs.len() {
            let p = self.puffs[i];
            let a = now - p.born;
            if a < 0.0 {
                continue;
            }
            let t = a / p.life;
            let weight = if self.weightless { 0.0 } else { p.weight };
            let far = if p.drag > 0.01 { (1.0 - (-p.drag * a).exp()) / p.drag } else { a };
            let at = p.at + p.velocity * far - Vec3::Y * 0.5 * weight * a * a;
            let grown = p.size.x + (p.size.y - p.size.x) * (1.0 - (1.0 - t).powi(3));
            let fade = 1.0 - t;
            // Clouds roll over the ground instead of being cut off by it.
            let ground = if p.at.y < -1.0 { self.floor } else { 0.0 };
            let at = if matches!(p.kind, Kind::Smoke | Kind::Fire | Kind::Bubbles) {
                at.with_y(at.y.max(ground + grown * 0.55))
            } else {
                at
            };
            match p.kind {
                Kind::Smoke | Kind::Bubbles => {
                    let color = if self.drowned { p.color * self.lit(at) } else { p.color };
                    let show = p.hide * fade.powf(1.2) * (a * 9.0).min(1.0);
                    self.push(p.kind, at, grown, Shape::Billboard(p.seed * 6.3 + a * 0.2), color.extend(show), p.seed, t);
                }
                Kind::Hollow => {
                    let bright = (self.lit(at) * 0.8).min(2.0);
                    self.push(p.kind, at, grown, Shape::Billboard(0.0), (p.color * bright).extend(p.hide), p.seed, t);
                }
                Kind::Fire => self.push(
                    p.kind,
                    at,
                    grown,
                    Shape::Billboard(p.seed * 6.3),
                    p.color.extend(p.hide * (fade * 2.2).min(1.0)),
                    p.seed,
                    t,
                ),
                Kind::Streak => {
                    let v = p.velocity * (-p.drag * a).exp() - Vec3::Y * weight * a;
                    self.streak(at - v * a.min(0.05), at, grown, p.color * fade);
                }
                Kind::Ring => self.push(
                    p.kind,
                    at,
                    grown,
                    Shape::Flat(p.velocity.normalize_or(Vec3::Y)),
                    (p.color * fade * fade).extend(p.hide * fade),
                    p.seed,
                    t,
                ),
                Kind::Arc | Kind::Jet => {
                    // Lightning is in another place every few frames.
                    let seed = if p.kind == Kind::Arc { (p.seed + (a * 40.0).floor() * 0.37).fract() } else { p.seed };
                    let shape = Shape::Along(p.at, p.at + p.velocity);
                    self.push(p.kind, p.at, grown, shape, (p.color * fade).extend(p.hide * fade), seed, t);
                }
                Kind::Star => {
                    self.push(p.kind, at, grown, Shape::Billboard(p.seed * 6.3), (p.color * fade).extend(0.0), p.seed, t)
                }
                _ => {
                    self.push(p.kind, at, grown, Shape::Billboard(0.0), (p.color * fade * fade).extend(p.hide * fade), p.seed, t)
                }
            }
        }
    }
}

/// One tile of cloud, with how it slopes across and down, and a softer one for bending the first.
/// Working clouds out for every dot on the screen is what made big explosions slow.
pub(crate) fn clouds() -> Image {
    // It is the same everywhere, and takes a while.
    static CLOUDS: LazyLock<Image> = LazyLock::new(work_out_clouds);
    CLOUDS.clone()
}

fn work_out_clouds() -> Image {
    const SIZE: usize = 512;
    let lattice = |x: usize, y: usize, seed: u32| {
        let mut h = (x as u32).wrapping_mul(0x8da6_b343) ^ (y as u32).wrapping_mul(0xd816_3841) ^ seed.wrapping_mul(0xcb1a_b31f);
        h = (h ^ (h >> 15)).wrapping_mul(0x2c1b_3c6d);
        h = (h ^ (h >> 12)).wrapping_mul(0x297a_2d39);
        ((h ^ (h >> 15)) >> 8) as f32 / 16_777_216.0
    };
    // Noise that comes round again after `cells`.
    let noise = |x: usize, y: usize, cells: usize, seed: u32| {
        let step = SIZE / cells;
        let ease = |a: usize| {
            let f = (a % step) as f32 / step as f32;
            f * f * (3.0 - 2.0 * f)
        };
        let (i, j, u, v) = (x / step, y / step, ease(x), ease(y));
        let at = |a: usize, b: usize| lattice((i + a) % cells, (j + b) % cells, seed);
        at(0, 0).lerp(at(1, 0), u).lerp(at(0, 1).lerp(at(1, 1), u), v)
    };
    let places = (0..SIZE * SIZE).map(|i| (i % SIZE, i / SIZE));
    let octaves = [(8, 0.5), (16, 0.27), (32, 0.15), (64, 0.1), (128, 0.06)];
    let cloud: Vec<f32> = places
        .clone()
        .map(|(x, y)| octaves.iter().enumerate().map(|(seed, (cells, share))| noise(x, y, *cells, seed as u32) * share).sum())
        .collect();
    let mut level: Vec<[f32; 4]> = places
        .map(|(x, y)| {
            let n = cloud[y * SIZE + x];
            let slope = |x: usize, y: usize| (cloud[(y % SIZE) * SIZE + x % SIZE] - n) * 2.0 + 0.5;
            [n, slope(x + 6, y), slope(x, y + 6), noise(x, y, 8, 9)]
        })
        .collect();
    let bytes = |level: &[[f32; 4]]| level.iter().flatten().map(|v| (v * 255.0).round() as u8).collect::<Vec<u8>>();
    let extent = Extent3d { width: SIZE as u32, height: SIZE as u32, depth_or_array_layers: 1 };
    let mut data = bytes(&level);
    let mut image =
        Image::new(extent, TextureDimension::D2, data.clone(), TextureFormat::Rgba8Unorm, RenderAssetUsages::RENDER_WORLD);
    let mut size = SIZE;
    while size > 1 {
        size /= 2;
        let of = |x: usize, y: usize| Vec4::from_array(level[y * size * 2 + x]);
        level = (0..size * size)
            .map(|i| (i % size * 2, i / size * 2))
            .map(|(x, y)| ((of(x, y) + of(x + 1, y) + of(x, y + 1) + of(x + 1, y + 1)) / 4.0).to_array())
            .collect();
        data.extend(bytes(&level));
    }
    image.texture_descriptor.mip_level_count = SIZE.ilog2() + 1;
    image.data = Some(data);
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..default()
    });
    image
}

#[derive(Component)]
pub struct FxMesh;

/// A mesh that is never drawn or changed, laid out like one that is made anew in every frame. Bevy keeps meshes of one layout
/// together in a buffer of the graphics card. If the changing one were alone in it, that buffer and the list of what is in
/// it, 4 MB long, would be thrown away and made again each time.
#[derive(Component)]
pub struct KeepsRoom(pub Handle<Mesh>);

/// Stands for how softly it fades into the ground where there is none. The shader knows it too.
const NO_GROUND: f32 = 200.0;

/// One mesh of these, drawn in this order.
fn mesh_of(quads: &[([Vec3; 4], Sprite)], order: &[(f32, u32)], bottomless: bool) -> Mesh {
    // Never empty, so there is always a mesh to draw.
    let n = order.len().max(1);
    let (mut p, mut nrm, mut uv, mut uvb, mut col, mut idx) = (
        Vec::with_capacity(n * 4),
        Vec::with_capacity(n * 4),
        Vec::with_capacity(n * 4),
        Vec::with_capacity(n * 4),
        Vec::with_capacity(n * 4),
        Vec::with_capacity(n * 6),
    );
    for (c, s) in order.iter().map(|(_, index)| &quads[*index as usize]) {
        let b = p.len() as u32;
        for (k, v) in c.iter().enumerate() {
            p.push(v.to_array());
            nrm.push([0.0, 1.0, 0.0]);
            let end = if k < 2 { s.ends.x } else { s.ends.y };
            uv.push([if k == 0 || k == 3 { 0.0 } else { 1.0 }, end]);
            // How many eighths of a meter over the ground it fades out in, so that the ground
            // doesn't cut it off along a line.
            let soft = if bottomless {
                NO_GROUND
            } else if matches!(s.shape, Shape::Billboard(_)) {
                (s.size * 0.5).min(if s.kind == Kind::Glow { 14.0 } else { 4.0 }) * 8.0
            } else {
                0.0
            };
            uvb.push([s.kind as u32 as f32 + s.seed.fract().clamp(0.001, 0.99), soft.floor() + s.age.clamp(0.0, 0.999)]);
            col.push(s.color.to_array());
        }
        idx.extend([b, b + 1, b + 2, b, b + 2, b + 3]);
    }
    if p.is_empty() {
        p = vec![[0.0; 3]; 3];
        nrm = vec![[0.0, 1.0, 0.0]; 3];
        uv = vec![[0.0; 2]; 3];
        uvb = vec![[0.0; 2]; 3];
        col = vec![[0.0; 4]; 3];
        idx = vec![0, 1, 2];
    }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, p)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, nrm)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, uvb)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, col)
        .with_inserted_indices(Indices::U32(idx))
}

/// A mesh that shows nothing, until there is something to show.
pub(crate) fn nothing() -> Mesh {
    mesh_of(&[], &[], false)
}

/// What all effects are drawn with. `sun` is toward it, for the side that smoke is lit from.
pub(crate) fn paint(sun: Vec3, materials: &mut Assets<FxMaterial>, images: &mut Assets<Image>) -> MeshMaterial3d<FxMaterial> {
    MeshMaterial3d(materials.add(FxMaterial { sun: sun.extend(0.0), clouds: images.add(clouds()) }))
}

/// The one mesh that every effect is drawn with, under `parent`.
/// `sun` is toward it, for the side that smoke is lit from.
pub fn spawn(
    commands: &mut Commands,
    parent: Entity,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<FxMaterial>,
    images: &mut Assets<Image>,
    sun: Vec3,
) {
    commands.spawn((KeepsRoom(meshes.add(nothing())), ChildOf(parent)));
    commands.spawn((
        FxMesh,
        Mesh3d(meshes.add(nothing())),
        paint(sun, materials, images),
        NoFrustumCulling,
        NotShadowCaster,
        NotShadowReceiver,
        ChildOf(parent),
    ));
}

/// Takes from a sprite what the water between it and the eye swallows. The haze does that for everything else.
fn drown(sprite: &mut Sprite, eye: Vec3) {
    let left = (-SWALLOWS * sprite.at.distance(eye)).exp();
    let color = sprite.color.truncate() * left;
    // What hides something is the color of water from afar. A flame isn't there for long enough to matter.
    let hides = matches!(sprite.kind, Kind::Smoke | Kind::Bubbles | Kind::Hollow);
    sprite.color = if hides { color + WATER * (Vec3::ONE - left) } else { color }.extend(sprite.color.w);
}

/// How far off each is, squared, and which. In a battle there are thousands, too many to move about while they are
/// sorted and too many to work out anew how far off they are each time two are compared.
fn farthest_first(quads: &[([Vec3; 4], Sprite)], eye: Vec3) -> Vec<(f32, u32)> {
    let mut order: Vec<_> = quads.iter().zip(0..).map(|((_, s), index)| (s.at.distance_squared(eye), index)).collect();
    order.sort_unstable_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    order
}

impl Fx {
    /// This frame's sprites as one mesh, farthest first, for whoever looks from there.
    pub fn seen_from(&mut self, camera: &Transform, lens: &Projection, seconds: f32) -> Mesh {
        self.live();
        let eye = camera.translation;
        if self.drowned {
            let now = self.now;
            self.flashes.retain(|(_, born, _)| now - born < FLASHES);
            self.sprites.iter_mut().for_each(|sprite| drown(sprite, eye));
            for ribbon in &mut self.ribbons {
                let left = (-SWALLOWS * ribbon.points[0].distance(eye)).exp();
                ribbon.color = ribbon.color * left + WATER * (Vec3::ONE - left);
            }
        }
        self.eye = eye;
        let (right, up) = (camera.right().as_vec3(), camera.up().as_vec3());
        // The sun itself.
        if self.sun != Vec3::ZERO {
            let far = eye + self.sun * 30_000.0;
            self.glow(far, 620.0, Vec3::new(60.0, 54.0, 44.0));
            self.glow(far, 3600.0, Vec3::new(1.1, 0.85, 0.6));
        }
        let mut quads: Vec<([Vec3; 4], Sprite)> = Vec::with_capacity(self.sprites.len());
        let mut sprites = std::mem::take(&mut self.sprites);
        self.thin(&mut sprites, camera, lens, seconds);
        for s in sprites {
            let (a, b) = match s.shape {
                Shape::Billboard(r) => {
                    let (sn, cs) = r.sin_cos();
                    ((right * cs + up * sn) * s.size, (up * cs - right * sn) * s.size)
                }
                Shape::Along(tail, head) => {
                    let d = head - tail;
                    (d.cross(eye - s.at).normalize_or(right) * s.size, d / 2.0)
                }
                Shape::Flat(n) => {
                    let x = n.any_orthonormal_vector();
                    (x * s.size, n.cross(x) * s.size)
                }
            };
            let m = match s.shape {
                Shape::Along(tail, head) => (tail + head) / 2.0,
                _ => s.at,
            };
            quads.push(([m - a - b, m + a - b, m + a + b, m - a + b], s));
        }
        for ribbon in std::mem::take(&mut self.ribbons) {
            ribbon.quads(eye, &mut quads);
        }
        mesh_of(&quads, &farthest_first(&quads, eye), self.bottomless)
    }
}

/// Turns this frame's sprites into the mesh.
pub fn draw(
    mut fx: ResMut<Fx>,
    time: Res<Time>,
    camera: Single<(&Transform, &Projection), crate::voyage::Main>,
    mesh: Single<&Mesh3d, With<FxMesh>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let (camera, lens) = *camera;
    let seen = fx.seen_from(camera, lens, time.delta_secs());
    let _ = meshes.insert(mesh.0.id(), seen);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn many() -> Vec<([Vec3; 4], Sprite)> {
        let mut dice = Dice(5);
        let mut one = |index: u32| {
            // Some are exactly as far off as others: those stay in the order they came in.
            let at = if index.is_multiple_of(7) { Vec3::X * 40.0 } else { dice.ball() * 300.0 };
            let (shape, color) = (Shape::Billboard(0.0), Vec4::ONE);
            let sprite = Sprite { kind: Kind::Smoke, at, size: 1.0, shape, color, seed: 0.5, age: 0.0, ends: Vec2::Y };
            ([at; 4], sprite)
        };
        (0..5_000).map(&mut one).collect()
    }

    #[test]
    fn what_is_farthest_is_drawn_first() {
        let (mut quads, eye) = (many(), Vec3::new(3.0, 9.0, -20.0));
        let order: Vec<Vec3> = farthest_first(&quads, eye).iter().map(|(_, index)| quads[*index as usize].1.at).collect();
        quads.sort_by(|a, b| b.1.at.distance_squared(eye).total_cmp(&a.1.at.distance_squared(eye)));
        assert_eq!(order, quads.iter().map(|quad| quad.1.at).collect::<Vec<_>>());
    }
}
