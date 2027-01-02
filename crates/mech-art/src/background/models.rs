//! What goes by far off, made in code out of plain shapes. Every one of them looks toward -z, with its middle or its
//! wheels at 0, and is as large as the real thing. From up close they would look like toys: keep 150 m away from the
//! small ones and half a kilometre from the ships.

use super::Kind;
use bevy::prelude::*;
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Corner {
    pub at: Vec3,
    pub normal: Vec3,
    pub color: Vec3,
    /// How wide the plates on it are, or 0 for none.
    pub plate: f32,
    /// How many of its windows are lit, from 0 to 1.
    pub windows: f32,
    pub glow: f32,
    /// Which way it swings as part of a leg, 1 or -1, and how high the hip is.
    pub swing: Vec2,
    /// How high the hip of the whole thing is, which says how long its steps are.
    pub stride: f32,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Lamp {
    pub at: Vec3,
    pub kind: Kind,
    pub size: Vec2,
    pub color: Vec3,
    pub beat: Vec2,
}

/// What a surface is like.
#[derive(Clone, Copy, Debug)]
pub struct Paint {
    pub color: Vec3,
    pub plate: f32,
    pub windows: f32,
    pub glow: f32,
}

impl Paint {
    pub const fn plain(r: f32, g: f32, b: f32) -> Self {
        Self { color: Vec3::new(r, g, b), plate: 0.0, windows: 0.0, glow: 0.0 }
    }

    /// With plates this wide on it.
    pub const fn plated(self, plate: f32) -> Self {
        Self { plate, ..self }
    }

    /// With this share of its windows lit. It needs plates, and a window is a third of one.
    pub const fn lit(self, windows: f32) -> Self {
        Self { windows, ..self }
    }

    pub const fn glowing(self, glow: f32) -> Self {
        Self { glow, ..self }
    }
}

/// A model in the making.
#[derive(Clone, Debug, Default)]
pub struct Shape {
    pub(crate) solids: Vec<Corner>,
    pub(crate) index: Vec<u32>,
    pub(crate) lights: Vec<Lamp>,
}

impl Shape {
    fn face(&mut self, corners: &[Vec3], out: Vec3, paint: Paint) {
        let normal = (corners[1] - corners[0]).cross(corners[2] - corners[0]).normalize_or(out);
        let first = self.solids.len() as u32;
        // Whichever way round they were given.
        let turned = normal.dot(out) < 0.0;
        let normal = if turned { -normal } else { normal };
        let Paint { color, plate, windows, glow } = paint;
        self.solids.extend(corners.iter().map(|at| Corner {
            at: *at,
            normal,
            color,
            plate,
            windows,
            glow,
            swing: Vec2::ZERO,
            stride: 1.0,
        }));
        for i in 1..corners.len() as u32 - 1 {
            let three = if turned { [0, i + 1, i] } else { [0, i, i + 1] };
            self.index.extend(three.map(|corner| first + corner));
        }
    }

    /// A box round `middle`.
    pub fn block(&mut self, middle: Vec3, size: Vec3, paint: Paint) -> &mut Self {
        self.wedge(middle, size, Vec2::ONE, paint)
    }

    /// A box whose top is only this share as wide and as long as its foot.
    pub fn wedge(&mut self, middle: Vec3, size: Vec3, top: Vec2, paint: Paint) -> &mut Self {
        let half = size / 2.0;
        let corner = |x: f32, y: f32, z: f32| {
            let share = if y > 0.0 { top } else { Vec2::ONE };
            middle + half * Vec3::new(x * share.x, y, z * share.y)
        };
        for (a, b) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
            // The side's own direction, and the one along it.
            let side = |along: f32, y: f32| if a == 0.0 { corner(along, y, b) } else { corner(a, y, along) };
            self.face(&[side(-1.0, -1.0), side(1.0, -1.0), side(1.0, 1.0), side(-1.0, 1.0)], Vec3::new(a, 0.0, b), paint);
        }
        for y in [1.0, -1.0] {
            self.face(
                &[corner(-1.0, y, -1.0), corner(1.0, y, -1.0), corner(1.0, y, 1.0), corner(-1.0, y, 1.0)],
                Vec3::Y * y,
                paint,
            );
        }
        self
    }

    /// A hull along z: a row of cuts through it, each with its z, how far it reaches to either side, how far up and how
    /// far down, and with its edges cut off by this share.
    pub fn hull(&mut self, cuts: &[(f32, f32, f32, f32)], cut: f32, paint: Paint) -> &mut Self {
        let round = |&(z, wide, up, down): &(f32, f32, f32, f32)| {
            let in_x = wide * (1.0 - cut);
            let (high, low) = (up * (1.0 - cut), -down * (1.0 - cut));
            [(in_x, up), (wide, high), (wide, low), (in_x, -down), (-in_x, -down), (-wide, low), (-wide, high), (-in_x, up)]
                .map(|(x, y)| Vec3::new(x, y, z))
        };
        let rings: Vec<[Vec3; 8]> = cuts.iter().map(round).collect();
        for two in rings.windows(2) {
            let middle = (two[0].iter().sum::<Vec3>() + two[1].iter().sum::<Vec3>()) / 16.0;
            for i in 0..8 {
                let j = (i + 1) % 8;
                let four = [two[0][i], two[0][j], two[1][j], two[1][i]];
                let out = (four.iter().sum::<Vec3>() / 4.0 - middle).with_z(0.0);
                self.face(&four, out, paint);
            }
        }
        for (ring, out) in [(rings[0], Vec3::NEG_Z), (rings[rings.len() - 1], Vec3::Z)] {
            self.face(&ring, out, paint);
        }
        self
    }

    /// A tube along one way, as thick as `radius` at its two ends.
    pub fn tube(&mut self, from: Vec3, to: Vec3, radius: [f32; 2], sides: u32, paint: Paint) -> &mut Self {
        let way = (to - from).normalize();
        let (a, b) = way.any_orthonormal_pair();
        let ring = |at: Vec3, radius: f32| -> Vec<Vec3> {
            (0..sides)
                .map(|side| {
                    let (sin, cos) = (side as f32 / sides as f32 * TAU).sin_cos();
                    at + (a * cos + b * sin) * radius.max(0.001)
                })
                .collect()
        };
        let (one, other) = (ring(from, radius[0]), ring(to, radius[1]));
        for i in 0..sides as usize {
            let j = (i + 1) % sides as usize;
            let out = one[i] + one[j] - from * 2.0;
            let out = if out.length() > 0.01 { out } else { other[i] + other[j] - to * 2.0 };
            self.face(&[one[i], one[j], other[j], other[i]], out, paint);
        }
        self.face(&one, -way, paint);
        self.face(&other, way, paint);
        self
    }

    /// Makes the last so many boxes parts of a limb that swings from this height, one side against the other, in steps as
    /// long as goes with a hip `stride` high.
    fn swing(&mut self, boxes: usize, way: f32, from: f32, stride: f32) {
        let first = self.solids.len() - boxes * 24;
        self.solids[first..].iter_mut().for_each(|corner| (corner.swing, corner.stride) = (Vec2::new(way, from), stride));
    }

    /// A light on it, this wide from its middle to the end of its glow.
    pub fn lamp(&mut self, at: Vec3, wide: f32, color: Vec3) -> &mut Self {
        self.lights.push(Lamp { at, kind: Kind::Dot, size: Vec2::splat(wide), color, beat: Vec2::ZERO });
        self
    }

    /// One that flashes: seconds from one time to the next, and what share of that it is lit.
    pub fn flash(&mut self, at: Vec3, wide: f32, color: Vec3, beat: Vec2) -> &mut Self {
        self.lights.push(Lamp { at, kind: Kind::Dot, size: Vec2::splat(wide), color, beat });
        self
    }

    /// The jet of an engine, or a trail: this wide to either side, and this long.
    pub fn jet(&mut self, at: Vec3, wide: f32, long: f32, color: Vec3) -> &mut Self {
        self.lights.push(Lamp { at, kind: Kind::Jet, size: Vec2::new(wide, long), color, beat: Vec2::ZERO });
        self
    }

    /// The same with its engines off.
    pub fn adrift(mut self) -> Self {
        self.lights.retain(|lamp| !matches!(lamp.kind, Kind::Jet));
        self.solids.iter_mut().for_each(|corner| corner.glow *= 0.12);
        self
    }

    /// Something that burns on it.
    pub fn fire(&mut self, at: Vec3, wide: f32, color: Vec3) -> &mut Self {
        self.lights.push(Lamp { at, kind: Kind::Fire, size: Vec2::splat(wide), color, beat: Vec2::ZERO });
        self
    }

    /// The same on both sides.
    fn both(&mut self, mut add: impl FnMut(&mut Self, f32)) -> &mut Self {
        [-1.0, 1.0].into_iter().for_each(|side| add(self, side));
        self
    }
}

const HULL: Paint = Paint::plain(0.34, 0.37, 0.42);
const PALE: Paint = Paint::plain(0.58, 0.6, 0.62);
const DARK: Paint = Paint::plain(0.07, 0.08, 0.1);
const RUST: Paint = Paint::plain(0.36, 0.17, 0.09);
const OLIVE: Paint = Paint::plain(0.17, 0.19, 0.13);
const WARM: Vec3 = Vec3::new(1.7, 1.25, 0.75);
const COLD: Vec3 = Vec3::new(0.75, 1.1, 1.5);
const WHITE: Vec3 = Vec3::new(1.6, 1.6, 1.6);
/// The lights by which a ship is seen in the dark. Slow, so that nobody takes them for a warning.
const BEACON: Vec2 = Vec2::new(2.6, 0.12);

/// Every one of them, by its name.
pub const ALL: [(&str, fn() -> Shape); 30] = [
    ("frigate", frigate),
    ("cruiser", cruiser),
    ("battleship", battleship),
    ("freighter", freighter),
    ("tanker_ship", tanker_ship),
    ("shuttle", shuttle),
    ("tug", tug),
    ("pod", pod),
    ("lifeboat", lifeboat),
    ("fighter", fighter),
    ("wreck", wreck),
    ("debris", debris),
    ("falling", falling),
    ("shell", shell),
    ("rocket", rocket),
    ("bomber", bomber),
    ("copter", copter),
    ("airship", airship),
    ("truck", truck),
    ("fuel_truck", fuel_truck),
    ("bus", bus),
    ("car", car),
    ("siren_car", siren_car),
    ("tank", tank),
    ("mech", mech),
    ("tram", tram),
    ("lift", lift),
    ("boat", boat),
    ("warship", warship),
    ("leviathan", leviathan),
];

/// An escort, 300 m long.
pub fn frigate() -> Shape {
    let mut s = Shape::default();
    let hull = HULL.plated(9.0).lit(0.1);
    s.hull(
        &[(-150.0, 3.0, 2.0, 5.0), (-95.0, 14.0, 10.0, 13.0), (20.0, 21.0, 15.0, 17.0), (105.0, 24.0, 17.0, 18.0)],
        0.38,
        hull,
    );
    s.hull(&[(105.0, 19.0, 13.0, 14.0), (128.0, 16.0, 11.0, 12.0)], 0.38, DARK.plated(6.0));
    s.wedge(Vec3::new(0.0, 22.0, 52.0), Vec3::new(20.0, 18.0, 56.0), Vec2::new(0.6, 0.62), PALE.plated(7.0).lit(0.34));
    s.wedge(Vec3::new(0.0, 34.0, 58.0), Vec3::new(9.0, 12.0, 20.0), Vec2::new(0.7, 0.6), PALE.plated(6.0).lit(0.5));
    s.both(|s, side| {
        s.block(Vec3::new(side * 31.0, -4.0, 76.0), Vec3::new(17.0, 14.0, 74.0), HULL.plated(8.0));
        s.block(Vec3::new(side * 31.0, -4.0, 114.0), Vec3::new(13.0, 10.0, 6.0), Paint::plain(0.5, 1.0, 1.7).glowing(2.4));
        s.jet(Vec3::new(side * 31.0, -4.0, 116.0), 9.0, 230.0, COLD * 1.6);
        s.wedge(Vec3::new(side * 26.0, 0.0, 20.0), Vec3::new(26.0, 2.6, 34.0), Vec2::new(1.0, 0.6), HULL.plated(6.0));
        s.flash(Vec3::new(side * 41.0, 4.0, 60.0), 4.0, WHITE, BEACON);
    });
    s.block(Vec3::new(0.0, 0.0, 129.0), Vec3::new(22.0, 14.0, 3.0), Paint::plain(0.5, 1.0, 1.7).glowing(2.4));
    s.jet(Vec3::new(0.0, 0.0, 130.0), 13.0, 330.0, COLD * 1.6);
    turrets(&mut s, &[(-62.0, 13.0), (-20.0, 15.5)], 1.0);
    s
}

/// Guns on a deck, each at this z and this height.
fn turrets(s: &mut Shape, at: &[(f32, f32)], size: f32) {
    for (z, y) in at {
        s.wedge(Vec3::new(0.0, y + 2.5 * size, *z), Vec3::new(13.0, 5.0, 15.0) * size, Vec2::new(0.7, 0.7), DARK.plated(4.0));
        s.both(|s, side| {
            s.block(Vec3::new(side * 2.6 * size, y + 3.0 * size, z - 14.0 * size), Vec3::new(1.5, 1.5, 20.0) * size, DARK);
        });
    }
}

/// A ship of the line, 620 m long.
pub fn cruiser() -> Shape {
    let mut s = Shape::default();
    let hull = HULL.plated(14.0).lit(0.12);
    let cuts = [(-310.0, 5.0, 5.0, 12.0), (-200.0, 27.0, 18.0, 26.0), (-20.0, 40.0, 26.0, 34.0), (190.0, 46.0, 30.0, 36.0)];
    s.hull(&cuts, 0.42, hull);
    s.hull(&[(190.0, 38.0, 25.0, 30.0), (236.0, 34.0, 22.0, 26.0)], 0.4, DARK.plated(10.0));
    // A band of another color along its side, and its bridge.
    s.both(|s, side| {
        s.block(Vec3::new(side * 43.0, 6.0, 60.0), Vec3::new(9.0, 9.0, 210.0), PALE.plated(12.0).lit(0.3));
        s.wedge(Vec3::new(side * 60.0, -8.0, 130.0), Vec3::new(30.0, 30.0, 150.0), Vec2::new(0.6, 0.8), HULL.plated(12.0));
        s.block(Vec3::new(side * 60.0, -9.0, 207.0), Vec3::new(22.0, 20.0, 5.0), Paint::plain(0.5, 1.0, 1.7).glowing(2.4));
        s.jet(Vec3::new(side * 60.0, -9.0, 209.0), 17.0, 420.0, COLD * 1.6);
        s.flash(Vec3::new(side * 76.0, 8.0, 120.0), 6.0, WHITE, BEACON);
        s.block(Vec3::new(side * 20.0, -38.0, 60.0), Vec3::new(8.0, 10.0, 170.0), DARK.plated(10.0));
    });
    s.wedge(Vec3::new(0.0, 45.0, 96.0), Vec3::new(44.0, 34.0, 120.0), Vec2::new(0.6, 0.66), PALE.plated(11.0).lit(0.34));
    s.wedge(Vec3::new(0.0, 70.0, 108.0), Vec3::new(22.0, 24.0, 44.0), Vec2::new(0.7, 0.6), PALE.plated(9.0).lit(0.55));
    s.block(Vec3::new(0.0, 92.0, 116.0), Vec3::new(3.0, 26.0, 3.0), DARK);
    s.flash(Vec3::new(0.0, 106.0, 116.0), 6.0, WHITE, BEACON);
    s.block(Vec3::new(0.0, -3.0, 237.0), Vec3::new(48.0, 32.0, 5.0), Paint::plain(0.5, 1.0, 1.7).glowing(2.4));
    s.jet(Vec3::new(0.0, -3.0, 240.0), 27.0, 620.0, COLD * 1.6);
    turrets(&mut s, &[(-170.0, 20.0), (-112.0, 23.0), (-54.0, 26.0), (6.0, 27.0)], 1.5);
    s
}

/// The largest there is, 1.3 km long, with two bows.
pub fn battleship() -> Shape {
    let mut s = Shape::default();
    let hull = HULL.plated(24.0).lit(0.14);
    s.both(|s, side| {
        let x = side * 62.0;
        let first = s.solids.len();
        let cuts = [(-650.0, 12.0, 14.0, 20.0), (-430.0, 40.0, 34.0, 44.0), (-60.0, 52.0, 44.0, 54.0), (200.0, 56.0, 46.0, 56.0)];
        s.hull(&cuts, 0.4, hull);
        s.solids[first..].iter_mut().for_each(|corner| corner.at.x += x);
        for (y, z, wide) in [(-50.0, 330.0, 44.0), (44.0, 330.0, 34.0)] {
            s.wedge(Vec3::new(side * 128.0, y, z), Vec3::new(56.0, wide, 330.0), Vec2::new(0.7, 0.85), HULL.plated(20.0));
            s.block(
                Vec3::new(side * 128.0, y, z + 167.0),
                Vec3::new(42.0, wide * 0.7, 6.0),
                Paint::plain(0.5, 1.0, 1.7).glowing(2.4),
            );
            s.jet(Vec3::new(side * 128.0, y, z + 170.0), wide * 0.75, 900.0, COLD * 1.6);
        }
        s.block(Vec3::new(side * 122.0, 8.0, -60.0), Vec3::new(22.0, 16.0, 380.0), PALE.plated(18.0).lit(0.3));
        s.flash(Vec3::new(side * 160.0, 66.0, 330.0), 10.0, WHITE, BEACON);
    });
    let stern = [(-160.0, 60.0, 40.0, 40.0), (180.0, 108.0, 62.0, 66.0), (440.0, 100.0, 58.0, 62.0), (470.0, 84.0, 46.0, 50.0)];
    s.hull(&stern, 0.4, hull);
    s.wedge(Vec3::new(0.0, 100.0, 220.0), Vec3::new(120.0, 84.0, 260.0), Vec2::new(0.55, 0.62), PALE.plated(17.0).lit(0.36));
    s.wedge(Vec3::new(0.0, 162.0, 236.0), Vec3::new(52.0, 46.0, 96.0), Vec2::new(0.7, 0.6), PALE.plated(13.0).lit(0.55));
    s.block(Vec3::new(0.0, 212.0, 250.0), Vec3::new(6.0, 60.0, 6.0), DARK);
    s.flash(Vec3::new(0.0, 244.0, 250.0), 10.0, WHITE, BEACON);
    s.both(|s, side| {
        let first = s.solids.len();
        turrets(s, &[(-380.0, 38.0), (-270.0, 42.0), (-160.0, 46.0), (-50.0, 48.0)], 2.6);
        s.solids[first..].iter_mut().for_each(|corner| corner.at.x += side * 62.0);
    });
    s
}

/// A trader, 460 m long, with rows of cargo along its spine.
pub fn freighter() -> Shape {
    let mut s = Shape::default();
    let spine = DARK.plated(8.0);
    s.block(Vec3::new(0.0, 0.0, 0.0), Vec3::new(14.0, 14.0, 400.0), spine);
    let cargo = [RUST, Paint::plain(0.14, 0.24, 0.3), PALE, Paint::plain(0.42, 0.3, 0.1), Paint::plain(0.2, 0.26, 0.2)];
    for row in 0..7 {
        for (place, (x, y)) in [(22.0, 11.0), (22.0, -11.0), (-22.0, 11.0), (-22.0, -11.0)].into_iter().enumerate() {
            let paint = cargo[(row * 3 + place * 2) % cargo.len()].plated(11.0);
            s.block(Vec3::new(x, y, -120.0 + row as f32 * 41.0), Vec3::new(28.0, 20.0, 38.0), paint);
        }
    }
    s.wedge(Vec3::new(0.0, 4.0, -186.0), Vec3::new(38.0, 34.0, 60.0), Vec2::new(0.7, 0.7), PALE.plated(8.0).lit(0.42));
    s.hull(&[(165.0, 26.0, 22.0, 22.0), (222.0, 32.0, 26.0, 26.0)], 0.35, HULL.plated(10.0).lit(0.12));
    s.both(|s, side| {
        s.block(Vec3::new(side * 15.0, 0.0, 224.0), Vec3::new(20.0, 24.0, 5.0), Paint::plain(1.7, 1.1, 0.5).glowing(1.8));
        s.jet(Vec3::new(side * 15.0, 0.0, 227.0), 13.0, 170.0, WARM * 1.2);
        s.flash(Vec3::new(side * 38.0, 22.0, 120.0), 5.0, WHITE, BEACON);
    });
    s.lamp(Vec3::new(0.0, 8.0, -217.0), 9.0, WARM);
    s
}

/// It carries gas in four great balls, 380 m long.
pub fn tanker_ship() -> Shape {
    let mut s = Shape::default();
    s.block(Vec3::ZERO, Vec3::new(16.0, 12.0, 330.0), DARK.plated(8.0));
    for ball in 0..4 {
        let z = -112.0 + ball as f32 * 66.0;
        let paint = if ball % 2 == 0 { PALE } else { Paint::plain(0.5, 0.42, 0.32) }.plated(12.0);
        // As round as it has to be from there.
        let cuts = [(-31.0, 8.0), (-23.0, 21.0), (-9.0, 30.0), (9.0, 30.0), (23.0, 21.0), (31.0, 8.0)];
        s.hull(&cuts.map(|(at, wide)| (z + at, wide, wide, wide)), 0.42, paint);
    }
    s.wedge(Vec3::new(0.0, 14.0, 142.0), Vec3::new(34.0, 34.0, 46.0), Vec2::new(0.75, 0.7), PALE.plated(8.0).lit(0.42));
    s.hull(&[(146.0, 24.0, 18.0, 22.0), (196.0, 28.0, 20.0, 24.0)], 0.35, HULL.plated(9.0));
    s.block(Vec3::new(0.0, -2.0, 198.0), Vec3::new(38.0, 26.0, 5.0), Paint::plain(1.7, 1.1, 0.5).glowing(1.8));
    s.jet(Vec3::new(0.0, -2.0, 201.0), 18.0, 190.0, WARM * 1.2);
    s.both(|s, side| {
        s.flash(Vec3::new(side * 32.0, 0.0, -112.0), 5.0, WHITE, BEACON);
        s.flash(Vec3::new(side * 30.0, 16.0, 150.0), 5.0, WHITE, BEACON);
    });
    s
}

/// 46 m, with short wings.
pub fn shuttle() -> Shape {
    let mut s = Shape::default();
    let hull = PALE.plated(4.0);
    s.hull(&[(-23.0, 1.5, 0.8, 2.0), (-14.0, 4.6, 3.6, 3.4), (12.0, 5.4, 4.6, 3.8), (21.0, 4.8, 4.2, 3.2)], 0.4, hull);
    s.block(Vec3::new(0.0, 3.0, -13.6), Vec3::new(6.0, 1.8, 4.0), DARK);
    s.both(|s, side| {
        s.block(Vec3::new(side * 10.0, -1.6, 10.0), Vec3::new(13.0, 1.0, 14.0), hull);
        s.flash(Vec3::new(side * 16.0, -1.2, 10.0), 1.6, WHITE, BEACON);
        s.block(Vec3::new(side * 3.0, 0.5, 21.5), Vec3::new(3.4, 3.4, 1.4), Paint::plain(0.5, 1.0, 1.7).glowing(2.4));
        s.jet(Vec3::new(side * 3.0, 0.5, 22.0), 2.6, 60.0, COLD * 1.7);
    });
    s.block(Vec3::new(0.0, 8.0, 17.0), Vec3::new(0.9, 9.0, 8.0), hull);
    s.lamp(Vec3::new(0.0, 0.0, -23.0), 2.6, WARM);
    s
}

/// 34 m, most of it engine, with two arms ahead to push with.
pub fn tug() -> Shape {
    let mut s = Shape::default();
    let hull = Paint::plain(0.5, 0.3, 0.07).plated(5.0);
    s.block(Vec3::new(0.0, 0.0, 3.0), Vec3::new(16.0, 14.0, 20.0), hull);
    s.wedge(Vec3::new(0.0, 9.5, -2.0), Vec3::new(9.0, 6.0, 9.0), Vec2::new(0.7, 0.7), PALE.plated(4.0).lit(0.6));
    s.both(|s, side| {
        s.block(Vec3::new(side * 6.0, 0.0, -13.0), Vec3::new(3.0, 5.0, 12.0), DARK);
        s.block(Vec3::new(side * 6.0, 0.0, 14.0), Vec3::new(7.0, 9.0, 3.0), Paint::plain(1.7, 1.1, 0.5).glowing(1.8));
        s.jet(Vec3::new(side * 6.0, 0.0, 16.0), 5.0, 90.0, WARM * 1.3);
        s.flash(Vec3::new(side * 9.0, 8.0, 3.0), 2.6, WARM, Vec2::new(1.4, 0.4));
    });
    s
}

/// Somebody's way out of a ship that is lost: 9 m, and a small bright jet.
pub fn pod() -> Shape {
    let mut s = Shape::default();
    s.hull(&[(-4.5, 1.0, 1.0, 1.0), (-2.5, 2.6, 2.6, 2.6), (3.0, 3.0, 3.0, 3.0), (4.5, 2.0, 2.0, 2.0)], 0.4, PALE.plated(2.0));
    s.jet(Vec3::Z * 4.5, 1.7, 46.0, WARM * 1.8);
    s.flash(Vec3::Y * 3.4, 2.2, WARM, Vec2::new(1.1, 0.35));
    s
}

/// 28 m, blunt, with a row of windows.
pub fn lifeboat() -> Shape {
    let mut s = Shape::default();
    s.hull(
        &[(-14.0, 2.4, 2.4, 2.4), (-9.0, 5.0, 4.4, 4.4), (10.0, 5.4, 4.8, 4.8), (14.0, 4.0, 3.6, 3.6)],
        0.4,
        PALE.plated(3.6).lit(0.5),
    );
    s.block(Vec3::new(0.0, 0.0, 0.0), Vec3::new(11.2, 1.6, 18.0), Paint::plain(0.62, 0.32, 0.06));
    s.jet(Vec3::Z * 14.0, 2.6, 56.0, WARM * 1.5);
    s.flash(Vec3::Y * 6.0, 2.6, WARM, Vec2::new(1.3, 0.35));
    s
}

/// 18 m, for swarms of them.
pub fn fighter() -> Shape {
    let mut s = Shape::default();
    s.hull(&[(-9.0, 0.3, 0.3, 0.3), (-2.0, 1.5, 1.3, 1.1), (6.0, 1.7, 1.4, 1.3), (8.0, 1.2, 1.0, 1.0)], 0.4, HULL);
    s.both(|s, side| {
        s.block(Vec3::new(side * 4.6, 0.0, 3.0), Vec3::new(7.0, 0.4, 5.0), HULL);
        s.jet(Vec3::new(side * 0.9, 0.0, 8.0), 1.0, 52.0, COLD * 1.5);
    });
    s
}

/// The forward half of a dead ship, 240 m, without a light on it.
pub fn wreck() -> Shape {
    let mut s = Shape::default();
    let hull = Paint::plain(0.19, 0.19, 0.2).plated(11.0);
    s.hull(&[(-120.0, 4.0, 3.0, 8.0), (-50.0, 17.0, 12.0, 17.0), (60.0, 26.0, 17.0, 22.0)], 0.4, hull);
    s.hull(&[(60.0, 22.0, 13.0, 18.0), (84.0, 13.0, 9.0, 4.0)], 0.2, DARK.plated(7.0));
    s.wedge(Vec3::new(3.0, 22.0, 30.0), Vec3::new(20.0, 14.0, 34.0), Vec2::new(0.5, 0.5), hull);
    for (at, size) in [
        (Vec3::new(14.0, 6.0, 86.0), Vec3::new(3.0, 3.0, 46.0)),
        (Vec3::new(-10.0, -9.0, 92.0), Vec3::new(4.0, 2.0, 60.0)),
        (Vec3::new(-17.0, 8.0, 78.0), Vec3::new(2.0, 9.0, 34.0)),
    ] {
        s.block(at, size, DARK);
    }
    s
}

/// A piece of a ship that burns up as it comes down. Its fire trails behind it, 700 m.
pub fn falling() -> Shape {
    let mut s = debris();
    s.fire(Vec3::Z * 4.0, 46.0, Vec3::new(2.4, 1.3, 0.6));
    s.jet(Vec3::ZERO, 17.0, 700.0, Vec3::new(2.6, 1.7, 0.9));
    s
}

/// A torn plate with its ribs, 30 m.
pub fn debris() -> Shape {
    let mut s = Shape::default();
    let plate = Paint::plain(0.22, 0.22, 0.23).plated(5.0);
    s.block(Vec3::ZERO, Vec3::new(20.0, 1.6, 30.0), plate);
    s.block(Vec3::new(-5.0, 3.0, 4.0), Vec3::new(2.0, 5.0, 34.0), DARK);
    s.block(Vec3::new(6.0, 2.4, -3.0), Vec3::new(2.0, 4.0, 26.0), DARK);
    s.block(Vec3::new(11.0, 0.6, -9.0), Vec3::new(9.0, 1.4, 11.0), plate);
    s
}

/// Something that comes down out of orbit in its own fire, 16 m, with a long trail. It falls the way it looks.
pub fn shell() -> Shape {
    let mut s = Shape::default();
    s.hull(&[(-8.0, 3.0, 3.0, 3.0), (-5.0, 5.4, 5.4, 5.4), (6.0, 4.0, 4.0, 4.0), (8.0, 2.4, 2.4, 2.4)], 0.42, DARK.plated(3.0));
    s.block(Vec3::NEG_Z * 8.0, Vec3::new(6.0, 6.0, 0.8), Paint::plain(1.9, 0.95, 0.35).glowing(2.6));
    s.jet(Vec3::NEG_Z * 9.0, 9.0, 420.0, Vec3::new(1.9, 0.85, 0.3));
    s.jet(Vec3::NEG_Z * 9.0, 4.0, 150.0, Vec3::new(3.0, 2.0, 1.1));
    s.lamp(Vec3::NEG_Z * 9.0, 14.0, Vec3::new(2.4, 1.3, 0.55));
    s
}

/// 90 m, on its way up, the way it looks.
pub fn rocket() -> Shape {
    let mut s = Shape::default();
    s.tube(Vec3::Z * 45.0, Vec3::NEG_Z * 28.0, [5.0, 5.0], 10, PALE.plated(8.0));
    s.tube(Vec3::NEG_Z * 28.0, Vec3::NEG_Z * 45.0, [5.0, 0.4], 10, DARK);
    s.both(|s, side| {
        s.tube(Vec3::new(side * 8.0, 0.0, 45.0), Vec3::new(side * 8.0, 0.0, 2.0), [3.0, 3.0], 8, HULL.plated(8.0));
        s.tube(Vec3::new(side * 8.0, 0.0, 2.0), Vec3::new(side * 8.0, 0.0, -8.0), [3.0, 0.3], 8, DARK);
        s.jet(Vec3::new(side * 8.0, 0.0, 45.0), 7.0, 210.0, Vec3::new(2.6, 1.7, 0.8));
    });
    s.jet(Vec3::Z * 45.0, 11.0, 380.0, Vec3::new(2.8, 1.9, 0.95));
    s.lamp(Vec3::Z * 48.0, 30.0, Vec3::new(2.2, 1.5, 0.75));
    s
}

/// 44 m across.
pub fn bomber() -> Shape {
    let mut s = Shape::default();
    let hull = Paint::plain(0.2, 0.22, 0.25).plated(5.0);
    s.hull(&[(-17.0, 0.6, 0.5, 0.6), (-9.0, 2.4, 2.2, 1.8), (11.0, 3.0, 2.2, 2.0), (17.0, 1.2, 1.2, 1.0)], 0.4, hull);
    s.both(|s, side| {
        // Swept back in three steps.
        for step in 0..3 {
            let x = 5.5 + step as f32 * 6.2;
            s.block(Vec3::new(side * x, 0.0, 1.0 + step as f32 * 3.4), Vec3::new(6.4, 0.7, 11.0 - step as f32 * 2.4), hull);
        }
        s.block(Vec3::new(side * 5.0, 3.0, 14.0), Vec3::new(0.6, 6.0, 6.0), hull);
        s.jet(Vec3::new(side * 2.6, 0.0, 16.0), 1.3, 46.0, WARM);
        s.flash(Vec3::new(side * 21.0, 0.4, 9.0), 1.4, WHITE, BEACON);
    });
    s
}

/// 20 m, on two rotors that are only a blur.
pub fn copter() -> Shape {
    let mut s = Shape::default();
    s.hull(&[(-9.0, 0.8, 0.6, 1.2), (-5.0, 2.2, 2.0, 1.8), (4.0, 2.2, 2.0, 1.6), (10.0, 0.8, 1.2, 0.2)], 0.35, OLIVE);
    s.both(|s, side| {
        s.block(Vec3::new(side * 5.0, 1.4, -1.0), Vec3::new(6.4, 0.6, 2.2), OLIVE);
        s.block(Vec3::new(side * 8.4, 1.8, -1.0), Vec3::new(2.0, 2.6, 5.0), DARK);
        s.tube(Vec3::new(side * 8.4, 3.4, -1.0), Vec3::new(side * 8.4, 3.55, -1.0), [5.4, 5.4], 12, DARK);
        s.flash(Vec3::new(side * 10.0, 1.0, -1.0), 1.0, WHITE, BEACON);
    });
    s.lamp(Vec3::new(0.0, -1.6, -8.0), 2.0, WHITE);
    s
}

/// A gas bag with a deck slung under it, 260 m, for skies without a ground.
pub fn airship() -> Shape {
    let mut s = Shape::default();
    let bag = Paint::plain(0.5, 0.36, 0.22).plated(16.0);
    let cuts = [(-130.0, 3.0), (-112.0, 17.0), (-70.0, 30.0), (0.0, 35.0), (70.0, 28.0), (112.0, 14.0), (128.0, 5.0)];
    s.hull(&cuts.map(|(z, wide)| (z, wide, wide, wide)), 0.42, bag);
    s.block(Vec3::new(0.0, -42.0, -8.0), Vec3::new(20.0, 12.0, 130.0), HULL.plated(7.0).lit(0.45));
    s.block(Vec3::new(0.0, -34.0, -8.0), Vec3::new(8.0, 8.0, 90.0), DARK);
    s.both(|s, side| {
        s.block(Vec3::new(side * 24.0, -36.0, 34.0), Vec3::new(30.0, 2.0, 5.0), DARK);
        s.block(Vec3::new(side * 40.0, -36.0, 34.0), Vec3::new(9.0, 9.0, 22.0), HULL.plated(5.0));
        s.jet(Vec3::new(side * 40.0, -36.0, 45.0), 5.0, 70.0, WARM);
        s.block(Vec3::new(side * 21.0, 0.0, 106.0), Vec3::new(30.0, 2.0, 30.0), bag);
        s.flash(Vec3::new(side * 36.0, 0.0, 0.0), 4.0, WHITE, BEACON);
    });
    s.block(Vec3::new(0.0, 22.0, 106.0), Vec3::new(2.0, 30.0, 30.0), bag);
    s.lamp(Vec3::new(0.0, -40.0, -74.0), 8.0, WARM);
    s
}

/// The lamps of something that drives. Seen from behind they are red and small.
fn headlights(s: &mut Shape, wide: f32, high: f32, long: f32) {
    s.both(|s, side| {
        s.lamp(Vec3::new(side * wide, high, -long), 1.5, Vec3::new(1.9, 1.7, 1.3));
        s.lamp(Vec3::new(side * wide, high, long), 0.6, Vec3::new(1.1, 0.16, 0.08));
    });
}

/// 13 m.
pub fn truck() -> Shape {
    let mut s = Shape::default();
    s.block(Vec3::new(0.0, 1.9, -5.0), Vec3::new(2.6, 2.6, 2.8), OLIVE);
    s.block(Vec3::new(0.0, 2.5, -6.3), Vec3::new(2.2, 0.9, 0.3), DARK);
    s.block(Vec3::new(0.0, 2.5, 1.6), Vec3::new(2.9, 3.4, 9.4), Paint::plain(0.26, 0.27, 0.22));
    s.block(Vec3::new(0.0, 0.5, 0.0), Vec3::new(2.4, 1.0, 12.0), DARK);
    headlights(&mut s, 1.0, 1.2, 6.5);
    s
}

/// 15 m, with a round tank.
pub fn fuel_truck() -> Shape {
    let mut s = Shape::default();
    s.block(Vec3::new(0.0, 1.9, -6.0), Vec3::new(2.6, 2.6, 2.8), PALE);
    s.block(Vec3::new(0.0, 2.5, -7.3), Vec3::new(2.2, 0.9, 0.3), DARK);
    s.tube(Vec3::new(0.0, 2.5, -3.8), Vec3::new(0.0, 2.5, 7.0), [1.6, 1.6], 8, PALE);
    s.block(Vec3::new(0.0, 0.5, 0.0), Vec3::new(2.4, 1.0, 14.0), DARK);
    headlights(&mut s, 1.0, 1.2, 7.4);
    s
}

/// 12 m, lit from inside.
pub fn bus() -> Shape {
    let mut s = Shape::default();
    s.block(Vec3::new(0.0, 1.9, 0.0), Vec3::new(2.7, 2.9, 12.0), PALE);
    s.block(Vec3::new(0.0, 2.4, 0.0), Vec3::new(2.76, 0.9, 11.2), Paint::plain(1.2, 0.95, 0.6).glowing(1.0));
    s.block(Vec3::new(0.0, 0.3, 0.0), Vec3::new(2.4, 0.6, 10.0), DARK);
    headlights(&mut s, 1.0, 1.0, 6.1);
    s
}

/// 4.6 m.
pub fn car() -> Shape {
    let mut s = Shape::default();
    s.block(Vec3::new(0.0, 0.7, 0.0), Vec3::new(1.9, 0.8, 4.6), Paint::plain(0.36, 0.38, 0.42));
    s.wedge(Vec3::new(0.0, 1.4, 0.3), Vec3::new(1.7, 0.7, 2.5), Vec2::new(0.8, 0.7), DARK);
    headlights(&mut s, 0.7, 0.7, 2.4);
    s
}

/// The same with a lamp that turns.
pub fn siren_car() -> Shape {
    let mut s = Shape::default();
    s.block(Vec3::new(0.0, 1.5, 0.0), Vec3::new(2.3, 2.2, 6.0), PALE);
    s.block(Vec3::new(0.0, 1.9, -2.6), Vec3::new(2.0, 0.8, 1.0), DARK);
    headlights(&mut s, 0.8, 0.9, 3.1);
    s.flash(Vec3::new(0.0, 3.0, -1.0), 4.0, Vec3::new(0.5, 0.75, 2.4), Vec2::new(0.8, 0.4));
    s
}

/// 9 m.
pub fn tank() -> Shape {
    let mut s = Shape::default();
    s.wedge(Vec3::new(0.0, 1.3, 0.0), Vec3::new(4.6, 1.6, 8.6), Vec2::new(0.9, 0.86), OLIVE);
    s.wedge(Vec3::new(0.0, 2.7, 0.6), Vec3::new(3.0, 1.3, 4.0), Vec2::new(0.7, 0.75), OLIVE);
    s.block(Vec3::new(0.0, 2.7, -4.0), Vec3::new(0.35, 0.35, 5.6), DARK);
    s.both(|s, side| {
        s.block(Vec3::new(side * 2.0, 0.7, 0.0), Vec3::new(0.9, 1.4, 8.8), DARK);
    });
    s
}

/// A light mech that marches, 17 m. Its legs swing as fast as it goes.
pub fn mech() -> Shape {
    let mut s = Shape::default();
    let hip = 8.4;
    let armor = Paint::plain(0.25, 0.27, 0.29);
    s.wedge(Vec3::new(0.0, 12.0, 0.0), Vec3::new(4.8, 5.4, 4.2), Vec2::new(1.2, 1.1), armor);
    s.block(Vec3::new(0.0, 15.7, -0.4), Vec3::new(1.7, 1.7, 1.9), DARK);
    s.block(Vec3::new(0.0, 15.8, -1.4), Vec3::new(1.2, 0.35, 0.2), Paint::plain(1.5, 1.1, 0.5).glowing(1.4));
    s.block(Vec3::new(0.0, 8.8, 0.0), Vec3::new(3.0, 1.6, 2.6), DARK);
    s.block(Vec3::new(0.0, 13.0, 2.9), Vec3::new(3.6, 4.4, 2.0), DARK);
    s.both(|s, side| {
        s.block(Vec3::new(side * 3.9, 13.4, 0.0), Vec3::new(2.4, 2.6, 3.2), armor);
        s.block(Vec3::new(side * 4.0, 10.4, -0.6), Vec3::new(1.4, 4.0, 1.6), DARK);
        s.swing(1, -side * 0.6, 12.6, hip);
        s.block(Vec3::new(side * 1.7, 6.3, 0.0), Vec3::new(1.7, 4.4, 2.0), armor);
        s.block(Vec3::new(side * 1.7, 2.4, 0.3), Vec3::new(1.9, 4.4, 2.3), armor);
        s.block(Vec3::new(side * 1.7, 0.45, -0.5), Vec3::new(2.1, 0.9, 4.0), DARK);
        s.swing(3, side, hip, hip);
    });
    // A long gun in its right hand.
    s.block(Vec3::new(4.0, 9.0, -3.4), Vec3::new(0.8, 1.1, 8.0), DARK);
    s
}

/// One car of a train, 24 m, lit from inside. Set them 25 m apart for a train.
pub fn tram() -> Shape {
    let mut s = Shape::default();
    s.block(Vec3::new(0.0, 2.3, 0.0), Vec3::new(3.2, 3.6, 24.0), PALE);
    s.block(Vec3::new(0.0, 2.9, 0.0), Vec3::new(3.26, 1.2, 22.6), Paint::plain(1.3, 1.02, 0.62).glowing(1.1));
    s.block(Vec3::new(0.0, 0.3, 0.0), Vec3::new(2.6, 0.7, 21.0), DARK);
    s
}

/// A car that climbs a cable or a tower, 22 m wide and three floors high. Give its way [`super::Up::Upright`].
pub fn lift() -> Shape {
    let mut s = Shape::default();
    for floor in 0..3 {
        let y = floor as f32 * 7.0;
        s.block(Vec3::new(0.0, y, 0.0), Vec3::new(22.0, 5.0, 14.0), PALE.plated(5.0).lit(0.75));
        s.block(Vec3::new(0.0, y + 3.4, 0.0), Vec3::new(24.0, 1.8, 16.0), DARK);
    }
    s.block(Vec3::new(0.0, 8.0, 8.6), Vec3::new(8.0, 26.0, 4.0), HULL.plated(5.0));
    s.lamp(Vec3::new(0.0, 20.0, 0.0), 5.0, WARM);
    s.lamp(Vec3::new(0.0, -4.0, 0.0), 5.0, WARM);
    s
}

/// 30 m, with a wake of foam.
pub fn boat() -> Shape {
    let mut s = Shape::default();
    s.hull(&[(-15.0, 0.3, 3.4, 0.6), (-7.0, 3.2, 2.6, 0.9), (15.0, 3.8, 2.0, 0.9)], 0.15, PALE.plated(4.0));
    s.wedge(Vec3::new(0.0, 4.4, 2.0), Vec3::new(5.0, 4.4, 11.0), Vec2::new(0.75, 0.75), PALE.plated(4.0).lit(0.6));
    s.block(Vec3::new(0.0, 8.4, 3.0), Vec3::new(0.5, 4.0, 0.5), DARK);
    s.lamp(Vec3::new(0.0, 10.4, 3.0), 2.4, WARM);
    s.lamp(Vec3::new(0.0, 3.4, -13.0), 2.0, WHITE);
    wake(&mut s, 3.8, 15.0, 70.0);
    s
}

/// Foam behind something that swims: a flat pale strip that narrows.
fn wake(s: &mut Shape, wide: f32, from: f32, long: f32) {
    let foam = Paint::plain(0.42, 0.45, 0.48);
    let y = 0.35;
    s.both(|s, side| {
        let near = [Vec3::new(side * wide * 0.4, y, from - 3.0), Vec3::new(side * wide, y, from - 3.0)];
        let far = Vec3::new(side * wide * 2.6, y, from + long);
        s.face(&[near[0], near[1], far], Vec3::Y, foam);
    });
}

/// A warship on the sea, 190 m.
pub fn warship() -> Shape {
    let mut s = Shape::default();
    let hull = Paint::plain(0.26, 0.29, 0.33).plated(9.0);
    s.hull(&[(-95.0, 0.6, 14.0, 1.0), (-55.0, 9.0, 10.5, 2.0), (40.0, 12.0, 9.0, 2.0), (95.0, 10.0, 8.0, 2.0)], 0.12, hull);
    s.wedge(Vec3::new(0.0, 17.0, 4.0), Vec3::new(17.0, 16.0, 50.0), Vec2::new(0.7, 0.75), hull.lit(0.3));
    s.wedge(Vec3::new(0.0, 29.0, -4.0), Vec3::new(9.0, 10.0, 18.0), Vec2::new(0.8, 0.7), hull.lit(0.45));
    s.wedge(Vec3::new(0.0, 15.0, 48.0), Vec3::new(12.0, 12.0, 20.0), Vec2::new(0.7, 0.7), hull);
    s.block(Vec3::new(0.0, 41.0, 0.0), Vec3::new(1.2, 16.0, 1.2), DARK);
    s.flash(Vec3::new(0.0, 50.0, 0.0), 3.6, WHITE, BEACON);
    turrets(&mut s, &[(-58.0, 11.0), (-34.0, 14.0), (72.0, 9.0)], 0.8);
    wake(&mut s, 11.0, 95.0, 260.0);
    s
}

/// Something that lives in the deep, 88 m long: a slow dark back, two wide fins, and a tail that gets thinner and thinner, with rows
/// of lights down its sides that run from its head to the end of its tail.
pub fn leviathan() -> Shape {
    let mut s = Shape::default();
    let skin = Paint::plain(0.05, 0.075, 0.085);
    s.hull(
        &[
            (-34.0, 0.6, 0.8, 0.4),
            (-31.0, 4.2, 3.0, 2.4),
            (-22.0, 7.4, 5.2, 4.6),
            (-8.0, 8.2, 5.8, 5.4),
            (8.0, 6.0, 4.4, 3.8),
            (24.0, 3.2, 2.6, 2.0),
            (40.0, 1.3, 1.2, 0.9),
            (54.0, 0.3, 0.4, 0.3),
        ],
        0.34,
        skin,
    );
    s.both(|s, side| {
        // Its fins lie out to the sides like wings.
        let fin = [
            Vec3::new(side * 6.0, -1.0, -19.0),
            Vec3::new(side * 27.0, 3.0, -2.0),
            Vec3::new(side * 23.0, 2.2, 5.0),
            Vec3::new(side * 6.0, -1.0, -4.0),
        ];
        s.face(&fin, Vec3::Y, skin);
        s.face(&fin.map(|at| at - Vec3::Y * 0.3), Vec3::NEG_Y, skin);
        let tail = [Vec3::new(side * 0.4, 0.2, 34.0), Vec3::new(side * 11.0, 0.8, 49.0), Vec3::new(side * 0.4, 0.2, 43.0)];
        s.face(&tail, Vec3::Y, skin);
        s.face(&tail.map(|at| at - Vec3::Y * 0.2), Vec3::NEG_Y, skin);
        for nth in 0..15 {
            let along = nth as f32 / 14.0;
            let z = -29.0 + 80.0 * along;
            let wide = 8.4 * (1.0 - along).powf(0.8) * (along * 9.0 + 0.35).min(1.0) + 0.4;
            let color = Vec3::new(0.16, 2.6, 2.9).lerp(Vec3::new(0.5, 0.9, 3.4), along);
            // Each has a beat of its own, so that the light seems to run along it.
            s.flash(Vec3::new(side * wide, -0.8, z), 3.6 - 1.9 * along, color, Vec2::new(3.1 + along * 0.4, 0.62));
            s.lamp(Vec3::new(side * wide, -0.8, z), 1.5 - 0.7 * along, color * 0.5);
        }
        s.lamp(Vec3::new(side * 26.5, 3.0, 0.5), 2.6, Vec3::new(0.4, 1.6, 3.2));
    });
    // One more hangs out in front of its head.
    s.lamp(Vec3::new(0.0, 6.4, -41.0), 4.4, Vec3::new(1.4, 3.6, 2.4));
    s
}
