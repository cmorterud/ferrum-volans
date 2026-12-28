//! A ship of great halls that burns from the stern to the bow. The simulation says how far the fire has got, and
//! everything here follows from that: which halls burn, where the wall of fire is, how thick the smoke hangs, and
//! where each of the things is that come down.
//!
//! The way through it is toward -z. All of its fire is one material and one shader, blaze.wesl. Each hall has paint and
//! light of its own, which is up to [`TONES`] and [`Mood`]. Who is still on board and what goes on outside is in
//! `aboard.rs`.

pub mod aboard;

use super::{Backdrop, Column, Picture, Scenery};
use crate::{
    fx::Dice,
    heavens::{self, Heavens, HeavensMaterial},
    shadows,
    surfaces::{Kind, Textures, lit, works},
};
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    light::{CascadeShadowConfigBuilder, EnvironmentMapLight, GeneratedEnvironmentMapLight, NotShadowCaster, NotShadowReceiver},
    mesh::{Indices, MeshTag, MeshVertexBufferLayoutRef, PrimitiveTopology},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError},
    shader::ShaderRef,
};
use std::f32::consts::{PI, TAU};

/// What fire and smoke are made of.
pub(super) const PICTURES: [Picture; 1] = [("blaze.jpg", Kind::Numbers)];

/// How bright the light from everywhere is outside.
const AROUND: f32 = 2_900.0;

/// High to the left, and a little astern: it comes in through what is missing of the roof.
pub fn sun() -> Vec3 {
    Vec3::new(-0.56, 0.74, 0.3).normalize()
}

/// Toward the planet. The great window shows its edge, and the rest of it is behind the wall that comes off.
fn planet() -> Vec3 {
    Vec3::new(0.84, -0.24, -0.5).normalize()
}

/// The ship, as the simulation has it. It is as wide and as high in all of its halls.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ship {
    /// Where each of its halls begins and ends, along z.
    pub halls: Vec<(f32, f32)>,
    /// From the middle to the side walls.
    pub wall: f32,
    pub roof: f32,
    /// The bottom of the well, and half the width of the way over it.
    pub well: f32,
    pub spine: f32,
    /// Where on z the middle of the last hall is, which the fire closes in on.
    pub middle: f32,
    /// What comes down in the end, by the names of the models.
    pub loose: Vec<&'static str>,
}

/// How the ship burns. The game says so in every frame.
#[derive(Resource, Clone, Debug, Default)]
pub struct Burning {
    /// How far gone each of the halls is, from 0 to 1.
    pub gone: [f32; 4],
    /// Where the wall of fire is, along z, and how strong it is.
    pub front: f32,
    pub wall: f32,
    /// How wide the ring is that the last hall's fire leaves free, and how strong that is.
    pub ring: f32,
    pub closes: f32,
    /// How near the wall of fire is to whoever watches, from 0 to 1: that much of the light is its light.
    pub glare: f32,
    /// How thick the smoke is where the camera is, from 0 to 1.
    pub smoke: f32,
    /// Where each of the loose things is now. Nothing is one that is no more.
    pub loose: Vec<Option<Transform>>,
    /// Seconds that all that goes on by itself has done so: the crew that runs, the lifts, the boats that leave.
    pub clock: f32,
    /// Seconds since the rival began to cut their way in through the first gate, for as long as that is to be seen.
    pub cuts_in: Option<f32>,
    /// How strongly it burns in the hole that this left, from 0 to 1.
    pub breach: f32,
    /// Seconds since they came into the last hall.
    pub last: f32,
    /// Seconds since the side of the last hall was torn off, once it has been.
    pub torn: Option<f32>,
    /// The ship from outside, once somebody looks at it from there.
    pub outside: Option<Outside>,
}

/// The ship as it breaks up. Nobody sees its halls from out there, but for the last, which is all glass.
#[derive(Clone, Copy, Debug, Default)]
pub struct Outside {
    /// How much of the hull burns, from 0 to 1.
    pub burns: f32,
    /// How far its stern, its middle and its bow have come from where they belong.
    pub parts: [Transform; 3],
}

/// How a hall is painted: its plates, its iron, its deck and its bands, each with how rough it is, and its lamps.
struct Tones {
    plates: Vec3,
    iron: Vec3,
    deck: (Vec3, f32),
    bands: (Vec3, f32),
    lamps: Vec3,
    /// What the rooms behind the walls look like with the light on.
    rooms: Vec3,
}

/// White and cold where people go aboard, rust and amber in the hold, gunmetal, copper and the light of the drive in the
/// engine hall, and ivory and brass in the last.
const TONES: [Tones; 4] = [
    Tones {
        plates: Vec3::new(0.76, 0.83, 0.88),
        iron: Vec3::new(0.075, 0.09, 0.108),
        deck: (Vec3::new(0.2, 0.218, 0.235), 0.42),
        bands: (Vec3::new(0.05, 0.19, 0.33), 0.45),
        lamps: Vec3::new(3.0, 3.9, 4.7),
        rooms: Vec3::new(0.62, 0.8, 0.94),
    },
    Tones {
        plates: Vec3::new(0.15, 0.125, 0.1),
        iron: Vec3::new(0.05, 0.046, 0.045),
        deck: (Vec3::new(0.08, 0.072, 0.064), 0.6),
        bands: (Vec3::new(0.5, 0.29, 0.045), 0.62),
        lamps: Vec3::new(5.0, 2.3, 0.55),
        rooms: Vec3::new(0.95, 0.5, 0.16),
    },
    Tones {
        plates: Vec3::new(0.14, 0.2, 0.21),
        iron: Vec3::new(0.04, 0.05, 0.055),
        deck: (Vec3::new(0.09, 0.105, 0.108), 0.46),
        bands: (Vec3::new(0.6, 0.235, 0.115), 0.4),
        lamps: Vec3::new(1.5, 4.0, 3.7),
        rooms: Vec3::new(0.3, 0.8, 0.74),
    },
    Tones {
        plates: Vec3::new(0.86, 0.78, 0.64),
        iron: Vec3::new(0.085, 0.082, 0.086),
        deck: (Vec3::new(0.045, 0.052, 0.056), 0.44),
        bands: (Vec3::new(0.66, 0.4, 0.13), 0.42),
        lamps: Vec3::new(4.2, 3.1, 1.8),
        rooms: Vec3::new(0.95, 0.72, 0.42),
    },
];

/// One of the names in the models. After an @ comes which of the first three halls it is for. The hull is painted like the
/// last one.
pub(super) fn paint(name: &str, t: &Textures) -> Option<StandardMaterial> {
    let (name, hall) = name.split_once('@').unwrap_or((name, ""));
    let tones = &TONES[hall.parse().unwrap_or(3)];
    Some(match name {
        "candle" => works(t, tones.plates, 0.7, 0.2),
        "candle_dark" => works(t, tones.iron, 0.66, 0.5),
        "candle_deck" => works(t, tones.deck.0, tones.deck.1, 0.5),
        "candle_trim" => works(t, tones.bands.0, tones.bands.1, 0.85),
        "candle_lit" => lit(tones.lamps),
        "candle_room" => lit(tones.rooms),
        "candle_hot" => lit(Vec3::new(4.6, 0.72, 0.06)),
        "candle_cut" => lit(Vec3::new(9.5, 6.2, 2.8)),
        "candle_core" => lit(Vec3::new(0.32, 3.3, 2.9)),
        "candle_suit" => works(t, Vec3::new(0.62, 0.5, 0.12), 0.8, 0.0),
        "candle_box_a" => works(t, Vec3::new(0.25, 0.07, 0.035), 0.74, 0.25),
        "candle_box_b" => works(t, Vec3::new(0.055, 0.125, 0.19), 0.74, 0.25),
        "candle_box_c" => works(t, Vec3::new(0.085, 0.145, 0.085), 0.74, 0.25),
        "candle_box_d" => works(t, Vec3::new(0.38, 0.34, 0.27), 0.74, 0.2),
        "warning" => lit(Vec3::new(7.0, 0.7, 0.1)),
        _ => return None,
    })
}

/// The light in a hall and its air, but for what the fire does to them.
#[derive(Clone, Copy, Debug)]
struct Mood {
    /// Which way its lamps shine, what color, and how bright.
    shines: Vec3,
    color: Vec3,
    lux: f32,
    haze: Vec3,
    /// How much there is of that, in a hall with no smoke.
    thick: f32,
    /// How bright the light from everywhere is.
    around: f32,
}

const MOODS: [Mood; 4] = [
    Mood {
        shines: Vec3::new(0.25, -0.9, -0.35),
        color: Vec3::new(0.8, 0.93, 1.0),
        lux: 5_200.0,
        haze: Vec3::new(0.04, 0.047, 0.054),
        thick: 0.0005,
        around: 3_600.0,
    },
    Mood {
        shines: Vec3::new(-0.2, -0.95, -0.2),
        color: Vec3::new(1.0, 0.6, 0.25),
        lux: 1_500.0,
        haze: Vec3::new(0.03, 0.0175, 0.009),
        thick: 0.0011,
        around: 1_700.0,
    },
    Mood {
        // Out of the well.
        shines: Vec3::new(0.1, 0.92, -0.35),
        color: Vec3::new(0.1, 1.0, 0.86),
        lux: 6_500.0,
        haze: Vec3::new(0.005, 0.034, 0.034),
        thick: 0.0011,
        around: 1_900.0,
    },
    Mood {
        shines: Vec3::new(0.45, -0.75, -0.5),
        color: Vec3::new(1.0, 0.84, 0.6),
        lux: 2_300.0,
        haze: Vec3::new(0.02, 0.018, 0.019),
        thick: 0.0004,
        around: 2_500.0,
    },
];

/// The last hall once it has no side any more: the light of the planet comes in, and there is no air for anything to
/// hang in.
const OPEN: Mood = Mood {
    shines: Vec3::new(-0.93, -0.2, 0.3),
    color: Vec3::new(0.66, 0.8, 1.0),
    lux: 7_500.0,
    haze: Vec3::new(0.012, 0.015, 0.02),
    thick: 0.00006,
    around: 2_900.0,
};

impl Mood {
    fn mix(self, other: Self, share: f32) -> Self {
        let mix = |a: f32, b: f32| a + (b - a) * share;
        Self {
            shines: self.shines.lerp(other.shines, share),
            color: self.color.lerp(other.color, share),
            lux: mix(self.lux, other.lux),
            haze: self.haze.lerp(other.haze, share),
            thick: mix(self.thick, other.thick),
            around: mix(self.around, other.around),
        }
    }

    /// What it is at a place along z. In a doorway it is some of both.
    fn at(z: f32, halls: &[(f32, f32)], open: f32) -> Self {
        let mut mood = MOODS[0];
        for (pair, next) in halls.windows(2).zip(&MOODS[1..]) {
            let door = (pair[0].1 + pair[1].0) / 2.0;
            mood = mood.mix(*next, ((door + 22.0 - z) / 44.0).clamp(0.0, 1.0));
        }
        mood.mix(OPEN, open * f32::from(u8::from(halls.last().is_some_and(|hall| z < hall.0 + 20.0))))
    }
}

/// Flames, smoke and embers. How strong a mesh of them is comes from its [`MeshTag`], from 0 to 1023, and what they
/// are from its corners.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct BlazeMaterial {
    #[uniform(0)]
    state: Vec4,
    /// Which way the air of the last hall goes, by how much it takes the flames with it, and how much of its side has been
    /// torn off, from 0 to 1.
    #[uniform(0)]
    air: Vec4,
    /// How far it has taken the embers.
    #[uniform(0)]
    drift: Vec4,
    #[texture(1)]
    #[sampler(2)]
    maps: Handle<Image>,
}

impl Material for BlazeMaterial {
    fn vertex_shader() -> ShaderRef {
        "embedded://mech_art/shaders/blaze.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/blaze.wesl".into()
    }
    /// It gives light, and hides some of what is behind it.
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Premultiplied
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

/// What a corner of a mesh of fire belongs to. blaze.wesl has the same numbers.
#[derive(Clone, Copy)]
enum What {
    /// A flame that is lit once its hall is so far gone.
    Spreads(f32),
    /// One that burns behind the wall of fire, and one that burns outside the ring.
    Behind,
    Outside,
    Vent,
    Wall,
    Sea,
    Smoke,
    Ember(f32),
    Jet,
}

impl What {
    fn number(self) -> f32 {
        match self {
            Self::Spreads(_) => 0.0,
            Self::Behind => 1.0,
            Self::Outside => 2.0,
            Self::Vent => 3.0,
            Self::Wall => 4.0,
            Self::Sea => 5.0,
            Self::Smoke => 6.0,
            Self::Ember(_) => 7.0,
            Self::Jet => 8.0,
        }
    }
}

/// Puts a mesh of fire together. All of them have the same kind of corners, and so one pipeline.
#[derive(Default)]
struct Flames {
    points: Vec<Vec3>,
    /// -1 to 1 across, and 0 to 1 up.
    corners: Vec<Vec2>,
    /// How far across and up those go, in metres.
    sizes: Vec<Vec2>,
    colors: Vec<Vec4>,
    index: Vec<u32>,
}

impl Flames {
    fn corner(&mut self, at: Vec3, corner: Vec2, size: Vec2, seed: f32, what: What) {
        let when = if let What::Spreads(when) | What::Ember(when) = what { when } else { 0.0 };
        self.points.push(at);
        self.corners.push(corner);
        self.sizes.push(size);
        self.colors.push(Vec4::new(seed, when, what.number(), 1.0));
    }

    /// A card that the shader turns to the camera. `size` is half its width, and its height.
    fn card(&mut self, foot: Vec3, size: Vec2, seed: f32, what: What) {
        let first = self.points.len() as u32;
        for corner in [Vec2::new(-1.0, 0.0), Vec2::new(1.0, 0.0), Vec2::new(1.0, 1.0), Vec2::new(-1.0, 1.0)] {
            self.corner(foot, corner, size, seed, what);
        }
        self.index.extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
    }

    /// A curtain that hangs over a line of points on the ground.
    fn curtain(&mut self, line: &[Vec3], high: f32, seed: f32) {
        let first = self.points.len() as u32;
        let long: f32 = line.windows(2).map(|pair| pair[0].distance(pair[1])).sum();
        let mut along = 0.0;
        for (step, at) in line.iter().enumerate() {
            along += if step > 0 { line[step - 1].distance(*at) } else { 0.0 };
            for up in [0.0, 1.0] {
                // What is across comes to `along` in metres.
                let corner = Vec2::new((along / long).max(1e-4), up);
                self.corner(*at + Vec3::Y * up * high, corner, Vec2::new(long, high), seed, What::Wall);
            }
            if step > 0 {
                let here = first + step as u32 * 2;
                self.index.extend([here - 2, here, here + 1, here - 2, here + 1, here - 1]);
            }
        }
    }

    /// Something flat that lies on its back or its face.
    fn sheet(&mut self, min: Vec2, max: Vec2, y: f32, what: What) {
        let first = self.points.len() as u32;
        for (x, z) in [(min.x, min.y), (max.x, min.y), (max.x, max.y), (min.x, max.y)] {
            self.corner(Vec3::new(x, y, z), Vec2::ZERO, Vec2::ONE, 0.0, what);
        }
        self.index.extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
    }

    fn mesh(self) -> Mesh {
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![Vec3::Y; self.points.len()])
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.points)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.corners)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, self.sizes)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
            .with_inserted_indices(Indices::U32(self.index))
    }
}

/// Fire that streams out of the middle to three sides, for another place: from so far off to so far off, and from this
/// high to that. The first of the three is half way between +z and the next to its right.
pub(super) fn jets(along: [f32; 2], high: [f32; 2], thick: f32) -> Mesh {
    let mut flames = Flames::default();
    let [from, to] = along;
    let [low, top] = high;
    for third in 0..3 {
        let turn = Quat::from_rotation_y(-(third as f32 + 0.5) * TAU / 3.0);
        let mut sheet = |side: [Vec3; 2], seed: f32| {
            let first = flames.points.len() as u32;
            let size = Vec2::new(side[0].distance(side[1]) / 2.0, to - from);
            for (corner, edge, out) in [(-1.0, side[0], from), (1.0, side[1], from), (1.0, side[1], to), (-1.0, side[0], to)] {
                let corner = Vec2::new(corner, if out > from { 1.0 } else { 0.0 });
                flames.corner(turn * (edge + Vec3::Z * out), corner, size, seed + third as f32 * 0.31, What::Jet);
            }
            flames.index.extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
        };
        // Upright ones, and level ones that show how high it is to whoever looks down or up at it.
        for (index, side) in [-0.8, 0.0, 0.8].into_iter().enumerate() {
            let x = side * thick;
            sheet([Vec3::new(x, low, 0.0), Vec3::new(x, top, 0.0)], index as f32 * 0.37);
        }
        for y in [low + 0.5, (low + top) / 2.0] {
            sheet([Vec3::new(-thick, y, 0.0), Vec3::new(thick, y, 0.0)], y * 0.13);
        }
    }
    flames.mesh()
}

/// What those are made of.
pub(super) fn blaze(maps: Handle<Image>) -> BlazeMaterial {
    BlazeMaterial { state: Vec4::new(0.0, 900.0, 0.0, 1.0), air: Vec4::ZERO, drift: Vec4::ZERO, maps }
}

/// What a mesh of fire goes by.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub(crate) enum Fire {
    /// All that burns in a hall, and the smoke under its roof.
    Hall(usize),
    Smoke(usize),
    /// The wall of fire, which moves, and what burns behind it.
    Front,
    Behind(usize),
    /// The hole in the first gate.
    Breach,
    /// The ring in the last hall, and what burns outside of it.
    Ring,
    Outside,
    /// What burns on a part of the hull, for who looks at it from outside.
    Hull(usize),
    /// What is always there: the bottom of the well, and embers.
    Sea,
    Embers,
}

/// One of the things that come down, by its place in the list.
#[derive(Component)]
pub(crate) struct Loose(usize);

/// What of the ship is seen from inside.
#[derive(Component)]
pub(crate) struct Inside;

/// What is seen from outside: which part of the hull it goes with, and where it stands in the ship.
#[derive(Component)]
pub(crate) struct Hull(usize, Vec3);

/// The light of the fire astern.
#[derive(Component)]
pub(crate) struct Glare;

#[derive(Resource)]
struct Alight {
    paint: Handle<BlazeMaterial>,
    halls: Vec<(f32, f32)>,
}

pub(crate) fn materials(app: &mut App) {
    app.add_plugins(MaterialPlugin::<BlazeMaterial>::default()).init_resource::<Burning>().add_systems(
        Update,
        (burn, come_down, step_outside, shine, aboard::go_on, aboard::cut_in, aboard::tear).run_if(resource_exists::<Alight>),
    );
}

pub(super) fn raise(scenery: &mut Scenery, commands: &mut Commands, parent: Entity, arena: &super::Arena) -> Backdrop {
    let sky = scenery.heavens.add(HeavensMaterial {
        sky: Heavens {
            // There is no air outside to be lit.
            sun: sun().extend(2.0),
            giant: planet().extend(0.64),
            axis: Vec3::new(0.42, 0.86, 0.2).normalize().extend(0.35),
        },
        stars: scenery.sky.stars(),
        giant: scenery.workshop.models.textures.giant.clone(),
        rings: scenery.workshop.models.textures.rings.clone(),
    });
    heavens::spawn(commands, parent, &mut scenery.workshop.meshes, sky);
    lights(commands, parent);
    let Some(ship) = &arena.ship else {
        warn!("nobody said how large the ship is");
        return backdrop(scenery);
    };

    let names = ["hall_boats", "hall_hold", "hall_well", "hall_window"];
    for (hall, (name, (from, to))) in names.into_iter().zip(&ship.halls).enumerate() {
        let at = Vec3::Z * (from + to) / 2.0;
        put(scenery, commands, parent, name, Transform::from_translation(at), |piece| {
            // The last one can be looked into from everywhere.
            if hall < 3 {
                piece.insert(Inside)
            } else {
                piece.insert(Hull(2, at))
            };
        });
    }
    for (hall, pair) in ship.halls.windows(2).enumerate() {
        // Each of its sides is painted like the hall that it is seen from.
        for (hall, turn) in [(hall, PI), (hall + 1, 0.0)] {
            let at = Transform::from_xyz(0.0, 0.0, (pair[0].1 + pair[1].0) / 2.0).with_rotation(Quat::from_rotation_y(turn));
            put(scenery, commands, parent, &format!("bulkhead_{hall}"), at, |piece| {
                piece.insert(Inside);
            });
        }
    }
    for (part, name) in ["hull_stern", "hull_mid", "hull_bow"].into_iter().enumerate() {
        put(scenery, commands, parent, name, Transform::default(), |piece| {
            piece.insert((Hull(part, Vec3::ZERO), Visibility::Hidden));
        });
    }
    for (index, name) in ship.loose.iter().enumerate() {
        put(scenery, commands, parent, name, Transform::default(), |piece| {
            piece.insert((Loose(index), Visibility::Hidden));
        });
    }
    aboard::board(scenery, commands, parent, ship);
    fires(scenery, commands, parent, ship, &arena.vents);
    backdrop(scenery)
}

fn backdrop(scenery: &mut Scenery) -> Backdrop {
    let probe = heavens::probe(|way| {
        let toward = |to: Vec3, wide: f32| ((way.dot(to.normalize()) - wide) / (1.0 - wide)).clamp(0.0, 1.0);
        // Fire along the foot of everything and most of it astern, smoke that it lights overhead, and the cold sky
        // through the holes in the roof.
        let low = 1.0 - (way.y.abs() * 1.6).min(1.0);
        let fire = Vec3::new(0.92, 0.3, 0.075) * (0.07 * low + 0.4 * toward(Vec3::new(0.0, 0.1, 1.0), 0.1).powi(2));
        let deck = Vec3::new(0.085, 0.072, 0.066) * (-way.y).max(0.0);
        let above = Vec3::new(0.075, 0.088, 0.125) * way.y.max(0.0);
        let window = Vec3::new(0.3, 0.42, 0.62) * toward(planet(), 0.6);
        let sun = Vec3::new(1.0, 0.92, 0.82) * toward(sun(), 0.9);
        Vec3::new(0.052, 0.057, 0.066) + fire + deck + above + window + sun
    });
    Backdrop {
        stars: None,
        light: GeneratedEnvironmentMapLight { environment_map: scenery.images.add(probe), intensity: AROUND, ..default() },
        haze: Some(haze(MOODS[0], 0.4, 0.0)),
    }
}

/// The air of a hall with so much smoke in it, and how much of that the wall of fire lights.
fn haze(mood: Mood, smoke: f32, glare: f32) -> DistanceFog {
    let color = mood.haze.lerp(Vec3::new(0.3, 0.085, 0.018), glare * 0.75);
    DistanceFog {
        color: Color::linear_rgb(color.x, color.y, color.z),
        directional_light_color: Color::linear_rgb(0.2, 0.075, 0.022),
        directional_light_exponent: 9.0,
        falloff: FogFalloff::Exponential { density: mood.thick + 0.0019 * smoke },
    }
}

fn lights(commands: &mut Commands, parent: Entity) {
    commands.spawn((
        DirectionalLight { color: Color::srgb(1.0, 0.93, 0.84), illuminance: 12_500.0, shadow_maps_enabled: true, ..default() },
        CascadeShadowConfigBuilder { num_cascades: 4, first_cascade_far_bound: 45.0, maximum_distance: 900.0, ..default() }
            .build(),
        shadows::layers(),
        Transform::default().looking_to(-sun(), Vec3::Y),
        ChildOf(parent),
    ));
    commands.spawn((
        Glare,
        DirectionalLight { color: Color::linear_rgb(1.0, 0.36, 0.09), illuminance: 4_000.0, ..default() },
        Transform::default().looking_to(Vec3::new(-0.22, 0.12, -1.0), Vec3::Y),
        ChildOf(parent),
    ));
}

/// Puts up one of the models. `with` adds to each of its pieces.
fn put(
    scenery: &mut Scenery,
    commands: &mut Commands,
    parent: Entity,
    name: &str,
    at: Transform,
    with: impl Fn(&mut EntityCommands),
) {
    let Some(pieces) = scenery.workshop.pieces(name) else {
        warn!("there is no model of {name}. art/blender/candlemas.py makes them.");
        return;
    };
    for (mesh, slot) in pieces {
        let paint = scenery.workshop.paint(&slot);
        let mut piece = commands.spawn((Mesh3d(mesh), MeshMaterial3d(paint), at, ChildOf(parent)));
        if matches!(
            slot.split('@').next(),
            Some("decal" | "recess" | "warning" | "candle_lit" | "candle_hot" | "candle_cut" | "candle_core" | "candle_room")
        ) {
            piece.insert(NotShadowCaster);
        }
        with(&mut piece);
    }
}

// Fire -------------------------------------------------------------------------------------------

fn fires(scenery: &mut Scenery, commands: &mut Commands, parent: Entity, ship: &Ship, vents: &[super::Vent]) {
    let maps = scenery.workshop.models.textures.own("blaze.jpg");
    let paint = scenery.blaze.add(BlazeMaterial { state: Vec4::new(0.0, 900.0, ship.middle, 1.0), ..blaze(maps) });
    let mut fire = |what: Fire, flames: Flames| {
        commands.spawn((
            what,
            Mesh3d(scenery.workshop.meshes.add(flames.mesh())),
            MeshMaterial3d(paint.clone()),
            MeshTag::new(0),
            // Where they are is up to the shader.
            NoFrustumCulling,
            NotShadowCaster,
            NotShadowReceiver,
            Transform::default(),
            Visibility::Hidden,
            ChildOf(parent),
        ));
    };
    let mut dice = Dice(41);
    for (hall, &(from, to)) in ship.halls.iter().enumerate() {
        fire(Fire::Hall(hall), spreading(ship, hall, &mut dice));
        if hall < 3 {
            let mut smoke = Flames::default();
            // Under the lamps' chains, and over whoever flies.
            smoke.sheet(Vec2::new(-ship.wall, to), Vec2::new(ship.wall, from), ship.roof - 7.0, What::Smoke);
            fire(Fire::Smoke(hall), smoke);
            let mut behind = Flames::default();
            strew(&mut behind, 34, &mut dice, What::Behind, |dice| {
                let side = ship.wall - 8.0;
                Vec3::new(dice.spread(side), 0.0, dice.range(to + 4.0, from - 4.0))
            });
            fire(Fire::Behind(hall), behind);
        }
    }
    let mut breach = Flames::default();
    let gate = (ship.halls[0].1 + ship.halls[1].0) / 2.0;
    for (index, x) in [-9.0, -4.0, 0.5, 5.0, 9.5].into_iter().enumerate() {
        let foot = Vec3::new(x, 0.0, gate - 2.0 * (index % 2) as f32);
        breach.card(foot, Vec2::new(6.5, 25.0 + 4.0 * dice.unit()), dice.unit(), What::Spreads(-1.0));
    }
    fire(Fire::Breach, breach);
    let mut front = Flames::default();
    // Three curtains, one behind the other, that don't hang straight.
    for (layer, (back, high)) in [(0.0, 62.0), (15.0, 105.0), (38.0, 150.0)].into_iter().enumerate() {
        let line: Vec<Vec3> = (0..=30)
            .map(|step| {
                let x = (step as f32 / 30.0 * 2.0 - 1.0) * ship.wall;
                let wave = (x * 0.041 + layer as f32 * 2.1).sin() * 6.0 + (x * 0.017 + layer as f32).sin() * 7.0;
                Vec3::new(x, 0.0, back + 10.0 + wave)
            })
            .collect();
        front.curtain(&line, high, 0.37 * layer as f32);
    }
    fire(Fire::Front, front);
    let mut ring = Flames::default();
    for (layer, (out, high)) in [(1.02, 40.0), (1.2, 82.0)].into_iter().enumerate() {
        // The other way round, or their tongues would go in step.
        let turn = if layer == 0 { 1.0 } else { -1.0 };
        let line: Vec<Vec3> = (0..=72)
            .map(|step| {
                let angle = step as f32 / 72.0 * TAU * turn;
                let wave = 1.0 + 0.025 * (angle * 7.0 + layer as f32).sin();
                Vec3::new(angle.cos(), 0.0, angle.sin()) * 100.0 * out * wave
            })
            .collect();
        ring.curtain(&line, high, 0.29 + 0.41 * layer as f32);
    }
    fire(Fire::Ring, ring);
    let &(from, to) = ship.halls.last().expect("it has halls");
    let mut outside = Flames::default();
    strew(&mut outside, 46, &mut dice, What::Outside, |dice| {
        Vec3::new(dice.spread(ship.wall - 6.0), 0.0, dice.range(to + 6.0, from - 6.0))
    });
    fire(Fire::Outside, outside);
    if let Some(&(from, to)) = ship.halls.get(2) {
        let mut sea = Flames::default();
        for side in [-1.0, 1.0] {
            let (a, b) = (side * ship.spine, side * ship.wall);
            sea.sheet(Vec2::new(a.min(b), to), Vec2::new(a.max(b), from), ship.well + 1.0, What::Sea);
        }
        fire(Fire::Sea, sea);
    }
    for (part, (from, to)) in HULL.into_iter().enumerate() {
        fire(Fire::Hull(part), aflame(from, to, &mut dice));
    }
    let mut embers = Flames::default();
    for _ in 0..700 {
        let at = Vec3::new(dice.spread(0.5), dice.spread(0.5), dice.spread(0.5));
        let small = dice.unit().powi(3);
        embers.card(at, Vec2::new(0.1 + 0.16 * small, 0.7 + 1.5 * small), dice.unit(), What::Ember(dice.unit()));
    }
    fire(Fire::Embers, embers);
    for (index, vent) in vents.iter().enumerate() {
        let mut blast = Flames::default();
        blast.card(Vec3::ZERO, Vec2::new(vent.radius * 1.12, vent.height * 1.1), index as f32 * 0.17, What::Vent);
        commands.spawn((
            Column { vent: index, force: 0.0 },
            Mesh3d(scenery.workshop.meshes.add(blast.mesh())),
            MeshMaterial3d(paint.clone()),
            MeshTag::new(0),
            NoFrustumCulling,
            NotShadowCaster,
            NotShadowReceiver,
            Transform::from_translation(vent.at),
            Visibility::Hidden,
            ChildOf(parent),
        ));
    }
    commands.insert_resource(Alight { paint, halls: ship.halls.clone() });
}

/// Flames of every size at places that `at` picks.
fn strew(flames: &mut Flames, count: usize, dice: &mut Dice, what: What, at: impl Fn(&mut Dice) -> Vec3) {
    for _ in 0..count {
        let wide = 5.0 + 11.0 * dice.unit().powi(2);
        let (foot, seed) = (at(dice), dice.unit());
        flames.card(foot, Vec2::new(wide, wide * dice.range(1.9, 3.1)), seed, what);
    }
}

/// What burns in a hall while they fight in it: little at first, and more and more. None of it is where it would
/// seem to hurt and doesn't, so it keeps to the walls, the tops of things and the roof.
fn spreading(ship: &Ship, hall: usize, dice: &mut Dice) -> Flames {
    let (from, to) = ship.halls[hall];
    let mut flames = Flames::default();
    // The last one is open at the sides, and its ring does the rest.
    let count = [34, 38, 34, 18][hall];
    for index in 0..count {
        let share = (index as f32 + dice.unit()) / count as f32;
        // Not in order, or the fire would run along the wall like a fuse.
        let when = (0.06 + 0.8 * ((index * 7 % count) as f32 / count as f32)) * (0.35 + 0.65 * dice.unit()) - 0.12;
        let side = if index % 2 == 0 { 1.0 } else { -1.0 };
        let z = from + (to - from) * share;
        let wide = dice.range(3.0, 8.5);
        let foot = if index % 5 == 4 && hall < 3 {
            // Out of a gallery, or from behind a plate high on the wall.
            [59.0, 92.0][index % 2]
        } else if hall == 2 {
            ship.well
        } else {
            0.0
        };
        let high = if foot < 0.0 { 75.0 } else { wide * dice.range(2.0, 3.2) };
        let (x, wide) = (side * (ship.wall - 1.5), if foot < 0.0 { wide * 2.4 } else { wide });
        flames.card(Vec3::new(x, foot, z), Vec2::new(wide, high), dice.unit(), What::Spreads(when));
    }
    if hall < 3 {
        // Between the arches, where the roof has gone.
        for _ in 0..12 {
            let at = Vec3::new(dice.spread(ship.wall - 30.0), ship.roof - 8.0, dice.range(to + 12.0, from - 12.0));
            let wide = dice.range(9.0, 17.0);
            flames.card(at, Vec2::new(wide, wide * 1.9), dice.unit(), What::Spreads(dice.range(0.15, 0.9)));
        }
    }
    flames
}

/// Where the parts of the hull begin and end, along z. art/blender/candlemas.py has the same numbers.
const HULL: [(f32, f32); 3] = [(1_420.0, 430.0), (430.0, -390.0), (-390.0, -1_300.0)];

/// What burns on the back and the flanks of the hull: the more of it, the further the ship is gone.
fn aflame(from: f32, to: f32, dice: &mut Dice) -> Flames {
    let mut flames = Flames::default();
    // Nothing but a prow is left of it ahead of the last hall, which burns by itself.
    let (count, bow) = if to < -1_000.0 { (22, true) } else { (74, false) };
    for index in 0..count {
        let share = (index as f32 + dice.unit()) / count as f32;
        let side = if index % 2 == 0 { 1.0 } else { -1.0 };
        let (x, y) = match index % 3 {
            _ if bow => (side * 236.0, dice.range(-40.0, 4.0)),
            0 => (side * dice.range(20.0, 130.0), 196.0),
            1 => (side * 236.0, dice.range(60.0, 110.0)),
            _ => (side * 252.0, dice.range(-40.0, 30.0)),
        };
        let z = if bow { from + (-840.0 - from) * share } else { from + (to - from) * share };
        let wide = dice.range(18.0, 56.0);
        // Astern it began.
        let when = (0.55 * share + 0.4 * dice.unit()).min(0.86);
        flames.card(Vec3::new(x, y, z), Vec2::new(wide, wide * dice.range(2.0, 3.4)), dice.unit(), What::Spreads(when));
    }
    flames
}

// As it burns --------------------------------------------------------------------------------------

/// How fast the air of the last hall leaves it at first, in m/s, and for how many seconds it does.
const RUSH: f32 = 75.0;
const RUSHES: f32 = 11.0;

/// How much of its air is on its way out, so many seconds after its side came off.
fn rushes(torn: Option<f32>) -> f32 {
    torn.map_or(0.0, |since| (since / 0.6).min(1.0) * (1.0 - since / RUSHES).max(0.0).sqrt())
}

fn burn(
    time: Res<Time>,
    burning: Res<Burning>,
    alight: Res<Alight>,
    mut paints: ResMut<Assets<BlazeMaterial>>,
    mut fires: Query<(&Fire, &mut Transform, &mut MeshTag, &mut Visibility)>,
) {
    if let Some(mut paint) = paints.get_mut(&alight.paint) {
        paint.state.x = burning.front;
        // From outside all of it has to be in the last hall.
        paint.state.y = burning.ring.min(if burning.outside.is_some() { 165.0 } else { f32::MAX });
        let rush = rushes(burning.torn);
        let open = burning.torn.map_or(0.0, |since| (since / 2.0).min(1.0));
        // Something always goes out through it. Nothing burns that way for long, but the ship has more air than this hall.
        paint.air = (Vec3::new(1.0, 0.12, 0.1) * (0.75 * rush + 0.16 * open)).extend(open);
        paint.drift += (Vec3::new(1.0, 0.05, 0.08) * RUSH * (rush + 0.12 * open) * time.delta_secs()).extend(0.0);
    }
    let state = paints.get(&alight.paint).map_or(Vec4::ZERO, |paint| paint.state);
    for (fire, mut place, mut tag, mut visibility) in &mut fires {
        let strong = match *fire {
            Fire::Hull(part) => {
                let Some(outside) = &burning.outside else {
                    visibility.set_if_neq(Visibility::Hidden);
                    continue;
                };
                *place = outside.parts[part];
                outside.burns
            }
            _ if burning.outside.is_some() && !matches!(*fire, Fire::Hall(3) | Fire::Ring | Fire::Outside) => 0.0,
            Fire::Hall(hall) => burning.gone[hall],
            // Where people went aboard there is still air to breathe.
            Fire::Smoke(hall) => [0.12, 0.3, 0.22][hall] + [0.6, 0.65, 0.6][hall] * burning.gone[hall],
            Fire::Front => {
                place.translation.z = burning.front;
                burning.wall
            }
            Fire::Behind(hall) => burning.wall * f32::from(u8::from(burning.gone[hall] >= 1.0)),
            Fire::Breach => burning.breach,
            Fire::Ring => {
                place.translation.z = state.z;
                place.scale = Vec3::new(state.y / 100.0, 1.0, state.y / 100.0);
                burning.closes
            }
            Fire::Outside => burning.closes,
            Fire::Sea => 1.0,
            Fire::Embers => 0.45 + 0.55 * burning.gone.iter().fold(burning.glare, |most, gone| most.max(gone % 1.0)),
        };
        tag.set_if_neq(MeshTag::new((strong.clamp(0.0, 1.0) * 1023.0) as u32));
        visibility.set_if_neq(if strong > 0.004 { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// Moves what comes down.
fn come_down(burning: Res<Burning>, mut pieces: Query<(&Loose, &mut Transform, &mut Visibility)>) {
    for (piece, mut place, mut visibility) in &mut pieces {
        let now = burning.loose.get(piece.0).copied().flatten().filter(|_| burning.outside.is_none());
        visibility.set_if_neq(if now.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        if let Some(now) = now {
            place.set_if_neq(now);
        }
    }
}

type Parts<'a> = (Option<&'a Hull>, &'a mut Transform, &'a mut Visibility);

/// Puts away the halls for as long as somebody looks at the ship from outside, and puts up its hull.
fn step_outside(burning: Res<Burning>, mut pieces: Query<Parts, Or<(With<Inside>, With<Hull>)>>) {
    for (hull, mut place, mut visibility) in &mut pieces {
        // The last hall is there either way, and has a place of its own.
        let shown = match (hull, &burning.outside) {
            (None, outside) => outside.is_none(),
            (Some(Hull(_, home)), None) => {
                place.set_if_neq(Transform::from_translation(*home));
                *home != Vec3::ZERO
            }
            (Some(Hull(part, home)), Some(outside)) => {
                place.set_if_neq(outside.parts[*part] * Transform::from_translation(*home));
                true
            }
        };
        visibility.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
    }
}

type Air<'a> = (&'a GlobalTransform, &'a mut DistanceFog, Option<&'a mut EnvironmentMapLight>);

/// The light of the hall and of the wall of fire, and the smoke.
fn shine(
    time: Res<Time>,
    burning: Res<Burning>,
    alight: Res<Alight>,
    mut glare: Query<(&mut DirectionalLight, &mut Transform), With<Glare>>,
    mut views: Query<Air, crate::voyage::Main>,
) {
    if glare.is_empty() {
        return;
    }
    let open = burning.torn.map_or(0.0, |since| ((since - 0.5) / 3.0).clamp(0.0, 1.0));
    let z = views.iter().next().map_or(0.0, |(eye, ..)| eye.translation().z);
    let mood = Mood::at(z, &alight.halls, open);
    let t = time.elapsed_secs();
    let flicker = 1.0 + 0.09 * (t * 11.0).sin() * (t * 4.3).sin() + 0.05 * (t * 23.0 + 1.0).sin();
    for (mut light, mut place) in &mut glare {
        let inside = f32::from(u8::from(burning.outside.is_none()));
        // One light is all that there is for both, so the nearer the fire is, the more of it is the fire's.
        let fire = (600.0 * (1.0 - open) + 11_500.0 * burning.glare * burning.glare) * flicker;
        let share = (fire / (fire + mood.lux)).clamp(0.0, 1.0);
        let color = mood.color.lerp(Vec3::new(1.0, 0.36, 0.09), share);
        light.color = Color::linear_rgb(color.x, color.y, color.z);
        light.illuminance = (fire * share + mood.lux * (1.0 - share)) * inside;
        *place = Transform::default().looking_to(mood.shines.lerp(Vec3::new(-0.22, 0.12, -1.0), share), Vec3::Y);
    }
    for (_, mut fog, around) in &mut views {
        // There is no smoke outside. The end of the ship is seen from more than a mile off.
        *fog = if burning.outside.is_some() {
            DistanceFog { falloff: FogFalloff::Exponential { density: 0.0 }, ..haze(mood, 0.0, 0.0) }
        } else {
            haze(mood, burning.smoke * (1.0 - open), burning.glare * (1.0 - open))
        };
        if let Some(mut around) = around {
            around.intensity = if burning.outside.is_some() { AROUND } else { mood.around };
        }
    }
}

/// How a girder hangs before it falls: it lies across the ship or along it.
pub fn lies(across: bool) -> Quat {
    Quat::from_rotation_y(if across { 0.0 } else { PI / 2.0 })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ship() -> Ship {
        let halls = vec![(860.0, 460.0), (440.0, 40.0), (20.0, -380.0), (-400.0, -840.0)];
        Ship { halls, wall: 180.0, roof: 150.0, well: -60.0, spine: 30.0, middle: -620.0, loose: Vec::new() }
    }

    #[test]
    fn what_spreads_keeps_out_of_the_way() {
        for hall in 0..4 {
            let flames = spreading(&ship(), hall, &mut Dice(5));
            assert!(flames.points.iter().all(|at| at.x.abs() > 170.0 || at.y > 120.0), "hall {hall}");
        }
    }

    #[test]
    fn the_shader_has_the_same_numbers() {
        let shader = include_str!("../../assets/shaders/blaze.wesl");
        let all = [
            ("SPREADS", What::Spreads(0.0)),
            ("BEHIND", What::Behind),
            ("OUTSIDE", What::Outside),
            ("VENT", What::Vent),
            ("WALL", What::Wall),
            ("SEA", What::Sea),
            ("SMOKE", What::Smoke),
            ("EMBER", What::Ember(0.0)),
        ];
        for (name, what) in all {
            assert!(shader.contains(&format!("const {name} = {:.1};", what.number())), "{name}");
        }
    }
}
