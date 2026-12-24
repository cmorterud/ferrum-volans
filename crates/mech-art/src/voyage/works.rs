//! What there is to fly to: great wheels, drums, ships and platforms, kilometers across and only ever seen from
//! outside and from afar. They are made here out of plates and pipes, so they load nothing and are there at once.
//! All of them have their middle at zero and turn their front to +z, where whoever comes to them comes from.

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use std::f32::consts::{PI, TAU};

use crate::fx::Dice;

/// How many meters of hull one picture of it covers. Up close it covers far less, but from here plates have to be as
/// large as houses to be seen at all.
const TILE: f32 = 420.0;
/// And one picture of windows.
const WINDOWS: f32 = 620.0;

/// Something to fly to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Thing {
    /// A wheel that turns, with a hub.
    Wheel,
    /// A drum that is lived in on the inside.
    Drum,
    /// Decks that hang over the clouds, with pipes that reach down into them.
    Rig,
    /// A ring of furnaces round nothing.
    Foundry,
    /// The top of a cable that comes up from the ground.
    Anchor,
    /// A long ship.
    Liner,
    /// The same with fire in its side.
    Pyre,
    /// A fortress with drives.
    Fortress,
    /// What is left of a fleet.
    Wrecks,
    /// A ring with a hub, and a long arm out of that.
    Halyard,
}

impl Thing {
    /// Its meshes, each with the name of its paint in `surfaces.rs`.
    pub fn build(self) -> Vec<(&'static str, Mesh)> {
        let mut works = Works::new(self as u32 + 11);
        match self {
            Self::Wheel => works.wheel(),
            Self::Drum => works.drum(),
            Self::Rig => works.rig(),
            Self::Foundry => works.foundry(),
            Self::Anchor => works.anchor(),
            Self::Liner => works.liner(false),
            Self::Pyre => works.liner(true),
            Self::Fortress => works.fortress(),
            Self::Wrecks => works.wrecks(),
            Self::Halyard => works.halyard(),
        }
        works.finish()
    }
}

/// All faces with one paint.
#[derive(Default)]
struct Faces {
    at: Vec<Vec3>,
    normal: Vec<Vec3>,
    uv: Vec<Vec2>,
    tangent: Vec<Vec4>,
    index: Vec<u32>,
}

struct Works {
    paints: Vec<(&'static str, Faces)>,
    dice: Dice,
}

impl Works {
    fn new(seed: u32) -> Self {
        Self { paints: Vec::new(), dice: Dice(seed.wrapping_mul(7_919)) }
    }

    fn finish(self) -> Vec<(&'static str, Mesh)> {
        let mesh = |faces: Faces| {
            Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
                .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, faces.at)
                .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, faces.normal)
                .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, faces.uv)
                .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, faces.tangent)
                .with_inserted_indices(Indices::U32(faces.index))
        };
        self.paints.into_iter().map(|(paint, faces)| (paint, mesh(faces))).collect()
    }

    /// Four corners, counterclockwise as seen from outside. The picture on it runs along its first side.
    fn face(&mut self, paint: &'static str, corners: [Vec3; 4]) {
        let [a, b, c, d] = corners;
        let along = (b - a).normalize_or(Vec3::X);
        let normal = (c - a).cross(d - b).normalize_or(Vec3::Y);
        let up = normal.cross(along);
        // Every face starts somewhere else on the picture.
        let from = Vec2::new(self.dice.unit(), self.dice.unit());
        let tile = if paint == "lit" { WINDOWS } else { TILE };
        let index = self.paints.iter().position(|(its, _)| *its == paint).unwrap_or_else(|| {
            self.paints.push((paint, Faces::default()));
            self.paints.len() - 1
        });
        let faces = &mut self.paints[index].1;
        let first = faces.at.len() as u32;
        for corner in corners {
            faces.at.push(corner);
            faces.normal.push(normal);
            faces.uv.push(from + Vec2::new((corner - a).dot(along), -(corner - a).dot(up)) / tile);
            faces.tangent.push(along.extend(1.0));
        }
        faces.index.extend([first, first + 1, first + 2, first, first + 2, first + 3]);
    }

    /// A box with its middle at `place`.
    fn block(&mut self, paint: &'static str, place: Transform, size: Vec3) {
        self.taper(paint, place, size, Vec2::ONE);
    }

    /// A box whose end at +z is smaller, by so much across and up.
    fn taper(&mut self, paint: &'static str, place: Transform, size: Vec3, end: Vec2) {
        let half = size / 2.0;
        let corner = |x: f32, y: f32, z: f32| {
            let less = if z > 0.0 { end } else { Vec2::ONE };
            place.transform_point(Vec3::new(x * half.x * less.x, y * half.y * less.y, z * half.z))
        };
        let c = corner;
        self.face(paint, [c(-1., -1., 1.), c(1., -1., 1.), c(1., 1., 1.), c(-1., 1., 1.)]);
        self.face(paint, [c(1., -1., -1.), c(-1., -1., -1.), c(-1., 1., -1.), c(1., 1., -1.)]);
        self.face(paint, [c(1., -1., 1.), c(1., -1., -1.), c(1., 1., -1.), c(1., 1., 1.)]);
        self.face(paint, [c(-1., -1., -1.), c(-1., -1., 1.), c(-1., 1., 1.), c(-1., 1., -1.)]);
        self.face(paint, [c(-1., 1., 1.), c(1., 1., 1.), c(1., 1., -1.), c(-1., 1., -1.)]);
        self.face(paint, [c(-1., -1., -1.), c(1., -1., -1.), c(1., -1., 1.), c(-1., -1., 1.)]);
    }

    /// Round the z axis of `place`: an outline of how far out and how far along, drawn round in so many flat sides, from
    /// one share of the way round to another. Outlines run toward -z on their outside.
    fn round(&mut self, paint: &'static str, place: Transform, outline: &[Vec2], sides: usize, part: (f32, f32)) {
        for side in 0..sides {
            let turn = |step: usize| (part.0 + (part.1 - part.0) * step as f32 / sides as f32) * TAU;
            let (from, to) = (Vec2::from_angle(turn(side)), Vec2::from_angle(turn(side + 1)));
            let at = |way: Vec2, p: Vec2| place.transform_point((way * p.x).extend(p.y));
            for pair in outline.windows(2) {
                self.face(paint, [at(from, pair[1]), at(to, pair[1]), at(to, pair[0]), at(from, pair[0])]);
            }
        }
    }

    /// A pipe from one place to another.
    fn pipe(&mut self, paint: &'static str, from: Vec3, to: Vec3, wide: f32, sides: usize) {
        let long = from.distance(to);
        let place = Transform::from_translation((from + to) / 2.0)
            .with_rotation(Quat::from_rotation_arc(Vec3::Z, (to - from).normalize_or(Vec3::Z)));
        let ends =
            [Vec2::new(0.0, long / 2.0), Vec2::new(wide, long / 2.0), Vec2::new(wide, -long / 2.0), Vec2::new(0.0, -long / 2.0)];
        self.round(paint, place, &ends, sides, (0.0, 1.0));
    }

    /// Boxes of all sizes that stand on a flat piece of hull, whose up is the y of `place`. They are what makes it large.
    fn crust(&mut self, place: Transform, wide: Vec2, count: usize, large: f32) {
        for _ in 0..count {
            // Many small ones and few large ones.
            let share = self.dice.unit().powi(3) * 0.85 + 0.15;
            let long = self.dice.range(0.4, 2.6);
            let size = Vec3::new(large * share * long, large * share * self.dice.range(0.2, 0.75), large * share / long.sqrt());
            let size = if self.dice.unit() < 0.5 { size } else { Vec3::new(size.z, size.y, size.x) };
            let room = (wide / 2.0 - size.xz() / 2.0).max(Vec2::ZERO);
            let at = Vec3::new(self.dice.spread(room.x), size.y / 2.0, self.dice.spread(room.y));
            let paint = match (self.dice.unit() * 12.0) as u32 {
                0..=4 => "hull_dark",
                5..=7 => "hull",
                8 => "steel",
                9 => "trim",
                _ => "lit",
            };
            self.block(paint, place * Transform::from_translation(at), size);
        }
    }

    /// A lamp that can be seen from far off.
    fn lamp(&mut self, paint: &'static str, at: Vec3, size: f32) {
        self.block(paint, Transform::from_translation(at), Vec3::splat(size));
    }

    /// A box with a crust on the sides that show.
    fn hulk(&mut self, paint: &'static str, place: Transform, size: Vec3, count: usize, large: f32) {
        self.block(paint, place, size);
        let faces = [
            (Quat::IDENTITY, size.y, Vec2::new(size.x, size.z)),
            (Quat::from_rotation_z(PI), size.y, Vec2::new(size.x, size.z)),
            (Quat::from_rotation_z(PI / 2.0), size.x, Vec2::new(size.y, size.z)),
            (Quat::from_rotation_z(-PI / 2.0), size.x, Vec2::new(size.y, size.z)),
            (Quat::from_rotation_x(PI / 2.0), size.z, Vec2::new(size.x, size.y)),
            (Quat::from_rotation_x(-PI / 2.0), size.z, Vec2::new(size.x, size.y)),
        ];
        let whole: f32 = faces.iter().map(|(_, _, wide)| wide.x * wide.y).sum();
        for (turn, high, wide) in faces {
            let on = Transform::from_rotation(turn) * Transform::from_xyz(0.0, high / 2.0, 0.0);
            self.crust(place * on, wide, (count as f32 * wide.x * wide.y / whole) as usize, large.min(wide.min_element() * 0.6));
        }
    }

    /// The rim is 6 km across. Its floor is the inside of the outer wall, and light falls in through the inner one.
    fn wheel(&mut self) {
        const RIM: f32 = 2_700.0;
        const WIDE: f32 = 330.0;
        const DEEP: f32 = 420.0;
        let whole = (0.0, 1.0);
        let still = Transform::IDENTITY;
        let v = Vec2::new;
        self.round("hull", still, &[v(RIM - DEEP, WIDE), v(RIM, WIDE), v(RIM + 60.0, WIDE - 70.0)], 96, whole);
        self.round("hull", still, &[v(RIM + 60.0, 70.0 - WIDE), v(RIM, -WIDE), v(RIM - DEEP, -WIDE)], 96, whole);
        self.round("hull_dark", still, &[v(RIM + 60.0, WIDE - 70.0), v(RIM + 60.0, 70.0 - WIDE)], 96, whole);
        self.round("lit", still, &[v(RIM - DEEP, -WIDE), v(RIM - DEEP, WIDE)], 96, whole);
        // Bands of light along both faces, and ribs over them.
        for face in [WIDE + 4.0, -WIDE - 4.0] {
            let band = [v(RIM - 250.0, face), v(RIM - 200.0, face)];
            let band = if face > 0.0 { band } else { [band[1], band[0]] };
            self.round("lamp", still, &band, 96, whole);
        }
        for rib in 0..48 {
            let turn = Quat::from_rotation_z(rib as f32 / 48.0 * TAU);
            let wide = if rib % 8 == 0 { 210.0 } else { 46.0 };
            let place = Transform::from_rotation(turn) * Transform::from_xyz(RIM - DEEP / 2.0 + 15.0, 0.0, 0.0);
            let paint = if rib % 8 == 0 { "bone" } else { "hull_dark" };
            self.block(paint, place, Vec3::new(DEEP + 130.0, wide, WIDE * 2.0 + 60.0));
            if rib % 8 == 4 {
                self.lamp("heat", turn * Vec3::new(RIM + 90.0, 0.0, WIDE), 34.0);
            }
            for face in [1.0, -1.0] {
                let turn = Quat::from_rotation_z((rib as f32 + 0.5) / 48.0 * TAU);
                let on = Transform::from_rotation(turn) * Transform::from_xyz(RIM - DEEP / 2.0 - 40.0, 0.0, face * WIDE);
                let on = on * Transform::from_rotation(Quat::from_rotation_x(face * PI / 2.0));
                self.crust(on, Vec2::new(DEEP * 0.7, 290.0), 9, 110.0);
            }
        }
        for spoke in 0..6 {
            let turn = Quat::from_rotation_z(spoke as f32 / 6.0 * TAU);
            let way = turn * Vec3::X;
            self.pipe("hull", way * 380.0, way * (RIM - DEEP), 105.0, 10);
            for side in [-1.0, 1.0] {
                let off = turn * Vec3::Y * 175.0 * side;
                self.pipe("hull_dark", way * 300.0 + off, way * (RIM - DEEP) + off, 24.0, 6);
            }
            for ring in 1..9 {
                let at = way * (380.0 + ring as f32 * 210.0);
                self.block("hull_dark", Transform::from_translation(at).with_rotation(turn), Vec3::new(42.0, 400.0, 230.0));
            }
        }
        // The hub does not turn with it. Ships dock at its end.
        let hub = [
            v(0.0, 1_350.0),
            v(170.0, 1_350.0),
            v(210.0, 1_000.0),
            v(430.0, 860.0),
            v(470.0, 200.0),
            v(470.0, -700.0),
            v(240.0, -1_100.0),
            v(0.0, -1_100.0),
        ];
        self.round("hull", still, &hub, 28, whole);
        self.round("lit", still, &[v(480.0, 620.0), v(480.0, 330.0)], 28, whole);
        self.round("trim", still, &[v(215.0, 1_010.0), v(236.0, 960.0), v(236.0, 930.0)], 28, whole);
        self.round("lamp", still, &[v(60.0, 1_354.0), v(130.0, 1_354.0)], 28, whole);
        for wing in [0.0, PI / 2.0, PI, PI * 1.5] {
            let turn = Quat::from_rotation_z(wing + 0.5);
            let place = Transform::from_translation(turn * Vec3::X * 860.0 - Vec3::Z * 850.0).with_rotation(turn);
            self.block("steel", place, Vec3::new(1_000.0, 14.0, 330.0));
        }
    }

    /// 6 km long, with its doors toward whoever comes.
    fn drum(&mut self) {
        let (still, whole, v) = (Transform::IDENTITY, (0.0, 1.0), Vec2::new);
        const WIDE: f32 = 1_250.0;
        const LONG: f32 = 3_000.0;
        let outline = [
            v(420.0, LONG + 330.0),
            v(1_020.0, LONG + 200.0),
            v(WIDE, LONG),
            v(WIDE, -LONG),
            v(900.0, -LONG - 300.0),
            v(0.0, -LONG - 300.0),
        ];
        self.round("hull", still, &outline, 48, whole);
        for ring in 0..15 {
            let z = LONG - 90.0 - ring as f32 * 415.0;
            let paint = if ring % 7 == 0 { "bone" } else { "hull_dark" };
            let wide = if ring % 7 == 0 { 120.0 } else { 45.0 };
            self.round(
                paint,
                still,
                &[v(WIDE, z + wide), v(WIDE + 60.0, z + wide * 0.7), v(WIDE + 60.0, z - wide * 0.7), v(WIDE, z - wide)],
                48,
                whole,
            );
        }
        // Three long windows, with day behind them.
        for window in 0..3 {
            let from = window as f32 / 3.0 + 0.04;
            for pane in 0..14 {
                let z = LONG - 150.0 - pane as f32 * 415.0;
                self.round("glass_day", still, &[v(WIDE + 8.0, z), v(WIDE + 8.0, z - 300.0)], 6, (from, from + 0.1));
            }
            for row in 0..44 {
                let turn = Quat::from_rotation_z((from + 0.1 + 0.2 * self.dice.unit()) * TAU);
                let place = Transform::from_rotation(turn) * Transform::from_xyz(WIDE, 0.0, LONG - 200.0 - row as f32 * 132.0);
                self.crust(place * Transform::from_rotation(Quat::from_rotation_z(-PI / 2.0)), Vec2::new(230.0, 260.0), 6, 130.0);
            }
        }
        // The harbor in its end.
        self.round("hull_dark", still, &[v(0.0, LONG + 160.0), v(400.0, LONG + 160.0)], 32, whole);
        self.round("hull_dark", still, &[v(400.0, LONG + 160.0), v(420.0, LONG + 330.0)], 32, whole);
        self.round("lamp", still, &[v(428.0, LONG + 334.0), v(470.0, LONG + 325.0)], 32, whole);
        for ray in 0..12 {
            let place = Transform::from_rotation(Quat::from_rotation_z(ray as f32 / 12.0 * TAU))
                * Transform::from_xyz(745.0, 0.0, LONG + 262.0);
            let tilt = Transform::from_rotation(Quat::from_rotation_y(0.22));
            self.block(if ray % 3 == 0 { "bone" } else { "hull_dark" }, place * tilt, Vec3::new(600.0, 40.0, 80.0));
            self.crust(
                place * tilt * Transform::from_rotation(Quat::from_rotation_x(PI / 2.0)),
                Vec2::new(520.0, 240.0),
                12,
                90.0,
            );
        }
        self.block("lamp", Transform::from_xyz(0.0, 0.0, LONG + 165.0), Vec3::new(260.0, 26.0, 8.0));
        self.block("lamp", Transform::from_xyz(0.0, 0.0, LONG + 165.0), Vec3::new(26.0, 260.0, 8.0));
    }

    /// Decks under one another, chimneys on top, and pipes that go down out of sight.
    fn rig(&mut self) {
        for (level, wide) in [(0.0, 1_500.0), (-230.0, 1_050.0), (-430.0, 620.0)] {
            self.hulk("hull", Transform::from_xyz(0.0, level, 0.0), Vec3::new(wide, 90.0, wide * 0.8), 260, 95.0);
            self.block("lit", Transform::from_xyz(0.0, level - 70.0, 0.0), Vec3::new(wide * 0.94, 60.0, wide * 0.75));
        }
        for tower in 0..17 {
            let at = Vec3::new(self.dice.spread(640.0), 0.0, self.dice.spread(500.0));
            let (high, wide) = (self.dice.range(180.0, 720.0), self.dice.range(26.0, 74.0));
            self.pipe(if tower % 3 == 0 { "bone" } else { "hull_dark" }, at, at + Vec3::Y * high, wide, 12);
            self.pipe("hull_dark", at + Vec3::Y * high * 0.82, at + Vec3::Y * high * 0.88, wide * 1.35, 12);
            self.lamp(if tower % 2 == 0 { "heat" } else { "lamp" }, at + Vec3::Y * (high + 8.0), 15.0);
        }
        for pipe in 0..9 {
            let at = Vec3::new(self.dice.spread(300.0), -400.0, self.dice.spread(230.0));
            let foot = at - Vec3::Y * self.dice.range(1_800.0, 3_400.0);
            self.pipe(if pipe % 4 == 0 { "trim" } else { "steel" }, at, foot, 26.0, 8);
        }
        for side in [-1.0, 1.0] {
            // What keeps it up.
            let at = Vec3::new(side * 1_050.0, -40.0, 0.0);
            self.pipe("hull", at + Vec3::Z * 760.0, at - Vec3::Z * 760.0, 190.0, 18);
            self.pipe("trim", at + Vec3::Z * 420.0, at + Vec3::Z * 380.0, 200.0, 18);
            self.pipe("hull_dark", Vec3::new(side * 700.0, 0.0, 200.0), at + Vec3::Z * 200.0, 50.0, 8);
            self.pipe("hull_dark", Vec3::new(side * 700.0, 0.0, -200.0), at - Vec3::Z * 200.0, 50.0, 8);
        }
    }

    /// Eight furnaces on a ring, with what they melt running between them.
    fn foundry(&mut self) {
        let (still, v) = (Transform::IDENTITY, Vec2::new);
        const RING: f32 = 1_500.0;
        self.round(
            "hull_dark",
            still,
            &[
                v(RING - 110.0, 90.0),
                v(RING + 110.0, 90.0),
                v(RING + 110.0, -90.0),
                v(RING - 110.0, -90.0),
                v(RING - 110.0, 90.0),
            ],
            64,
            (0.04, 0.96),
        );
        self.round("heat", still, &[v(RING - 24.0, 94.0), v(RING + 24.0, 94.0)], 64, (0.05, 0.95));
        for part in 0..8 {
            let turn = Quat::from_rotation_z((part as f32 + 0.5) / 8.0 * TAU);
            let place = Transform::from_rotation(turn) * Transform::from_xyz(RING, 0.0, 0.0);
            self.hulk(if part % 2 == 0 { "hull" } else { "hull_dark" }, place, Vec3::new(460.0, 330.0, 420.0), 90, 110.0);
            self.pipe("bone", turn * Vec3::new(RING, 0.0, 210.0), turn * Vec3::new(RING, 0.0, 330.0), 120.0, 16);
            self.pipe("heat", turn * Vec3::new(RING, 0.0, 320.0), turn * Vec3::new(RING, 0.0, 334.0), 84.0, 16);
            self.pipe("hull_dark", turn * Vec3::X * (RING - 200.0), turn * Vec3::X * 330.0, 26.0, 6);
        }
        self.hulk("hull", still, Vec3::new(420.0, 420.0, 900.0), 150, 100.0);
        self.block("lamp", Transform::from_xyz(0.0, 0.0, 456.0), Vec3::new(200.0, 20.0, 12.0));
    }

    /// A cable from the ground, and the city at the top of it.
    fn anchor(&mut self) {
        let (v, whole) = (Vec2::new, (0.0, 1.0));
        let up = Transform::from_rotation(Quat::from_rotation_x(-PI / 2.0));
        for (off, wide) in
            [(Vec3::ZERO, 34.0), (Vec3::X * 90.0, 11.0), (Vec3::X * -90.0, 11.0), (Vec3::Z * 90.0, 11.0), (Vec3::Z * -90.0, 11.0)]
        {
            self.pipe("steel", off + Vec3::Y * 2_600.0, off - Vec3::Y * 26_000.0, wide, 8);
        }
        for (level, wide, high) in [(900.0, 420.0, 80.0), (380.0, 1_150.0, 110.0), (60.0, 760.0, 80.0), (-420.0, 330.0, 90.0)] {
            let at = Transform::from_xyz(0.0, level, 0.0) * up;
            self.round("hull", at, &[v(0.0, high), v(wide * 0.86, high), v(wide, high * 0.4)], 36, whole);
            self.round("lit", at, &[v(wide, high * 0.4), v(wide, -high * 0.4)], 36, whole);
            self.round("hull_dark", at, &[v(wide, -high * 0.4), v(wide * 0.8, -high), v(0.0, -high)], 36, whole);
            self.crust(Transform::from_xyz(0.0, level + high, 0.0), Vec2::splat(wide * 1.15), 70, 120.0);
        }
        self.pipe("hull", Vec3::Y * 1_300.0, Vec3::Y * -800.0, 150.0, 18);
        for car in 0..9 {
            let at = Vec3::new(if car % 2 == 0 { 90.0 } else { -90.0 }, -1_100.0 - car as f32 * 900.0, 60.0);
            self.block("bone", Transform::from_translation(at), Vec3::new(56.0, 130.0, 56.0));
            self.lamp("lamp", at + Vec3::Y * 74.0, 20.0);
        }
    }

    /// 5 km from bow to stern, seen from behind and above: its drives burn toward whoever follows it.
    fn liner(&mut self, burns: bool) {
        for (at, size, count) in [
            (Vec3::new(0.0, 0.0, 200.0), Vec3::new(560.0, 330.0, 3_300.0), 420),
            (Vec3::new(0.0, 210.0, 700.0), Vec3::new(360.0, 150.0, 1_500.0), 180),
            (Vec3::new(0.0, -40.0, 1_950.0), Vec3::new(820.0, 460.0, 620.0), 170),
        ] {
            self.hulk("ship", Transform::from_translation(at), size, count, 100.0);
        }
        let ahead = Transform::from_xyz(0.0, 0.0, -2_050.0).with_rotation(Quat::from_rotation_y(PI));
        self.taper("ship", ahead, Vec3::new(560.0, 330.0, 1_200.0), Vec2::new(0.22, 0.3));
        self.hulk("ship_dark", Transform::from_xyz(0.0, 360.0, 1_020.0), Vec3::new(220.0, 190.0, 260.0), 40, 60.0);
        for side in [-1.0, 1.0] {
            self.block("ship_lit", Transform::from_xyz(side * 283.0, 60.0, 100.0), Vec3::new(10.0, 90.0, 3_000.0));
            self.block("ship_trim", Transform::from_xyz(side * 284.0, -90.0, 100.0), Vec3::new(10.0, 26.0, 3_200.0));
            self.pipe("ship_dark", Vec3::new(side * 520.0, -40.0, 2_330.0), Vec3::new(side * 520.0, -40.0, 1_250.0), 120.0, 16);
            for (across, down, wide) in [(520.0, -40.0, 104.0), (230.0, 90.0, 118.0), (230.0, -170.0, 118.0)] {
                let at = Vec3::new(side * across, down, 2_262.0);
                self.pipe("ship_dark", at, at + Vec3::Z * 90.0, wide, 16);
                self.pipe("sensor", at + Vec3::Z * 80.0, at + Vec3::Z * 96.0, wide * 0.8, 16);
            }
        }
        if burns {
            for _ in 0..34 {
                let at = Vec3::new(self.dice.spread(250.0), self.dice.range(110.0, 175.0), self.dice.range(-1_300.0, 1_500.0));
                let size = Vec3::new(self.dice.range(20.0, 90.0), 26.0, self.dice.range(30.0, 190.0));
                self.block("heat", Transform::from_translation(at), size);
            }
        }
    }

    /// A slab with a keep on it, and drives along its back.
    fn fortress(&mut self) {
        self.hulk("ship", Transform::IDENTITY, Vec3::new(2_600.0, 420.0, 3_000.0), 620, 200.0);
        for (at, size) in [
            (Vec3::new(0.0, 330.0, -300.0), Vec3::new(1_300.0, 260.0, 1_500.0)),
            (Vec3::new(0.0, 620.0, -450.0), Vec3::new(560.0, 330.0, 700.0)),
            (Vec3::new(980.0, 300.0, 700.0), Vec3::new(330.0, 200.0, 700.0)),
            (Vec3::new(-980.0, 300.0, 700.0), Vec3::new(330.0, 200.0, 700.0)),
            (Vec3::new(0.0, -330.0, 100.0), Vec3::new(1_500.0, 260.0, 2_000.0)),
        ] {
            self.hulk("ship_dark", Transform::from_translation(at), size, 150, 130.0);
            self.block(
                "ship_trim",
                Transform::from_translation(at + Vec3::Y * size.y * 0.3),
                Vec3::new(size.x + 10.0, 16.0, size.z + 10.0),
            );
        }
        let ahead = Transform::from_xyz(0.0, -30.0, -2_000.0).with_rotation(Quat::from_rotation_y(PI));
        self.taper("ship", ahead, Vec3::new(2_600.0, 360.0, 1_000.0), Vec2::new(0.4, 0.3));
        for drive in 0..7 {
            let at = Vec3::new((drive as f32 - 3.0) * 350.0, -10.0, 1_500.0);
            self.pipe("ship_dark", at, at + Vec3::Z * 160.0, 150.0, 18);
            self.pipe("sensor", at + Vec3::Z * 150.0, at + Vec3::Z * 166.0, 118.0, 18);
        }
        for side in [-1.0, 1.0] {
            self.block("ship_lit", Transform::from_xyz(side * 1_304.0, 40.0, 0.0), Vec3::new(10.0, 120.0, 2_700.0));
        }
    }

    /// Broken ships all the way across, some of them still with a light on.
    fn wrecks(&mut self) {
        for wreck in 0..46 {
            let near = wreck < 9;
            let place = Vec3::new(self.dice.spread(1.0), self.dice.spread(0.42), self.dice.spread(1.0));
            let at = place * if near { 1_700.0 } else { 3_600.0 };
            let turn = Quat::from_euler(EulerRot::YXZ, self.dice.range(0.0, TAU), self.dice.spread(0.8), self.dice.spread(1.4));
            let place = Transform::from_translation(at).with_rotation(turn);
            let size = Vec3::new(self.dice.range(90.0, 230.0), self.dice.range(60.0, 150.0), self.dice.range(300.0, 1_100.0));
            let size = size * if near { 1.3 } else { 0.7 };
            let paint = ["ship", "ship_dark", "hull_dark"][wreck % 3];
            self.hulk(paint, place, size, if near { 80 } else { 26 }, 70.0);
            // Its ribs show where it broke.
            for rib in 0..6 {
                let on = place * Transform::from_xyz(0.0, 0.0, size.z / 2.0 + 20.0 + rib as f32 * 34.0);
                let less = 1.0 - rib as f32 * 0.09;
                for side in [-1.0, 1.0] {
                    self.block(
                        "hull_dark",
                        on * Transform::from_xyz(side * size.x * 0.46 * less, 0.0, 0.0),
                        Vec3::new(9.0, size.y * less, 9.0),
                    );
                    self.block(
                        "hull_dark",
                        on * Transform::from_xyz(0.0, side * size.y * 0.46 * less, 0.0),
                        Vec3::new(size.x * less, 9.0, 9.0),
                    );
                }
            }
        }
    }

    /// The arm comes toward whoever flies there, with its crown in front. The line along its back is what will be cut.
    fn halyard(&mut self) {
        let (whole, v) = ((0.0, 1.0), Vec2::new);
        const RIM: f32 = 1_350.0;
        /// Where the arm is held, and where the ring is.
        const NECK: f32 = -1_600.0;
        const HUB: f32 = -2_300.0;
        for part in 0..8 {
            let z = 1_950.0 - part as f32 * 480.0;
            let place = Transform::from_xyz(0.0, 0.0, z);
            // Every third part is thinner, with docks at its sides, and the others carry panels or tanks.
            let wide = if part % 3 == 2 { 340.0 } else { 440.0 };
            self.hulk("hull", place, Vec3::new(wide, 300.0, 470.0), 90, 70.0);
            self.block("hull_dark", Transform::from_xyz(0.0, 0.0, z - 238.0), Vec3::new(470.0, 330.0, 26.0));
            for side in [-1.0, 1.0] {
                match part % 3 {
                    0 => self.pipe(
                        "bone",
                        Vec3::new(side * 250.0, -15.0, z + 190.0),
                        Vec3::new(side * 250.0, -15.0, z - 190.0),
                        58.0,
                        12,
                    ),
                    1 => {
                        self.block("hull_dark", Transform::from_xyz(side * 290.0, 0.0, z), Vec3::new(160.0, 40.0, 60.0));
                        self.block("steel", Transform::from_xyz(side * 640.0, 0.0, z), Vec3::new(560.0, 10.0, 280.0));
                    }
                    _ => self.block("lit", Transform::from_xyz(side * 172.0, 0.0, z), Vec3::new(10.0, 130.0, 400.0)),
                }
                self.block("lamp", Transform::from_xyz(side * 40.0, 153.0, z), Vec3::new(9.0, 8.0, 440.0));
            }
            let hoop = Transform::from_xyz(0.0, 215.0, z - 120.0);
            self.block("trim", hoop * Transform::from_xyz(0.0, 52.0, 0.0), Vec3::new(140.0, 24.0, 26.0));
            for side in [-1.0, 1.0] {
                self.block("trim", hoop * Transform::from_xyz(side * 60.0, 0.0, 0.0), Vec3::new(20.0, 130.0, 26.0));
            }
        }
        for (up, wide) in [(230.0, 300.0), (330.0, 200.0), (410.0, 110.0)] {
            let place = Transform::from_xyz(0.0, up, 1_980.0);
            self.block("lit", place, Vec3::new(wide, 90.0, wide));
            self.block("bone", place * Transform::from_xyz(0.0, 50.0, 0.0), Vec3::new(wide + 24.0, 12.0, wide + 24.0));
        }
        self.block("lamp", Transform::from_xyz(0.0, 0.0, 2_190.0), Vec3::new(300.0, 18.0, 12.0));

        // Four webs hold it, round a core.
        for side in 0..4 {
            let turn = Quat::from_rotation_z(side as f32 * PI / 2.0);
            let place = Transform::from_rotation(turn) * Transform::from_xyz(260.0, 0.0, NECK - 190.0);
            self.block("bone", place, Vec3::new(50.0, 420.0, 420.0));
        }
        self.pipe("heat", Vec3::Z * (NECK + 40.0), Vec3::Z * (NECK - 400.0), 90.0, 12);
        self.hulk("hull", Transform::from_xyz(0.0, 0.0, HUB), Vec3::new(760.0, 640.0, 620.0), 190, 120.0);
        self.block("lamp", Transform::from_xyz(0.0, 0.0, HUB + 316.0), Vec3::new(700.0, 16.0, 8.0));

        let ring = Transform::from_xyz(0.0, 0.0, HUB);
        self.round("hull", ring, &[v(RIM - 90.0, 130.0), v(RIM + 90.0, 130.0)], 72, whole);
        self.round("hull_dark", ring, &[v(RIM + 90.0, 130.0), v(RIM + 90.0, -130.0)], 72, whole);
        self.round("hull", ring, &[v(RIM + 90.0, -130.0), v(RIM - 90.0, -130.0)], 72, whole);
        self.round("lit", ring, &[v(RIM - 90.0, -130.0), v(RIM - 90.0, 130.0)], 72, whole);
        self.round("lamp", ring, &[v(RIM - 30.0, 134.0), v(RIM + 10.0, 134.0)], 72, whole);
        for spoke in 0..6 {
            let turn = Quat::from_rotation_z(spoke as f32 / 6.0 * TAU);
            let at = |out: f32| turn * Vec3::X * out + Vec3::Z * HUB;
            self.pipe("hull_dark", at(300.0), at(RIM - 80.0), 34.0, 8);
            let place = Transform::from_translation(at(RIM)).with_rotation(turn);
            self.hulk("bone", place, Vec3::new(250.0, 190.0, 320.0), 24, 60.0);
        }
        // The other arms, on the far side.
        self.hulk("hull", Transform::from_xyz(0.0, 0.0, HUB - 1_500.0), Vec3::new(420.0, 300.0, 2_300.0), 160, 90.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Thing; 10] = [
        Thing::Wheel,
        Thing::Drum,
        Thing::Rig,
        Thing::Foundry,
        Thing::Anchor,
        Thing::Liner,
        Thing::Pyre,
        Thing::Fortress,
        Thing::Wrecks,
        Thing::Halyard,
    ];

    #[test]
    fn none_is_too_much_to_draw() {
        for thing in ALL {
            let corners: usize = thing.build().iter().map(|(_, mesh)| mesh.indices().unwrap().len()).sum();
            assert!((3_000..450_000).contains(&corners), "{thing:?} has {corners} corners");
        }
    }

    /// A face that looks inward would be left out, and there would be a hole in the hull.
    #[test]
    fn a_pipe_and_a_box_look_outward() {
        let mut works = Works::new(1);
        works.pipe("hull", Vec3::X * -50.0, Vec3::X * 50.0, 10.0, 8);
        works.block("hull", Transform::IDENTITY, Vec3::splat(40.0));
        let faces = &works.paints[0].1;
        for corners in faces.index.as_chunks::<3>().0 {
            let [a, b, c] = corners.map(|corner| faces.at[corner as usize]);
            let middle = (a + b + c) / 3.0;
            let out = if middle.yz().length() < 0.1 { middle } else { middle.with_x(0.0) };
            let normal = (b - a).cross(c - a);
            if normal.length() > 0.01 {
                assert!(normal.dot(out) > 0.0 || normal.dot(middle) > 0.0, "{a} {b} {c}");
                assert!(normal.dot(faces.normal[corners[0] as usize]) > 0.0);
            }
        }
    }
}
