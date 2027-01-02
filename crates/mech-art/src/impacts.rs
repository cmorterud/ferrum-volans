//! What a shot does where it strikes and where it leaves the gun: flashes, sparks, molten metal,
//! dust, debris that falls and lies there, and the smoke of what still burns.
//!
//! Every weapon strikes in its own way, and metal, buildings and the deck each answer in theirs.
//! The scar itself is in `scars.rs`.

use crate::fx::{Dice, Fx, Kind, Puff};
use crate::loose::{Loose, Thing};
use crate::mech::Mech;
use bevy::prelude::*;
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weapon {
    /// A stream of heavy rounds.
    Rotary,
    /// One hard round, thrown much faster than those.
    Slug,
    /// One great explosive shell.
    Shell,
    /// The laser cannon.
    Beam,
    /// The great beam, which burns on and on. What it touches is struck again about twelve times a second.
    Ray,
    Missile,
    /// Each side's burns in its own color.
    Plasma {
        warm: bool,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    /// A mech.
    Armor,
    /// Buildings, cargo and walls: painted metal.
    Plating,
    /// The ground: ceramic over metal.
    Deck,
    /// The ground where it is flooded. It splashes, and keeps no scars.
    Water,
    /// Ice, whether it stands or is the ground.
    Ice,
    /// Nothing. It went off in flight.
    Air,
}

#[derive(Clone, Copy, Debug)]
pub struct Impact {
    pub weapon: Weapon,
    pub surface: Surface,
    pub at: Vec3,
    /// Out of the surface.
    pub out: Vec3,
    /// The way the shot was going.
    pub way: Vec3,
    /// How fast what was struck is moving.
    pub carried: Vec3,
    /// The part of a mech that was struck, for smoke that goes on rising from it.
    pub part: Option<(Entity, usize)>,
    /// How much brighter than white the shooter's side glows.
    pub tint: Vec3,
    /// How heavy the shot was next to the usual one of its kind. Beams don't ask.
    pub power: f32,
}

/// A shot leaving a gun.
#[derive(Clone, Copy, Debug)]
pub struct Shot {
    pub weapon: Weapon,
    pub at: Vec3,
    pub way: Vec3,
    pub carried: Vec3,
    /// Where the empty casing comes out, and which way.
    pub breech: Option<(Vec3, Vec3)>,
    /// The height of the ground under it, and whether that is ice.
    pub floor: f32,
    pub icy: bool,
    pub tint: Vec3,
    /// As for an [`Impact`].
    pub power: f32,
}

/// A place that goes on burning after a hit.
struct Ember {
    weapon: Weapon,
    /// It steams instead.
    ice: bool,
    at: Vec3,
    /// With one, `at` is in that part's space.
    part: Option<(Entity, usize)>,
    out: Vec3,
    born: f32,
    life: f32,
    tint: Vec3,
    owed: f32,
}

/// A light that goes with a flash.
#[derive(Clone, Copy)]
struct Flash {
    at: Vec3,
    color: Vec3,
    strength: f32,
    born: f32,
    life: f32,
    /// It is a fire: it flares up, flickers and goes out slowly.
    fire: bool,
}

impl Flash {
    /// How strong it still is.
    fn now(&self, now: f32) -> f32 {
        let age = now - self.born;
        let left = (1.0 - age / self.life).clamp(0.0, 1.0);
        if self.fire {
            let flickers = 1.0 + 0.16 * (age * 47.0 + self.at.x).sin() * (age * 29.0 + self.at.z).cos();
            return self.strength * left * (age / 0.06).min(1.0) * flickers;
        }
        self.strength * left * left
    }
}

/// Lights for flashes there can be at once, and how many of those there are without [`Impacts::bold`].
const LIGHTS: usize = 8;
const FEW_LIGHTS: usize = 3;
/// A flash at least this strong is a blast.
const BLAST: f32 = 7.0e7;
/// Seconds that a blast is remembered for.
const BLAST_LASTS: f32 = 1.2;

/// Something that went off, for whoever shows what it does to the air.
#[derive(Clone, Copy, Debug)]
pub struct Blast {
    pub at: Vec3,
    pub color: Vec3,
    /// About 1 for a missile, 3 for a great shell and more for a fuel tank.
    pub power: f32,
    /// By [`Fx::now`].
    pub born: f32,
    /// It left a gun, and didn't strike anything.
    pub muzzle: bool,
}
/// Places burning at once.
const EMBERS: usize = 36;
/// Nearer than this an effect has all its pieces, in meters.
const NEAR: f32 = 180.0;

#[derive(Resource)]
pub struct Impacts {
    dice: Dice,
    embers: Vec<Ember>,
    flashes: Vec<Flash>,
    blasts: Vec<Blast>,
    /// Whether what flashes now is a gun.
    firing: bool,
    /// How much of the fight's light falls on what is around it. 0 is a short flash and nothing more.
    pub bold: f32,
    /// Where it is seen from. Far off, an effect has fewer pieces.
    pub eye: Vec3,
}

impl Default for Impacts {
    fn default() -> Self {
        Self {
            dice: Dice(77),
            embers: Vec::new(),
            flashes: Vec::new(),
            blasts: Vec::new(),
            firing: false,
            bold: 0.0,
            eye: Vec3::ZERO,
        }
    }
}

#[derive(Component)]
pub struct FlashLight(usize);

const SPARK: Vec3 = Vec3::new(10.0, 5.4, 1.9);
const MOLTEN: Vec3 = Vec3::new(9.0, 3.0, 0.5);
const FOAM: Vec3 = crate::moves::FOAM;
const SNOW: Vec3 = Vec3::new(0.78, 0.87, 0.96);

fn puff(kind: Kind, born: f32, at: Vec3, life: f32, size: Vec2, color: Vec3) -> Puff {
    Puff { kind, born, life, at, velocity: Vec3::ZERO, drag: 0.0, size, color, hide: 0.0, seed: 0.0, weight: 0.0 }
}

impl Impacts {
    /// `most` pieces, or fewer far away.
    fn count(&self, most: f32, at: Vec3) -> usize {
        (most * self.share(at)).round() as usize
    }

    fn share(&self, at: Vec3) -> f32 {
        (NEAR / self.eye.distance(at).max(NEAR)).max(0.35)
    }

    /// The light of something that goes off and isn't a shot: what is round it is lit for as long as that lasts.
    pub fn light_up(&mut self, now: f32, at: Vec3, color: Vec3, strength: f32) {
        self.firing = false;
        self.flash(now, at, color, strength, 0.34);
    }

    fn flash(&mut self, now: f32, at: Vec3, color: Vec3, strength: f32, life: f32) {
        self.flashes.insert(0, Flash { at, color, strength, born: now, life, fire: false });
        if strength >= BLAST {
            // What leaves a gun is over sooner than what strikes.
            self.blasts.push(Blast { at, color, power: strength / 1.0e8, born: now, muzzle: self.firing });
        }
        if self.bold <= 0.0 {
            self.flashes.truncate(FEW_LIGHTS);
            return;
        }
        if strength >= BLAST && !self.firing {
            // The fire that is left lights what is around it for as long as it burns.
            let color = (color * Vec3::new(1.0, 0.62, 0.34)).normalize_or(color);
            self.flashes.push(Flash {
                at: at + Vec3::Y * 4.0,
                color,
                strength: strength * 0.9 * self.bold,
                born: now,
                life: 1.6,
                fire: true,
            });
        }
        // The weakest give way.
        while self.flashes.len() > LIGHTS {
            let left = |index: &usize| self.flashes[*index].now(now);
            let weakest = (0..self.flashes.len()).min_by(|a, b| left(a).total_cmp(&left(b))).unwrap_or(0);
            self.flashes.swap_remove(weakest);
        }
    }

    /// What went off lately.
    pub fn blasts(&self) -> &[Blast] {
        &self.blasts
    }

    /// A direction near `way`: 0 keeps to it and 1 is half of everywhere.
    fn cone(&mut self, way: Vec3, spread: f32) -> Vec3 {
        (way + self.dice.ball() * spread).normalize_or(way)
    }

    /// Sparks thrown along `way`.
    fn sparks(&mut self, fx: &mut Fx, i: &Impact, way: Vec3, spread: f32, count: usize, speed: Vec2, size: f32, color: Vec3) {
        for _ in 0..count {
            let mut to = self.cone(way, spread);
            // None go into the surface.
            to -= i.out * (to.dot(i.out).min(0.0) * 1.9);
            let life = self.dice.range(0.25, 0.85);
            fx.puff(Puff {
                velocity: to * self.dice.range(speed.x, speed.y) + i.carried * 0.6,
                drag: 1.3,
                weight: 26.0,
                ..puff(
                    Kind::Streak,
                    fx.now,
                    i.at + i.out * 0.2,
                    life,
                    Vec2::new(size, size * 0.3),
                    color * self.dice.range(0.6, 1.2),
                )
            });
        }
    }

    fn smoke(&mut self, fx: &mut Fx, i: &Impact, count: usize, speed: Vec2, size: Vec2, life: f32, color: Vec3, hide: f32) {
        for _ in 0..count {
            let way = self.cone(i.out, 0.75);
            fx.puff(Puff {
                velocity: way * self.dice.range(speed.x, speed.y) + i.carried * 0.35 + Vec3::Y * 1.5,
                drag: 2.4,
                hide,
                seed: self.dice.unit(),
                ..puff(
                    Kind::Smoke,
                    fx.now,
                    i.at + i.out * size.x * 0.4 + self.dice.ball() * size.x * 0.5,
                    life * self.dice.range(0.7, 1.3),
                    size * self.dice.range(0.75, 1.25),
                    color * self.dice.range(0.85, 1.1),
                )
            });
        }
    }

    /// Pieces of whatever was struck.
    fn debris(&mut self, fx: &Fx, loose: &mut Loose, i: &Impact, count: usize, speed: Vec2, size: Vec2, burning: bool) {
        for _ in 0..count {
            let thing = match i.surface {
                Surface::Deck => Thing::Chunk,
                Surface::Ice => Thing::Splinter,
                _ => Thing::Shard,
            };
            let way = self.cone(i.out, 0.85);
            let velocity = way * self.dice.range(speed.x, speed.y) + i.carried * 0.7;
            let size = self.dice.range(size.x, size.y);
            loose.throw(thing, i.at + i.out * (0.3 + size), velocity, size, burning && i.surface != Surface::Ice, fx.now);
        }
    }

    fn ring(&mut self, fx: &mut Fx, at: Vec3, out: Vec3, size: Vec2, life: f32, color: Vec3, hide: f32) {
        fx.puff(Puff {
            velocity: out,
            hide,
            seed: self.dice.unit(),
            ..puff(Kind::Ring, fx.now, at + out * 0.5, life, size, color)
        });
    }

    /// Dust thrown up in a column `high` meters high, which hangs there and falls apart. `size` is of a puff of it.
    fn spout(&mut self, fx: &mut Fx, i: &Impact, count: usize, high: f32, size: Vec2, color: Vec3) {
        const DRAG: f32 = 2.6;
        // Away from whoever fired, as far as it goes along the ground at all.
        let along = i.way - i.out * i.way.dot(i.out);
        for piece in 0..count {
            // The first of it goes highest and stays narrowest.
            let share = piece as f32 / count as f32;
            let way = i.out + along * 0.18 + self.dice.ball() * (0.06 + 0.2 * share);
            fx.puff(Puff {
                velocity: way * high * DRAG * self.dice.range(0.8, 1.05) * (1.0 - 0.72 * share),
                drag: DRAG,
                weight: 5.0,
                hide: 0.6,
                seed: self.dice.unit(),
                ..puff(
                    Kind::Smoke,
                    fx.now,
                    i.at,
                    self.dice.range(1.0, 1.7) * (0.8 + high * 0.01),
                    Vec2::new(size.x, size.y * self.dice.range(0.7, 1.2)),
                    color * self.dice.range(0.8, 1.05),
                )
            });
        }
    }

    /// Dust that a blast drives over the ground on all sides, as far as `far` meters.
    fn sweep(&mut self, fx: &mut Fx, at: Vec3, out: Vec3, count: usize, far: f32, color: Vec3) {
        const DRAG: f32 = 3.0;
        let (right, ahead) = out.any_orthonormal_pair();
        let turn = self.dice.range(0.0, TAU);
        for piece in 0..count {
            let (sin, cos) = (turn + piece as f32 / count as f32 * TAU).sin_cos();
            let to = right * cos + ahead * sin + out * self.dice.range(0.02, 0.14);
            fx.puff(Puff {
                velocity: to * far * DRAG * self.dice.range(0.7, 1.0),
                drag: DRAG,
                hide: 0.42,
                seed: self.dice.unit(),
                ..puff(
                    Kind::Smoke,
                    fx.now,
                    at + to * 2.0 + out * 0.6,
                    self.dice.range(0.9, 1.9),
                    Vec2::new(1.6, far * self.dice.range(0.16, 0.26)),
                    color,
                )
            });
        }
    }

    /// A great shell that strikes a mech drives fire and metal out of the far side of it.
    fn goes_through(&mut self, fx: &mut Fx, i: &Impact, power: f32) {
        /// About how thick a mech is, in meters.
        const THICK: f32 = 5.0;
        let from = i.at + i.way * THICK;
        fx.puff(Puff {
            velocity: i.way * 22.0 * power,
            hide: 0.3,
            seed: self.dice.unit(),
            ..puff(Kind::Jet, fx.now, from, 0.2, Vec2::new(3.6, 5.6) * power, Vec3::splat(2.2))
        });
        for _ in 0..self.count(16.0, i.at) {
            let life = self.dice.range(0.3, 0.8);
            fx.puff(Puff {
                velocity: self.cone(i.way, 0.35) * self.dice.range(70.0, 240.0) + i.carried * 0.6,
                drag: 1.5,
                weight: 26.0,
                ..puff(Kind::Streak, fx.now, from, life, Vec2::new(0.2, 0.06) * power, SPARK * self.dice.range(0.7, 1.3))
            });
        }
    }

    fn keep_burning(&mut self, now: f32, i: &Impact, mechs: &Query<&Mech>, life: f32) {
        // On a mech it stays with the part.
        let at = match i.part {
            Some((mech, part)) => match mechs.get(mech) {
                Ok(mech) => mech.to_part(part, i.at),
                Err(_) => return,
            },
            None => i.at,
        };
        if self.embers.len() == EMBERS {
            self.embers.remove(0);
        }
        let (weapon, part, out, tint) = (i.weapon, i.part, i.out, i.tint);
        let ice = i.surface == Surface::Ice;
        self.embers.push(Ember { weapon, ice, at, part, out, born: now, life, tint, owed: 0.0 });
    }

    /// Everything that flies when a shot strikes.
    pub fn strike(&mut self, fx: &mut Fx, loose: &mut Loose, mechs: &Query<&Mech>, i: &Impact) {
        self.firing = false;
        let now = fx.now;
        let share = self.share(i.at);
        let near = |most: f32| (most * share).round() as usize;
        let bounce = (i.way - i.out * 2.0 * i.way.dot(i.out).min(0.0)).normalize_or(i.out);
        let on_mech = i.surface == Surface::Armor;
        let p = i.power;
        if i.surface == Surface::Water {
            self.splash(fx, i);
            return;
        }
        let ice = i.surface == Surface::Ice;
        // What crumbles instead of tearing.
        let deck = ice || i.surface == Surface::Deck;
        let dust_color = if ice { SNOW } else { fx.dust() };
        match i.weapon {
            Weapon::Rotary | Weapon::Slug => {
                if i.weapon == Weapon::Slug {
                    self.punch(fx, i, bounce);
                }
                let (sparks, slow, dust, bits) = (
                    near(if ice {
                        4.0
                    } else if deck {
                        9.0
                    } else {
                        20.0
                    }),
                    near(if ice { 2.0 } else { 6.0 }),
                    near(if ice {
                        8.0
                    } else if deck {
                        5.0
                    } else {
                        2.0
                    }),
                    near(if ice { 5.0 } else { 3.0 }),
                );
                fx.puff(Puff {
                    velocity: i.carried,
                    ..puff(Kind::Glow, now, i.at + i.out * 0.6, 0.11, Vec2::new(9.0, 3.5) * p, Vec3::new(8.0, 4.6, 2.0))
                });
                fx.puff(Puff {
                    velocity: i.carried,
                    seed: self.dice.unit(),
                    ..puff(Kind::Star, now, i.at + i.out * 0.8, 0.085, Vec2::new(5.5, 8.0) * p, Vec3::new(9.0, 6.2, 3.4))
                });
                // It bursts as it goes in, and the fire comes back out of the hole.
                for _ in 0..near(if ice { 1.0 } else { 2.0 }) {
                    let way = self.cone(i.out + bounce * 0.3, 0.45);
                    fx.puff(Puff {
                        velocity: way * self.dice.range(18.0, 42.0) + i.carried * 0.8,
                        drag: 4.0,
                        hide: 0.8,
                        seed: self.dice.unit(),
                        ..puff(
                            Kind::Fire,
                            now,
                            i.at + i.out * 0.5,
                            self.dice.range(0.16, 0.32),
                            Vec2::new(0.9, self.dice.range(2.0, 3.2)) * p,
                            Vec3::splat(1.15),
                        )
                    });
                }
                self.sparks(fx, i, bounce, 0.5, sparks, Vec2::new(45.0, 165.0), 0.14, SPARK);
                self.sparks(fx, i, i.out, 1.0, slow, Vec2::new(10.0, 40.0), 0.16, SPARK * 0.8);
                if deck {
                    self.smoke(fx, i, dust, Vec2::new(8.0, 42.0), Vec2::new(0.9, 4.8) * p, 1.3, dust_color, 0.55);
                    // A spout as high as a mech.
                    self.spout(fx, i, near(4.0), 15.0 * p, Vec2::new(0.8, 3.0) * p, dust_color);
                } else {
                    self.smoke(fx, i, dust, Vec2::new(5.0, 18.0), Vec2::new(0.7, 3.4) * p, 0.9, Vec3::splat(0.3), 0.45);
                }
                self.debris(
                    fx,
                    loose,
                    i,
                    bits,
                    Vec2::new(12.0, 46.0),
                    if deck { Vec2::new(0.25, 0.7) } else { Vec2::new(0.15, 0.42) },
                    !deck,
                );
                self.flash(now, i.at + i.out * 1.5, Vec3::new(1.0, 0.7, 0.4), 2.4e7 * p, 0.1);
            }
            Weapon::Shell => {
                let size = if on_mech { 10.0 } else { 13.0 } * p;
                let (fire, sparks, dust, bits) = (
                    near(12.0),
                    near(if ice { 14.0 } else { 36.0 }),
                    near(if on_mech { 6.0 } else { 9.0 }),
                    near(if ice { 26.0 } else { 18.0 }),
                );
                fx.explosion(i.at + i.out * size * 0.2, size, &mut self.dice);
                // What it struck goes off a moment later.
                fx.now += 0.09;
                let off = (self.dice.ball() + i.out * 0.8) * size * 0.55;
                fx.explosion(i.at + off, size * 0.6, &mut self.dice);
                fx.now = now;
                fx.puff(puff(
                    Kind::Star,
                    now,
                    i.at + i.out * 2.0,
                    0.13,
                    Vec2::new(size * 2.4, size * 3.6),
                    Vec3::new(10.0, 7.4, 4.4),
                ));
                for _ in 0..fire {
                    // Blown back out of the hole it made.
                    let way = self.cone(i.out, 0.4);
                    let life = self.dice.range(0.35, 0.8);
                    fx.puff(Puff {
                        velocity: way * self.dice.range(40.0, 150.0) * p + i.carried * 0.5,
                        drag: 3.0,
                        hide: 0.85,
                        seed: self.dice.unit(),
                        ..puff(Kind::Fire, now, i.at + i.out, life, Vec2::new(1.8, 5.8) * p, Vec3::splat(0.95))
                    });
                }
                self.sparks(fx, i, i.out, 1.1, sparks, Vec2::new(60.0, 230.0), 0.2 * p, SPARK);
                if on_mech {
                    // And out of its back.
                    self.goes_through(fx, i, p);
                }
                self.smoke(
                    fx,
                    i,
                    dust,
                    Vec2::new(10.0, 70.0),
                    Vec2::new(2.6, 11.0) * p,
                    3.0,
                    if deck { dust_color } else { Vec3::splat(0.28) },
                    0.6,
                );
                if deck {
                    self.spout(fx, i, near(9.0), 46.0 * p, Vec2::new(2.2, 7.0) * p, dust_color);
                    self.sweep(fx, i.at, i.out, near(15.0), 30.0 * p, dust_color);
                }
                self.debris(fx, loose, i, bits, Vec2::new(26.0, 100.0), Vec2::new(0.4, 1.6), true);
                self.ring(fx, i.at, i.out, Vec2::new(3.0, size * 4.2), 0.45, Vec3::splat(0.8), 0.4);
                self.ring(fx, i.at, i.out, Vec2::new(2.0, size * 2.4), 0.22, Vec3::new(7.0, 4.2, 1.9), 0.0);
                self.flash(now, i.at + i.out * 5.0, Vec3::new(1.0, 0.62, 0.3), 3.0e8 * p, 0.45);
                self.keep_burning(now, i, mechs, 5.0);
            }
            Weapon::Beam => {
                let (drops, sparks, steam) = (near(26.0), near(if ice { 8.0 } else { 26.0 }), near(if ice { 20.0 } else { 5.0 }));
                let white = Vec3::splat(2.6) + i.tint * 1.3;
                fx.puff(Puff { velocity: i.carried, ..puff(Kind::Glow, now, i.at + i.out, 0.18, Vec2::new(12.5, 6.0), white) });
                fx.puff(Puff {
                    velocity: i.carried,
                    ..puff(
                        Kind::Glow,
                        now,
                        i.at + i.out * 0.6,
                        0.9,
                        Vec2::new(5.0, 2.0),
                        if ice { i.tint } else { Vec3::new(5.0, 2.4, 0.9) },
                    )
                });
                fx.puff(Puff {
                    velocity: i.carried,
                    seed: self.dice.unit(),
                    ..puff(Kind::Star, now, i.at + i.out, 0.16, Vec2::new(12.0, 19.0), Vec3::splat(4.0) + i.tint * 1.4)
                });
                self.ring(fx, i.at, i.out, Vec2::new(1.5, 14.0), 0.26, i.tint * 0.6 + 0.2, 0.0);
                // Metal or ice that was solid a moment ago. It is heavy and falls in arcs.
                for _ in 0..drops {
                    let way = self.cone(i.out * 0.8 + bounce * 0.5 + Vec3::Y * 0.3, 0.8);
                    let (life, size) = (self.dice.range(0.7, 1.9), self.dice.range(0.16, 0.36));
                    fx.puff(Puff {
                        velocity: way * self.dice.range(9.0, 46.0) + i.carried * 0.7,
                        drag: 0.5,
                        weight: 30.0,
                        ..puff(
                            Kind::Streak,
                            now,
                            i.at + i.out * 0.3,
                            life,
                            Vec2::new(size, size * 0.35),
                            if ice { SNOW } else { MOLTEN } * self.dice.range(0.8, 1.5),
                        )
                    });
                }
                self.sparks(fx, i, bounce, 0.7, sparks, Vec2::new(60.0, 210.0), 0.13, SPARK + i.tint);
                if ice {
                    // The ice is steam before it can run.
                    self.smoke(fx, i, steam, Vec2::new(18.0, 75.0), Vec2::new(1.8, 11.0), 2.4, SNOW, 0.5);
                    let bits = self.count(9.0, i.at);
                    self.debris(fx, loose, i, bits, Vec2::new(14.0, 48.0), Vec2::new(0.2, 0.7), false);
                } else {
                    self.smoke(fx, i, steam, Vec2::new(14.0, 40.0), Vec2::new(1.2, 6.0), 1.4, Vec3::splat(0.6), 0.4);
                }
                self.flash(now, i.at + i.out * 4.0, (i.tint * 0.2 + 0.6).normalize_or_zero(), 1.6e8, 0.3);
                self.keep_burning(now, i, mechs, 4.6);
            }
            Weapon::Ray => {
                // One bite of many: together they are a fountain of what was metal.
                let (drops, sparks, soot) = (near(9.0), near(if ice { 3.0 } else { 9.0 }), near(if on_mech { 1.0 } else { 2.0 }));
                let white = Vec3::splat(3.0) + i.tint * 1.3;
                fx.puff(Puff { velocity: i.carried, ..puff(Kind::Glow, now, i.at + i.out, 0.16, Vec2::new(15.0, 9.0), white) });
                fx.puff(Puff {
                    velocity: i.carried,
                    seed: self.dice.unit(),
                    ..puff(Kind::Star, now, i.at + i.out, 0.12, Vec2::new(13.0, 20.0), Vec3::splat(3.0) + i.tint * 1.4)
                });
                for _ in 0..drops {
                    let way = self.cone(i.out + bounce * 0.4 + Vec3::Y * 0.4, 0.7);
                    let (life, size) = (self.dice.range(0.6, 1.8), self.dice.range(0.2, 0.46));
                    fx.puff(Puff {
                        velocity: way * self.dice.range(18.0, 75.0) + i.carried * 0.7,
                        drag: 0.5,
                        weight: 30.0,
                        ..puff(
                            Kind::Streak,
                            now,
                            i.at + i.out * 0.3,
                            life,
                            Vec2::new(size, size * 0.35),
                            if ice { SNOW } else { MOLTEN } * self.dice.range(1.0, 1.8),
                        )
                    });
                }
                self.sparks(fx, i, bounce, 0.7, sparks, Vec2::new(90.0, 260.0), 0.16, SPARK + i.tint);
                if ice {
                    // The ice is steam before it can run.
                    let steam = self.count(4.0, i.at);
                    self.smoke(fx, i, steam, Vec2::new(18.0, 75.0), Vec2::new(1.8, 11.0), 2.2, SNOW, 0.45);
                } else {
                    let grey = if deck { fx.dust() * 0.6 } else { Vec3::splat(0.3) };
                    self.smoke(fx, i, soot, Vec2::new(16.0, 46.0), Vec2::new(1.8, 8.0), 1.6, grey, 0.45);
                }
                if self.dice.unit() < 0.35 {
                    self.debris(fx, loose, i, 1, Vec2::new(18.0, 60.0), Vec2::new(0.25, 0.8), true);
                }
                self.flash(now, i.at + i.out * 5.0, (i.tint * 0.2 + 0.6).normalize_or_zero(), 1.7e8, 0.13);
                if self.dice.unit() < 0.4 {
                    self.keep_burning(now, i, mechs, 4.0);
                }
            }
            Weapon::Missile => {
                let size = if on_mech { 6.6 } else { 7.8 } * p;
                let (soot, sparks, bits) = (near(6.0), near(14.0), near(6.0 * p));
                fx.explosion(i.at + i.out * size * 0.15, size, &mut self.dice);
                fx.puff(Puff {
                    velocity: i.carried,
                    seed: self.dice.unit(),
                    ..puff(Kind::Star, now, i.at + i.out * 1.5, 0.1, Vec2::new(size * 1.7, size * 2.6), Vec3::new(8.5, 5.6, 2.8))
                });
                self.sparks(fx, i, i.out, 0.9, sparks, Vec2::new(50.0, 170.0), 0.16, SPARK);
                self.smoke(
                    fx,
                    i,
                    soot,
                    Vec2::new(8.0, 34.0),
                    Vec2::new(2.0, 7.5) * p,
                    2.2,
                    if deck { dust_color * 0.75 } else { Vec3::splat(0.14) },
                    0.6,
                );
                if i.surface != Surface::Air {
                    if deck {
                        self.spout(fx, i, near(3.0), 20.0 * p, Vec2::new(1.3, 4.4) * p, dust_color * 0.85);
                    }
                    self.debris(fx, loose, i, bits, Vec2::new(18.0, 70.0), Vec2::new(0.25, 0.9), true);
                    self.ring(fx, i.at, i.out, Vec2::new(2.0, size * 2.9), 0.3, Vec3::splat(0.65), 0.16);
                    self.keep_burning(now, i, mechs, 2.6);
                }
                self.flash(now, i.at + i.out * 3.0, Vec3::new(1.0, 0.6, 0.28), 1.0e8 * p, 0.3);
            }
            Weapon::Plasma { .. } => {
                let (blobs, arcs, sparks) = (near(22.0), near(7.0), near(14.0));
                fx.puff(Puff {
                    velocity: i.carried,
                    ..puff(Kind::Glow, now, i.at + i.out, 0.3, Vec2::new(16.0, 6.0) * p, i.tint * 1.2 + 0.8)
                });
                fx.puff(Puff {
                    velocity: i.carried,
                    seed: self.dice.unit(),
                    ..puff(Kind::Star, now, i.at + i.out, 0.14, Vec2::new(10.0, 17.0) * p, i.tint * 1.5 + 2.4)
                });
                // It splashes and runs along whatever it struck.
                for _ in 0..blobs {
                    let mut way = self.dice.ball().normalize_or(i.out);
                    way = (way - i.out * way.dot(i.out) * 0.85 + i.out * 0.22).normalize_or(i.out);
                    let life = self.dice.range(0.3, 0.8);
                    fx.puff(Puff {
                        velocity: way * self.dice.range(18.0, 80.0) * p + i.carried * 0.8,
                        drag: 3.2,
                        weight: 9.0,
                        ..puff(
                            Kind::Glow,
                            now,
                            i.at + i.out * 0.5,
                            life,
                            Vec2::new(2.7, 0.6) * p,
                            i.tint * self.dice.range(0.8, 1.6) + 0.3,
                        )
                    });
                }
                for _ in 0..arcs {
                    let way = self.cone(i.out, 1.4);
                    let late = self.dice.range(0.0, 0.12);
                    fx.puff(Puff {
                        born: now + late,
                        velocity: way * self.dice.range(6.0, 16.0) * p,
                        seed: self.dice.unit(),
                        ..puff(Kind::Arc, now, i.at, 0.3, Vec2::splat(1.9), i.tint * 2.0 + 1.5)
                    });
                }
                self.sparks(fx, i, i.out, 0.9, sparks, Vec2::new(30.0, 130.0), 0.13, i.tint * 2.0 + 1.0);
                self.ring(fx, i.at, i.out, Vec2::new(2.0, 17.0) * p, 0.26, i.tint * 0.8 + 0.2, 0.0);
                self.ring(fx, i.at, i.out, Vec2::new(1.0, 11.0) * p, 0.5, i.tint * 0.45, 0.0);
                self.flash(now, i.at + i.out * 3.0, i.tint.normalize_or_zero(), 1.0e8 * p, 0.4);
                if ice {
                    let steam = self.count(8.0, i.at);
                    self.smoke(fx, i, steam, Vec2::new(8.0, 30.0), Vec2::new(1.4, 6.5), 1.8, SNOW, 0.42);
                }
                if i.surface != Surface::Air {
                    self.keep_burning(now, i, mechs, 2.8);
                }
            }
        }
    }

    /// What a slug has over the rounds of a gatling as it goes in: a white blow with a ring round it, and a fan of splinters
    /// that fly off long and flat.
    fn punch(&mut self, fx: &mut Fx, i: &Impact, bounce: Vec3) {
        let (now, p) = (fx.now, i.power);
        fx.puff(Puff {
            velocity: i.carried,
            seed: self.dice.unit(),
            ..puff(Kind::Star, now, i.at + i.out, 0.06, Vec2::new(10.0, 15.0) * p, Vec3::new(11.0, 8.6, 5.6))
        });
        self.ring(fx, i.at + i.out * 0.6, i.out, Vec2::new(1.0, 9.0) * p, 0.16, Vec3::new(1.5, 1.15, 0.8), 0.05);
        let splinters = self.count(14.0, i.at);
        self.sparks(fx, i, bounce, 0.22, splinters, Vec2::new(130.0, 290.0), 0.17, SPARK * 1.2);
        self.flash(now, i.at + i.out * 2.0, Vec3::new(1.0, 0.8, 0.55), 5.0e7 * p, 0.07);
    }

    /// What a shot does to water: it stands up in a column, falls back and leaves a ring.
    fn splash(&mut self, fx: &mut Fx, i: &Impact) {
        let now = fx.now;
        // How high it goes, in meters, how wide its foot is, and how much of it there is.
        let (high, wide, most) = match i.weapon {
            Weapon::Rotary => (13.0, 0.7, 5.0),
            Weapon::Slug => (22.0, 0.8, 7.0),
            Weapon::Plasma { .. } => (12.0, 1.8, 9.0),
            Weapon::Missile => (26.0, 2.6, 14.0),
            Weapon::Beam => (30.0, 2.2, 16.0),
            Weapon::Shell => (46.0, 4.0, 26.0),
            // One bite of many.
            Weapon::Ray => (24.0, 3.2, 6.0),
        };
        let (high, wide) = (high * i.power, wide * i.power);
        const FALL: f32 = 34.0;
        let count = self.count(most, i.at);
        let speed = (2.0 * FALL * high).sqrt();
        for piece in 0..count {
            // The middle of it goes straight up and highest.
            let share = piece as f32 / count as f32;
            let way = Vec3::Y + self.dice.ball() * Vec3::new(0.42, 0.0, 0.42) * share + i.way * Vec3::new(0.12, 0.0, 0.12);
            let rise = speed * self.dice.range(0.75, 1.0) * (1.0 - 0.6 * share);
            let life = (rise / FALL * 1.9).max(0.4);
            fx.puff(Puff {
                velocity: way * rise,
                weight: FALL,
                hide: 0.62,
                seed: self.dice.unit(),
                ..puff(Kind::Smoke, now, i.at, life, Vec2::new(wide * 0.7, wide * self.dice.range(1.5, 2.4)), FOAM)
            });
        }
        // Drops, which catch the light.
        for _ in 0..self.count(most * 1.4, i.at) {
            let way = self.cone(Vec3::Y, 0.55);
            let life = self.dice.range(0.5, 1.2);
            fx.puff(Puff {
                velocity: way * speed * self.dice.range(0.5, 1.25),
                weight: FALL,
                hide: 0.3,
                ..puff(Kind::Streak, now, i.at, life, Vec2::new(0.16, 0.08), Vec3::new(1.3, 0.9, 0.75))
            });
        }
        self.ring(fx, i.at + Vec3::Y * 0.3, Vec3::Y, Vec2::new(wide, wide * 7.0), 0.9, FOAM * 0.8, 0.3);
        match i.weapon {
            Weapon::Rotary | Weapon::Slug => {}
            Weapon::Shell | Weapon::Missile => {
                fx.explosion(i.at + Vec3::Y * 2.0, if i.weapon == Weapon::Shell { 8.0 } else { 5.0 }, &mut self.dice);
                self.flash(now, i.at + Vec3::Y * 4.0, Vec3::new(1.0, 0.6, 0.3), 9.0e7, 0.3);
            }
            Weapon::Beam | Weapon::Ray | Weapon::Plasma { .. } => {
                fx.puff(puff(Kind::Glow, now, i.at + Vec3::Y, 0.22, Vec2::new(12.0, 5.0), i.tint * 1.2 + 0.8));
                self.flash(now, i.at + Vec3::Y * 3.0, i.tint.normalize_or_zero(), 8.0e7, 0.3);
                // It boils.
                let steam = self.count(if i.weapon == Weapon::Ray { 2.0 } else { 5.0 }, i.at);
                self.smoke(fx, i, steam, Vec2::new(4.0, 16.0), Vec2::new(2.0, 9.0), 2.6, FOAM, 0.4);
            }
        }
    }

    /// The surge going to earth through a mech at `at`.
    pub fn shock(&mut self, fx: &mut Fx, at: Vec3, carried: Vec3) {
        self.firing = false;
        let (now, blue) = (fx.now, Vec3::new(1.6, 2.6, 8.0));
        for piece in 0..26 {
            let (sin, cos) = self.dice.range(0.0, TAU).sin_cos();
            let from = at + Vec3::new(cos * 3.4, self.dice.range(0.0, 15.0), sin * 3.4);
            let to = Vec3::new(self.dice.spread(5.0), -self.dice.range(3.0, 10.0), self.dice.spread(5.0));
            fx.puff(Puff {
                born: now + piece as f32 * 0.022,
                velocity: to,
                seed: self.dice.unit(),
                ..puff(Kind::Arc, now, from, 0.16, Vec2::splat(1.3), blue * 1.4)
            });
        }
        fx.puff(Puff { velocity: carried, ..puff(Kind::Glow, now, at + Vec3::Y * 7.0, 0.5, Vec2::new(30.0, 12.0), blue * 0.5) });
        self.ring(fx, at + Vec3::Y * 0.4, Vec3::Y, Vec2::new(4.0, 34.0), 0.5, blue * 0.5, 0.1);
        self.flash(now, at + Vec3::Y * 9.0, Vec3::new(0.45, 0.65, 1.0), 2.0e8, 0.5);
    }

    /// Two hammers go off at `at`, and the air before them bursts as far as `reach`: rings that race away down a
    /// cone, fire at the fists, and whatever lies about thrown along with it. `floor` is what is under it.
    pub fn clap(&mut self, fx: &mut Fx, at: Vec3, way: Vec3, reach: f32, floor: f32, surface: Surface) {
        self.firing = false;
        let (now, power) = (fx.now, reach / 42.0);
        for (piece, (from, wide, far, bright)) in
            [(1.5, 13.0, 0.25, 4.0), (4.0, 20.0, 0.55, 2.2), (6.0, 28.0, 0.85, 1.2), (8.0, 34.0, 1.05, 0.7)]
                .into_iter()
                .enumerate()
        {
            let life = 0.2 + 0.09 * piece as f32;
            fx.puff(Puff {
                velocity: way * reach * far * 3.2 / life.max(0.1) * 0.4,
                drag: 2.2,
                hide: 0.16,
                seed: self.dice.unit(),
                ..puff(
                    Kind::Ring,
                    now,
                    at + way * from,
                    life,
                    Vec2::new(3.0 + 2.0 * piece as f32, wide * power),
                    Vec3::new(1.5, 1.25, 1.0) * bright,
                )
            });
        }
        fx.puff(puff(Kind::Star, now, at + way * 2.0, 0.12, Vec2::new(20.0, 30.0) * power, Vec3::new(11.0, 8.0, 4.5)));
        fx.puff(puff(Kind::Glow, now, at + way * 3.0, 0.22, Vec2::new(44.0, 16.0) * power, Vec3::new(5.0, 3.1, 1.5)));
        // Fire rolls away from the fists, along with it.
        for _ in 0..self.count(6.0, at) {
            let to = self.cone(way, 0.42);
            fx.puff(Puff {
                velocity: to * self.dice.range(50.0, 135.0) * power,
                drag: 3.4,
                hide: 0.9,
                seed: self.dice.unit(),
                ..puff(
                    Kind::Fire,
                    now,
                    at + to * 6.0,
                    self.dice.range(0.2, 0.36),
                    Vec2::new(2.2, self.dice.range(4.0, 7.5) * power),
                    Vec3::splat(1.1),
                )
            });
        }
        for _ in 0..self.count(54.0, at) {
            let to = self.cone(way, 0.55);
            fx.puff(Puff {
                velocity: to * self.dice.range(90.0, 260.0) * power,
                drag: 1.8,
                weight: 22.0,
                ..puff(
                    Kind::Streak,
                    now,
                    at + to,
                    self.dice.range(0.25, 0.7),
                    Vec2::new(0.34, 0.1),
                    SPARK * self.dice.range(0.6, 1.3),
                )
            });
        }
        let color = match surface {
            Surface::Ice => SNOW,
            Surface::Water => FOAM,
            _ => fx.dust(),
        };
        for _ in 0..self.count(14.0, at) {
            let to = self.cone(way, 0.5);
            fx.puff(Puff {
                velocity: to * self.dice.range(60.0, 150.0) * power,
                drag: 2.6,
                hide: 0.3,
                seed: self.dice.unit(),
                ..puff(
                    Kind::Smoke,
                    now,
                    at + to * 4.0,
                    self.dice.range(0.7, 1.5),
                    Vec2::new(2.0, self.dice.range(6.0, 11.0)),
                    color,
                )
            });
        }
        // Near the ground it sweeps that clean, in a fan.
        if at.y - floor < 26.0 && surface != Surface::Air {
            let flat = way.with_y(0.0).normalize_or(Vec3::NEG_Z);
            let aside = flat.cross(Vec3::Y);
            let foot = Vec3::new(at.x, floor + 0.6, at.z);
            self.ring(fx, foot + flat * reach * 0.3, Vec3::Y, Vec2::new(5.0, reach * 0.8), 0.6, Vec3::splat(0.8), 0.4);
            for piece in 0..self.count(34.0, at) {
                let (sin, cos) = (self.dice.spread(0.85) + (piece % 3) as f32 * 0.05).sin_cos();
                let to = flat * cos + aside * sin;
                fx.puff(Puff {
                    velocity: to * self.dice.range(40.0, 150.0) * power + Vec3::Y * self.dice.range(1.0, 9.0),
                    drag: 2.5,
                    hide: 0.42,
                    seed: self.dice.unit(),
                    ..puff(
                        Kind::Smoke,
                        now,
                        foot + to * 5.0,
                        self.dice.range(1.1, 2.6),
                        Vec2::new(1.8, self.dice.range(5.0, 10.0)),
                        color,
                    )
                });
            }
        }
        self.flash(now, at + way * 4.0, Vec3::new(1.0, 0.72, 0.42), 4.5e8 * power, 0.25);
    }

    /// Fire and light where a shot leaves the gun, and the casing it leaves behind.
    pub fn fire(&mut self, fx: &mut Fx, loose: &mut Loose, s: &Shot) {
        self.firing = true;
        let now = fx.now;
        let side = s.way.cross(Vec3::Y).normalize_or(Vec3::X);
        let up = side.cross(s.way);
        let p = s.power;
        let share = self.share(s.at);
        let near = |most: f32| (most * share).round() as usize;
        let jet = |to: Vec3, wide: f32, life: f32, color: f32, seed: f32| Puff {
            velocity: to,
            hide: 0.25,
            seed,
            ..puff(Kind::Jet, now, s.at, life, Vec2::new(wide, wide * 1.15), Vec3::splat(color))
        };
        match s.weapon {
            Weapon::Rotary => {
                // No two are alike, and now and then one goes off much larger.
                let burst = p * if self.dice.unit() < 0.22 { 1.4 } else { self.dice.range(0.85, 1.1) };
                let long = 12.0 * burst;
                fx.puff(jet(s.way * long, 2.7 * burst, 0.075, 2.8, self.dice.unit()));
                fx.puff(jet(s.way * long * 0.55, 3.4 * burst, 0.05, 3.4, self.dice.unit()));
                // Gas out of the sides, somewhere else with every shot.
                let turn = self.dice.range(0.0, TAU);
                for k in 0..3 {
                    let (sin, cos) = (turn + k as f32 * TAU / 3.0).sin_cos();
                    let to = (side * cos + up * sin) * 4.6 + s.way * 2.4;
                    fx.puff(jet(to * burst, 1.3 * burst, 0.06, 2.2, self.dice.unit()));
                }
                fx.puff(Puff {
                    velocity: s.carried,
                    seed: self.dice.unit(),
                    ..puff(Kind::Star, now, s.at + s.way * 0.8, 0.065, Vec2::new(7.0, 9.0) * burst, Vec3::new(8.5, 5.4, 2.5))
                });
                fx.puff(Puff {
                    velocity: s.carried,
                    ..puff(Kind::Glow, now, s.at + s.way * 2.0, 0.09, Vec2::new(15.0, 8.0) * burst, Vec3::new(3.2, 1.8, 0.65))
                });
                self.ring(fx, s.at + s.way * 1.5, s.way, Vec2::new(0.8, 5.5) * burst, 0.11, Vec3::new(0.6, 0.45, 0.3), 0.05);
                for _ in 0..near(4.0) {
                    fx.puff(Puff {
                        velocity: self.cone(s.way, 0.3) * self.dice.range(80.0, 230.0) + s.carried,
                        drag: 2.6,
                        weight: 14.0,
                        ..puff(Kind::Streak, now, s.at, self.dice.range(0.1, 0.3), Vec2::new(0.12, 0.04), SPARK)
                    });
                }
                for _ in 0..near(1.0) {
                    fx.puff(Puff {
                        velocity: s.way * self.dice.range(14.0, 46.0) + s.carried * 0.6 + self.dice.ball() * 5.0,
                        drag: 2.6,
                        hide: 0.26,
                        seed: self.dice.unit(),
                        ..puff(Kind::Smoke, now, s.at + s.way * 2.5, 1.0, Vec2::new(1.0, 4.6), Vec3::splat(0.5))
                    });
                }
                let high = s.at.y - s.floor;
                if high < 16.0 && self.dice.unit() < 0.6 {
                    // Each shot beats the dust up off the ground in front of it.
                    let flat = s.way.with_y(0.0).normalize_or(Vec3::NEG_Z);
                    let foot = s.at.with_y(s.floor + 0.5) + flat * self.dice.range(3.0, 13.0);
                    let to =
                        flat * self.dice.range(8.0, 28.0) + side * self.dice.spread(22.0) + Vec3::Y * self.dice.range(1.0, 5.0);
                    fx.puff(Puff {
                        velocity: to,
                        drag: 2.2,
                        hide: 0.3,
                        seed: self.dice.unit(),
                        ..puff(Kind::Smoke, now, foot, 1.1, Vec2::new(1.2, 4.6), if s.icy { SNOW } else { fx.dust() })
                    });
                }
                self.flash(now, s.at + s.way * 3.0, Vec3::new(1.0, 0.7, 0.38), 4.5e7 * burst, 0.075);
                if let Some((at, way)) = s.breech {
                    let speed = self.dice.range(13.0, 21.0);
                    let velocity = self.cone(way, 0.22) * speed + s.carried;
                    loose.throw(Thing::Casing, at, velocity, 1.0, true, now);
                }
            }
            Weapon::Slug => {
                // Sharp and over at once: a spike of fire ahead, and two through the brake, out and back.
                fx.puff(jet(s.way * 19.0 * p, 1.7 * p, 0.05, 3.2, self.dice.unit()));
                fx.puff(jet(s.way * 8.5 * p, 2.7 * p, 0.07, 2.5, self.dice.unit()));
                for (way, long) in [(side, 11.0), (-side, 11.0), (up, 5.0)] {
                    fx.puff(jet((way * long - s.way * 5.0) * p, 1.8 * p, 0.065, 2.5, self.dice.unit()));
                }
                fx.puff(Puff {
                    velocity: s.carried,
                    seed: self.dice.unit(),
                    ..puff(Kind::Star, now, s.at + s.way, 0.045, Vec2::new(8.0, 11.0) * p, Vec3::new(8.0, 5.9, 3.3))
                });
                fx.puff(Puff {
                    velocity: s.carried,
                    ..puff(Kind::Glow, now, s.at + s.way * 2.0, 0.07, Vec2::new(10.0, 6.0) * p, Vec3::new(2.2, 1.3, 0.55))
                });
                // Rings that it leaves in the air on its way out, narrower and narrower.
                for (away, wide, late, bright) in [(2.0, 11.0, 0.02, 1.0), (11.0, 7.0, 0.035, 0.75), (21.0, 4.5, 0.05, 0.5)] {
                    fx.puff(Puff {
                        born: now + late,
                        velocity: s.way + s.carried,
                        hide: 0.1,
                        seed: self.dice.unit(),
                        ..puff(Kind::Ring, now, s.at + s.way * away, 0.17, Vec2::new(0.8, wide) * p, Vec3::splat(bright))
                    });
                }
                for _ in 0..near(9.0) {
                    fx.puff(Puff {
                        velocity: self.cone(s.way, 0.16) * self.dice.range(140.0, 330.0) + s.carried,
                        drag: 2.8,
                        weight: 14.0,
                        ..puff(Kind::Streak, now, s.at, self.dice.range(0.1, 0.28), Vec2::new(0.13, 0.04), SPARK)
                    });
                }
                for k in 0..near(5.0) {
                    let way = [side, -side, s.way][k % 3];
                    fx.puff(Puff {
                        velocity: self.cone(way, 0.25) * self.dice.range(16.0, 46.0) + s.carried * 0.6,
                        drag: 2.8,
                        hide: 0.3,
                        seed: self.dice.unit(),
                        ..puff(Kind::Smoke, now, s.at + way * 2.0, 0.9, Vec2::new(0.9, 4.4), Vec3::splat(0.5))
                    });
                }
                if s.at.y - s.floor < 20.0 {
                    let color = if s.icy { SNOW } else { fx.dust() };
                    self.sweep(fx, s.at.with_y(s.floor + 0.6), Vec3::Y, near(6.0), 15.0 * p, color);
                }
                self.flash(now, s.at + s.way * 3.0, Vec3::new(1.0, 0.76, 0.46), 6.0e7 * p, 0.06);
                if let Some((at, way)) = s.breech {
                    let velocity = self.cone(way, 0.12) * self.dice.range(17.0, 23.0) + s.carried;
                    loose.throw(Thing::Casing, at, velocity, 1.7, true, now);
                }
            }
            Weapon::Shell => {
                let (smoke, sparks) = (near(16.0), near(34.0));
                fx.puff(jet(s.way * 36.0 * p, 7.4 * p, 0.15, 2.8, self.dice.unit()));
                fx.puff(jet(s.way * 22.0 * p, 5.4 * p, 0.24, 2.0, self.dice.unit()));
                // The brake throws gas out and back on both sides.
                for (way, long) in [(side, 18.0), (-side, 18.0), (up, 10.0)] {
                    fx.puff(jet((way * long - s.way * 7.0) * p, 4.4 * p, 0.16, 2.4, self.dice.unit()));
                }
                fx.puff(puff(Kind::Star, now, s.at + s.way * 2.0, 0.12, Vec2::new(21.0, 32.0) * p, Vec3::new(10.0, 7.0, 3.6)));
                fx.puff(puff(Kind::Glow, now, s.at + s.way * 4.0, 0.24, Vec2::new(32.0, 15.0) * p, Vec3::new(4.2, 2.4, 1.0)));
                // Rings that open one after another along the way it goes.
                for (away, wide, late, bright) in [(3.0, 26.0, 0.035, 1.6), (13.0, 17.0, 0.06, 1.1), (24.0, 11.0, 0.085, 0.8)] {
                    fx.puff(Puff {
                        born: now + late,
                        velocity: s.way,
                        hide: 0.12,
                        seed: self.dice.unit(),
                        ..puff(Kind::Ring, now, s.at + s.way * away, 0.32, Vec2::new(2.0, wide) * p, Vec3::splat(bright))
                    });
                }
                // What of the powder is still burning rolls on after the shell.
                for _ in 0..near(7.0) {
                    let way = self.cone(s.way, 0.28);
                    fx.puff(Puff {
                        velocity: way * self.dice.range(40.0, 130.0) * p + s.carried * 0.7,
                        drag: 4.2,
                        hide: 0.85,
                        seed: self.dice.unit(),
                        ..puff(
                            Kind::Fire,
                            now,
                            s.at + way * 3.0,
                            self.dice.range(0.22, 0.46),
                            Vec2::new(1.8, self.dice.range(3.6, 6.0)) * p,
                            Vec3::splat(1.2),
                        )
                    });
                }
                for k in 0..smoke {
                    let way = if k % 3 == 0 {
                        side
                    } else if k % 3 == 1 {
                        -side
                    } else {
                        s.way
                    };
                    let way = self.cone(way + s.way * 0.4, 0.35);
                    fx.puff(Puff {
                        velocity: way * self.dice.range(18.0, 85.0) * p + s.carried * 0.5,
                        drag: 2.6,
                        hide: 0.45,
                        seed: self.dice.unit(),
                        ..puff(
                            Kind::Smoke,
                            now,
                            s.at + way * 2.0,
                            self.dice.range(1.0, 2.2),
                            Vec2::new(1.6, 8.0) * p,
                            Vec3::splat(0.5),
                        )
                    });
                }
                for _ in 0..sparks {
                    let life = self.dice.range(0.2, 0.7);
                    fx.puff(Puff {
                        velocity: self.cone(s.way, 0.4) * self.dice.range(80.0, 260.0) + s.carried,
                        drag: 2.0,
                        weight: 20.0,
                        ..puff(Kind::Streak, now, s.at, life, Vec2::new(0.17, 0.05), SPARK)
                    });
                }
                if s.at.y - s.floor < 24.0 {
                    // The blast lifts the dust off the ground under it.
                    let c = s.at.with_y(s.floor + 0.6);
                    self.ring(fx, c, Vec3::Y, Vec2::new(4.0, 42.0) * p, 0.55, Vec3::splat(0.8), 0.35);
                    let color = if s.icy { SNOW } else { fx.dust() };
                    self.sweep(fx, c, Vec3::Y, near(16.0), 25.0 * p, color);
                }
                self.flash(now, s.at + s.way * 4.0, Vec3::new(1.0, 0.68, 0.36), 2.4e8 * p, 0.2);
                if let Some((at, way)) = s.breech {
                    let velocity = self.cone(way, 0.1) * 13.0 + s.carried;
                    loose.throw(Thing::GreatCasing, at, velocity, 1.0, true, now);
                }
            }
            Weapon::Beam => {
                let sparks = near(16.0);
                fx.puff(Puff {
                    velocity: s.carried,
                    seed: self.dice.unit(),
                    ..puff(Kind::Star, now, s.at + s.way, 0.12, Vec2::new(13.0, 18.0), s.tint * 1.6 + 2.0)
                });
                fx.puff(Puff {
                    velocity: s.carried,
                    ..puff(Kind::Glow, now, s.at + s.way, 0.22, Vec2::new(16.0, 6.0), s.tint * 1.2 + 0.8)
                });
                self.ring(fx, s.at + s.way * 2.0, s.way, Vec2::new(1.0, 11.0), 0.24, s.tint * 1.2 + 0.5, 0.0);
                self.ring(fx, s.at + s.way * 8.0, s.way, Vec2::new(0.6, 6.5), 0.2, s.tint * 1.2 + 0.5, 0.0);
                for _ in 0..sparks {
                    let life = self.dice.range(0.12, 0.35);
                    fx.puff(Puff {
                        velocity: self.cone(s.way, 0.5) * self.dice.range(50.0, 150.0) + s.carried,
                        drag: 3.0,
                        ..puff(Kind::Streak, now, s.at, life, Vec2::new(0.14, 0.04), s.tint * 2.0 + 1.0)
                    });
                }
                self.flash(now, s.at + s.way * 4.0, s.tint.normalize_or_zero(), 6.0e7, 0.16);
            }
            Weapon::Ray => {
                let (sparks, haze) = (near(34.0), near(9.0));
                let white = Vec3::splat(4.0) + s.tint * 1.4;
                for (kind, life, size) in [
                    (Kind::Star, 0.16, Vec2::new(22.0, 34.0)),
                    (Kind::Glow, 0.26, Vec2::new(22.0, 9.0)),
                    (Kind::Glow, 0.1, Vec2::new(36.0, 26.0)),
                ] {
                    let color = if size.x > 30.0 { white * 0.15 } else { white * 0.7 };
                    let seed = self.dice.unit();
                    fx.puff(Puff { velocity: s.carried, seed, ..puff(kind, now, s.at + s.way * 2.0, life, size, color) });
                }
                // Rings that open one after another along the line it takes.
                for (away, wide, late) in [(3.0, 17.0, 0.0), (13.0, 12.0, 0.04), (26.0, 8.0, 0.08)] {
                    let at = s.at + s.way * away;
                    fx.puff(Puff {
                        born: now + late,
                        velocity: s.way,
                        seed: self.dice.unit(),
                        ..puff(Kind::Ring, now, at, 0.4, Vec2::new(1.5, wide), s.tint * 1.3 + 0.8)
                    });
                }
                for _ in 0..sparks {
                    let life = self.dice.range(0.15, 0.5);
                    fx.puff(Puff {
                        velocity: self.cone(s.way, 0.8) * self.dice.range(60.0, 190.0) + s.carried,
                        drag: 2.6,
                        ..puff(Kind::Streak, now, s.at, life, Vec2::new(0.18, 0.05), s.tint * 2.0 + 1.0)
                    });
                }
                // The barrel's own gas goes out sideways, and lifts the dust.
                for k in 0..haze {
                    let out = if k % 2 == 0 { side } else { -side };
                    let way = self.cone(out - s.way * 0.3, 0.3);
                    fx.puff(Puff {
                        velocity: way * self.dice.range(20.0, 60.0) + s.carried * 0.6,
                        drag: 2.6,
                        hide: 0.35,
                        seed: self.dice.unit(),
                        ..puff(Kind::Smoke, now, s.at - s.way * 2.0, 1.4, Vec2::new(1.4, 7.0), Vec3::splat(0.6))
                    });
                }
                if s.at.y - s.floor < 22.0 {
                    self.ring(fx, s.at.with_y(s.floor + 0.6), Vec3::Y, Vec2::new(4.0, 34.0), 0.6, Vec3::splat(0.8), 0.35);
                }
                self.flash(now, s.at + s.way * 5.0, s.tint.normalize_or_zero() + 0.3, 2.4e8, 0.3);
            }
            Weapon::Missile => {
                // It is thrown out, and then its engine lights with a crack.
                fx.puff(jet(-s.way * 11.0 * p, 2.2 * p, 0.2, 2.2, self.dice.unit()));
                fx.puff(Puff {
                    velocity: s.carried,
                    seed: self.dice.unit(),
                    ..puff(Kind::Star, now, s.at, 0.08, Vec2::new(4.2, 6.6) * p, Vec3::new(7.0, 4.4, 2.0))
                });
                self.ring(fx, s.at, s.way, Vec2::new(0.6, 4.6) * p, 0.16, Vec3::new(1.4, 1.0, 0.65), 0.1);
                for _ in 0..self.count(4.0, s.at) {
                    fx.puff(Puff {
                        velocity: -s.way * self.dice.range(10.0, 44.0) + s.carried * 0.6 + self.dice.ball() * 6.0,
                        drag: 2.2,
                        hide: 0.5,
                        seed: self.dice.unit(),
                        ..puff(Kind::Smoke, now, s.at - s.way, 1.3, Vec2::new(0.9, 4.8) * p, Vec3::splat(0.7))
                    });
                }
                self.flash(now, s.at, Vec3::new(1.0, 0.62, 0.3), 1.6e7 * p, 0.12);
            }
            Weapon::Plasma { .. } => {
                fx.puff(Puff {
                    velocity: s.carried,
                    ..puff(Kind::Glow, now, s.at + s.way, 0.22, Vec2::new(13.0, 4.0) * p, s.tint * 1.3 + 0.6)
                });
                fx.puff(Puff {
                    velocity: s.carried,
                    seed: self.dice.unit(),
                    ..puff(Kind::Star, now, s.at + s.way, 0.1, Vec2::new(8.0, 12.0) * p, s.tint * 1.4 + 1.8)
                });
                for _ in 0..self.count(5.0, s.at) {
                    let way = self.cone(s.way, 0.9);
                    fx.puff(Puff {
                        velocity: way * self.dice.range(5.0, 12.0) * p,
                        seed: self.dice.unit(),
                        ..puff(Kind::Arc, now, s.at, 0.18, Vec2::splat(1.3), s.tint * 2.0 + 1.0)
                    });
                }
                self.ring(fx, s.at + s.way * 1.5, s.way, Vec2::new(0.8, 7.0) * p, 0.2, s.tint * 0.7 + 0.2, 0.0);
                self.flash(now, s.at + s.way * 2.0, s.tint.normalize_or_zero(), 3.4e7 * p, 0.16);
            }
        }
    }

    /// A barrel that has been firing: it glows at the end, and smokes for as long as it is hot. `heat` is from 0 to 1.
    pub fn smolder(&mut self, fx: &mut Fx, at: Vec3, carried: Vec3, heat: f32, seconds: f32) {
        if self.eye.distance(at) > NEAR {
            return;
        }
        fx.glow(at, 1.0 + 1.3 * heat, Vec3::new(3.4, 0.9, 0.15) * heat * heat);
        if self.dice.unit() < seconds * 16.0 * heat {
            fx.puff(Puff {
                velocity: carried * 0.75 + Vec3::Y * self.dice.range(3.0, 7.0) + self.dice.ball() * 1.5,
                drag: 1.0,
                hide: 0.34 * heat,
                seed: self.dice.unit(),
                ..puff(Kind::Smoke, fx.now, at, self.dice.range(0.7, 1.4), Vec2::new(0.4, 2.2), Vec3::splat(0.6))
            });
        }
    }

    pub fn clear(&mut self) {
        self.embers.clear();
        self.flashes.clear();
        self.blasts.clear();
    }

    /// Puts out what burns on a mech that is gone.
    pub fn forget(&mut self, mech: Entity) {
        self.embers.retain(|ember| ember.part.is_none_or(|(on, _)| on != mech));
    }

    /// Smoke, drops and small flames from everything still hot.
    fn burn(&mut self, fx: &mut Fx, mechs: &Query<&Mech>, seconds: f32) {
        let now = fx.now;
        let mut embers = std::mem::take(&mut self.embers);
        embers.retain(|ember| now < ember.born + ember.life);
        for ember in &mut embers {
            let at = match ember.part {
                Some((mech, part)) => match mechs.get(mech) {
                    Ok(mech) => mech.from_part(part, ember.at),
                    Err(_) => continue,
                },
                None => ember.at,
            };
            let left = 1.0 - (now - ember.born) / ember.life;
            let share = (NEAR / self.eye.distance(at).max(NEAR)).max(0.35);
            ember.owed += seconds * (3.0 + 9.0 * left) * share;
            while ember.owed > 1.0 {
                ember.owed -= 1.0;
                let big: f32 = if ember.part.is_some() { 1.0 } else { 1.9 };
                let rise = Vec3::Y * self.dice.range(3.0, 7.5) * big.sqrt() + ember.out * 1.6 + self.dice.ball();
                let smoke = Puff {
                    velocity: rise,
                    drag: 0.5,
                    hide: 0.4 * left.sqrt(),
                    seed: self.dice.unit(),
                    ..puff(
                        Kind::Smoke,
                        now,
                        at + ember.out * 0.3 + self.dice.ball() * 0.4 * big,
                        self.dice.range(1.1, 2.3),
                        Vec2::new(0.5, 3.0) * big,
                        Vec3::splat(0.13),
                    )
                };
                if ember.ice {
                    // Water boils off for as long as it is warm. Plasma still shows its color through that.
                    fx.puff(Puff { color: SNOW, hide: smoke.hide * 0.8, size: smoke.size * 1.4, ..smoke });
                    if matches!(ember.weapon, Weapon::Plasma { .. }) {
                        let glow = puff(Kind::Glow, now, at, 0.5, Vec2::new(1.5, 0.5) * big, ember.tint * left * 0.8);
                        fx.puff(Puff { velocity: rise * 0.8, drag: 0.6, ..glow });
                    }
                    continue;
                }
                match ember.weapon {
                    Weapon::Beam | Weapon::Ray => {
                        fx.puff(Puff { color: Vec3::splat(0.3), hide: smoke.hide * 0.7, ..smoke });
                        if self.dice.unit() < left {
                            // Still running.
                            fx.puff(Puff {
                                velocity: ember.out * self.dice.range(0.5, 5.0) + self.dice.ball() * 1.6,
                                weight: 26.0,
                                ..puff(
                                    Kind::Streak,
                                    now,
                                    at + self.dice.ball() * 0.6 * big,
                                    1.1,
                                    Vec2::new(0.17, 0.07) * big,
                                    MOLTEN * (0.4 + left),
                                )
                            });
                        }
                    }
                    Weapon::Plasma { .. } => {
                        // Flames in the color of what burns.
                        fx.puff(Puff {
                            velocity: rise * 0.8,
                            drag: 0.6,
                            ..puff(
                                Kind::Glow,
                                now,
                                at + self.dice.ball() * big,
                                0.5,
                                Vec2::new(1.5, 0.5) * big,
                                ember.tint * left * 0.8,
                            )
                        });
                        if self.dice.unit() < 0.5 {
                            fx.puff(Puff { hide: smoke.hide * 0.6, ..smoke });
                        }
                        if self.dice.unit() < left * 0.3 {
                            let to = self.cone(ember.out, 1.2) * self.dice.range(2.0, 5.0) * big;
                            fx.puff(Puff {
                                velocity: to,
                                seed: self.dice.unit(),
                                ..puff(Kind::Arc, now, at, 0.14, Vec2::splat(0.8), ember.tint * 1.6 + 0.8)
                            });
                        }
                    }
                    _ => {
                        fx.puff(smoke);
                        if self.dice.unit() < left * 0.8 {
                            fx.puff(Puff {
                                velocity: rise * 0.9,
                                drag: 0.6,
                                hide: 0.7,
                                seed: self.dice.unit(),
                                ..puff(
                                    Kind::Fire,
                                    now,
                                    at + self.dice.ball() * 0.7 * big,
                                    0.55,
                                    Vec2::new(0.6, 1.5) * big,
                                    Vec3::splat(1.3),
                                )
                            });
                        }
                    }
                }
            }
        }
        self.embers = embers;
    }
}

/// Lights for the flashes, under `parent`.
pub fn spawn(commands: &mut Commands, parent: Entity) {
    for index in 0..LIGHTS {
        commands.spawn((
            FlashLight(index),
            PointLight { intensity: 0.0, range: 240.0, radius: 1.5, ..default() },
            Transform::default(),
            Visibility::Hidden,
            ChildOf(parent),
        ));
    }
}

/// Carries on whatever still burns, and lights what is round each flash. After the mechs have been
/// posed and before `fx::draw`.
pub fn carry_on(
    time: Res<Time>,
    mut impacts: ResMut<Impacts>,
    mut fx: ResMut<Fx>,
    mechs: Query<&Mech>,
    mut lights: Query<(&FlashLight, &mut PointLight, &mut Transform, &mut Visibility)>,
) {
    let now = fx.now;
    impacts.burn(&mut fx, &mechs, time.delta_secs().min(0.05));
    impacts.flashes.retain(|flash| now < flash.born + flash.life);
    impacts.blasts.retain(|blast| (blast.born..blast.born + BLAST_LASTS).contains(&now));
    let bold = impacts.bold;
    for (FlashLight(index), mut light, mut at, mut visibility) in &mut lights {
        let Some(flash) = impacts.flashes.get(*index).filter(|_| bold > 0.0 || *index < FEW_LIGHTS) else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        at.translation = flash.at;
        light.intensity = flash.now(now) * (1.0 + bold);
        // Each light costs time on everything in its reach, so it ends where the sun drowns it.
        light.range = (light.intensity / 9_000.0).sqrt().clamp(4.0, if bold > 0.0 { 240.0 } else { 170.0 });
        light.color = Color::linear_rgb(flash.color.x, flash.color.y, flash.color.z);
    }
}
