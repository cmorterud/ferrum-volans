//! Places to fight in that are only ideas so far, put together for a picture each. None of this is
//! in the game, and nothing in it is made to be fast.
//!
//!     drum     inside a colony shaped like a drum, over a city, with a hole torn in the far side
//!     tether   a flooded plain at sunset, round the foot of a cable that goes up to orbit
//!     forge    a foundry that hangs so near a star that it needs no other fire
//!     cloud    a refinery on stilts over the storms of a giant planet, with nothing below

use crate::show::Scene;
use bevy::{
    camera::visibility::NoFrustumCulling,
    light::{CascadeShadowConfigBuilder, GeneratedEnvironmentMapLight, NotShadowCaster, NotShadowReceiver},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};
use mech_art::{
    fx::Dice,
    heavens,
    places::{Backdrop, Scenery},
};
use std::f32::consts::PI;

pub fn known(name: &str) -> bool {
    ["drum", "tether", "forge", "cloud"].contains(&name)
}

/// Matches `Idea` in ideas.wesl.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct IdeaMaterial {
    /// Toward the sun, and which thing to draw.
    #[uniform(0)]
    idea: Vec4,
    #[texture(1, dimension = "cube")]
    #[sampler(2)]
    stars: Handle<Image>,
}

impl Material for IdeaMaterial {
    fn fragment_shader() -> ShaderRef {
        "ideas.wesl".into()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}

/// What the mech does there, where it does it, and where the other one is.
pub fn act(name: &str) -> (Scene, Vec3, Vec3) {
    match name {
        "drum" => (Scene::Barrage, Vec3::new(0.0, 262.0, 40.0), Vec3::new(40.0, 290.0, -330.0)),
        "tether" => (Scene::Boost, Vec3::new(0.0, -20.0, 60.0), Vec3::new(46.0, 14.0, -120.0)),
        "forge" => (Scene::Barrage, Vec3::new(0.0, -10.0, 60.0), Vec3::new(-30.0, 40.0, -260.0)),
        "cloud" => (Scene::Boost, Vec3::new(0.0, 16.0, 40.0), Vec3::new(70.0, 66.0, -190.0)),
        "shipfall-through" => (Scene::Boost, Vec3::new(-150.0, -6.0, 0.0), Vec3::new(60.0, 30.0, 8.0)),
        "shipfall-over" => (Scene::Barrage, Vec3::new(210.0, 120.0, 200.0), Vec3::new(120.0, 140.0, -200.0)),
        "frozen-sea" => (Scene::Boost, Vec3::new(20.0, 0.0, 330.0), Vec3::new(-20.0, 24.0, 40.0)),
        "frozen-sea-wave" => (Scene::Stand, Vec3::new(-205.0, 0.0, 215.0), Vec3::new(-150.0, 9.0, 150.0)),
        "frozen-sea-behind" => (Scene::Stand, Vec3::new(0.0, 0.0, -300.0), Vec3::new(40.0, 24.0, 60.0)),
        "shipfall-start" => (Scene::Stand, Vec3::new(0.0, 0.0, 440.0), Vec3::new(0.0, 30.0, 60.0)),
        "glacier-start" => (Scene::Stand, Vec3::new(0.0, 0.0, 440.0), Vec3::new(10.0, 24.0, 40.0)),
        "glacier-edge" => (Scene::Boost, Vec3::new(170.0, 6.0, 60.0), Vec3::new(300.0, 40.0, -170.0)),
        "glacier-below" => (Scene::Boost, Vec3::new(330.0, -52.0, -55.0), Vec3::new(120.0, -40.0, -20.0)),
        "glacier-over" => (Scene::Barrage, Vec3::new(-20.0, 90.0, 330.0), Vec3::new(40.0, 60.0, 40.0)),
        _ => (Scene::Barrage, Vec3::new(0.0, 0.0, 330.0), Vec3::new(40.0, 46.0, 10.0)),
    }
}

/// From behind the mech, as in the game: where the camera is, what it looks at, and its lens.
pub fn view(name: &str, at: Vec3) -> (Vec3, Vec3, f32) {
    match name {
        "drum" => (at + Vec3::new(13.0, 13.0, 37.0), at + Vec3::new(9.0, 27.0, -60.0), 72.0),
        "tether" => (at + Vec3::new(-15.0, 9.0, 36.0), at + Vec3::new(8.0, 20.0, -60.0), 62.0),
        "forge" => (at + Vec3::new(14.0, 9.0, 36.0), at + Vec3::new(0.0, 20.0, -60.0), 64.0),
        "cloud" => (at + Vec3::new(-14.0, 14.0, 36.0), at + Vec3::new(9.0, 8.0, -60.0), 66.0),
        "shipfall-through" => (at + Vec3::new(-36.0, 8.0, 5.0), at + Vec3::new(60.0, 12.0, 0.0), 66.0),
        "shipfall-over" => (at + Vec3::new(14.0, 12.0, 36.0), at + Vec3::new(-6.0, 4.0, -60.0), 66.0),
        "frozen-sea" => (at + Vec3::new(13.0, 9.0, 40.0), at + Vec3::new(4.0, 24.0, -60.0), 66.0),
        "frozen-sea-wave" => (at + Vec3::new(38.0, 11.0, 42.0), at + Vec3::new(-6.0, 26.0, -50.0), 66.0),
        "frozen-sea-behind" => (at + Vec3::new(-14.0, 14.0, -40.0), at + Vec3::new(6.0, 24.0, 60.0), 70.0),
        "shipfall-start" => (at + Vec3::new(9.0, 17.0, 36.0), at + Vec3::new(2.0, 24.0, -60.0), 66.0),
        "glacier-start" => (at + Vec3::new(9.0, 17.0, 36.0), at + Vec3::new(2.0, 24.0, -60.0), 66.0),
        "glacier-edge" => (at + Vec3::new(-24.0, 22.0, 34.0), at + Vec3::new(40.0, -14.0, -60.0), 66.0),
        "glacier-below" => (at + Vec3::new(36.0, 12.0, 8.0), at + Vec3::new(-60.0, 16.0, 14.0), 66.0),
        "glacier-over" => (at + Vec3::new(-120.0, 50.0, 170.0), at + Vec3::new(30.0, -80.0, -260.0), 60.0),
        _ => (at + Vec3::new(14.0, 10.0, 36.0), at + Vec3::new(5.0, 18.0, -60.0), 62.0),
    }
}

/// Puts one together and says which way its sun is.
pub fn raise(name: &str, scenery: &mut Scenery, skies: &mut Assets<IdeaMaterial>, commands: &mut Commands, root: Entity) -> Vec3 {
    let mut set = Set { scenery, commands, root, dice: Dice(9) };
    match name {
        "drum" => set.drum(skies),
        "tether" => set.tether(skies),
        "forge" => set.forge(skies),
        _ => set.cloud(skies),
    }
}

struct Set<'a, 'b, 'w, 's> {
    scenery: &'a mut Scenery<'b>,
    commands: &'a mut Commands<'w, 's>,
    root: Entity,
    dice: Dice,
}

/// How a place is lit: from where, how, and what the air does.
struct Light {
    sun: Vec3,
    color: Color,
    lux: f32,
    /// A weak light from the other side.
    fill: (Vec3, Color, f32),
    haze: Option<DistanceFog>,
}

impl Set<'_, '_, '_, '_> {
    fn sky(&mut self, skies: &mut Assets<IdeaMaterial>, sun: Vec3, kind: f32) -> Handle<IdeaMaterial> {
        let material = skies.add(IdeaMaterial { idea: sun.extend(kind), stars: self.scenery.sky.stars() });
        let ball = self.scenery.workshop.meshes.add(Sphere::new(1.0).mesh().ico(5).expect("few enough triangles"));
        self.commands.spawn((
            Mesh3d(ball),
            MeshMaterial3d(material.clone()),
            Transform::from_scale(Vec3::new(-60_000.0, 60_000.0, 60_000.0)),
            mech_art::sky::FarAway(Vec3::ZERO),
            (NoFrustumCulling, NotShadowCaster, NotShadowReceiver),
            ChildOf(self.root),
        ));
        material
    }

    fn light(&mut self, light: Light, probe: impl Fn(Vec3) -> Vec3, strength: f32) -> Vec3 {
        self.commands.spawn((
            DirectionalLight { color: light.color, illuminance: light.lux, shadow_maps_enabled: true, ..default() },
            CascadeShadowConfigBuilder { num_cascades: 4, first_cascade_far_bound: 45.0, maximum_distance: 1600.0, ..default() }
                .build(),
            Transform::default().looking_to(-light.sun, Vec3::Y),
            ChildOf(self.root),
        ));
        let (way, color, lux) = light.fill;
        self.commands.spawn((
            DirectionalLight { color, illuminance: lux, ..default() },
            Transform::default().looking_to(-way, Vec3::Y),
            ChildOf(self.root),
        ));
        let map = self.scenery.images.add(heavens::probe(probe));
        self.commands.insert_resource(Backdrop {
            stars: None,
            light: GeneratedEnvironmentMapLight { environment_map: map, intensity: strength, ..default() },
            haze: light.haze,
        });
        light.sun
    }

    /// One of the landmarks in ideas.glb.
    fn landmark(&mut self, name: &str, place: Transform) {
        for (mesh, slot) in self.scenery.workshop.pieces(name).unwrap_or_else(|| panic!("ideas.glb has no {name}")) {
            let paint = self.scenery.workshop.paint(&slot);
            self.commands.spawn((Mesh3d(mesh), MeshMaterial3d(paint), place, ChildOf(self.root)));
        }
    }

    fn colony(&mut self, name: &'static str, place: Transform) {
        self.scenery.workshop.colony(self.commands, self.root, vec![(name, place)]);
    }

    /// A building of the arena's, by its size, with its foot at `at`.
    fn block(&mut self, size: [f32; 3], at: Vec3) {
        let half = Vec3::new(size[0] / 2.0, 0.0, size[1] / 2.0);
        let ends = (at - half, at + half + Vec3::Y * size[2]);
        self.scenery.workshop.arena(self.commands, self.root, [ends].into_iter());
    }

    fn drum(&mut self, skies: &mut Assets<IdeaMaterial>) -> Vec3 {
        // The lamp is overhead, a little ahead.
        let sun = Vec3::new(-0.42, 0.62, -0.5).normalize();
        self.sky(skies, sun, 1.0);
        for i in -8..=8 {
            for j in -17..=3 {
                let kind = if i % 3 == 0 { "deck_b" } else { "deck_a" };
                let x = i as f32 * 120.0;
                // The ground curves up on both sides.
                let turn = x / 3200.0;
                let at = Vec3::new(turn.sin() * 3200.0, 3200.0 * (1.0 - turn.cos()), j as f32 * 120.0);
                self.colony(kind, Transform::from_translation(at).with_rotation(Quat::from_rotation_z(turn)));
            }
        }
        // Avenues: the taller the further from the one you are in.
        let sizes = [
            [56.0, 56.0, 150.0],
            [56.0, 56.0, 112.0],
            [80.0, 80.0, 240.0],
            [56.0, 56.0, 95.0],
            [90.0, 90.0, 170.0],
            [90.0, 90.0, 128.0],
            [120.0, 120.0, 210.0],
            [70.0, 70.0, 120.0],
            [60.0, 60.0, 82.0],
            [140.0, 100.0, 150.0],
        ];
        for i in -7..=7_i32 {
            for j in -15..=1_i32 {
                if i == 0 || (i.abs() == 5) || self.dice.unit() < 0.1 {
                    continue;
                }
                let size = sizes[(self.dice.unit() * 9.99) as usize];
                let x = i as f32 * 128.0 + i.signum() as f32 * -14.0;
                let turn: f32 = x / 3200.0;
                let at = Vec3::new(turn.sin() * 3200.0, 3200.0 * (1.0 - turn.cos()), j as f32 * 132.0 - 40.0);
                self.block(size, at);
                if size[2] > 160.0 && self.dice.unit() < 0.7 {
                    self.block([56.0, 56.0, 95.0], at + Vec3::Y * size[2]);
                    self.block([24.0, 24.0, 130.0], at + Vec3::Y * (size[2] + 95.0));
                }
            }
        }
        for (x, z, y) in [(0.0, -330.0, 64.0), (0.0, -900.0, 120.0), (0.0, -1500.0, 96.0)] {
            self.block([240.0, 36.0, 10.0], Vec3::new(x, y, z));
        }
        for z in [-2300.0, -1650.0] {
            self.colony(
                "spoke",
                Transform::from_xyz(if z < -2000.0 { 900.0 } else { -1080.0 }, 130.0, z).with_scale(Vec3::new(1.0, 1.4, 1.0)),
            );
        }
        let light = Light {
            sun,
            color: Color::srgb(1.0, 0.76, 0.52),
            lux: 7_500.0,
            fill: (Vec3::new(0.7, 0.4, 0.6).normalize(), Color::srgb(0.6, 0.72, 1.0), 1_700.0),
            haze: Some(DistanceFog {
                color: Color::linear_rgb(0.5, 0.29, 0.17),
                falloff: FogFalloff::Exponential { density: 0.00012 },
                ..default()
            }),
        };
        self.light(light, |way| Vec3::new(0.36, 0.25, 0.17) * (0.5 + 0.5 * way.y) + Vec3::new(0.14, 0.12, 0.11), 2600.0)
    }

    fn tether(&mut self, skies: &mut Assets<IdeaMaterial>) -> Vec3 {
        let sun = Vec3::new(-0.2, 0.075, -1.0).normalize();
        self.sky(skies, sun, 2.0);
        let water = skies.add(IdeaMaterial { idea: sun.extend(5.0), stars: self.scenery.sky.stars() });
        let sheet = self.scenery.workshop.meshes.add(Plane3d::default().mesh().size(90_000.0, 90_000.0));
        self.commands.spawn((Mesh3d(sheet), MeshMaterial3d(water), NotShadowCaster, ChildOf(self.root)));
        self.landmark("anchor", Transform::from_xyz(560.0, 0.0, -2100.0).with_scale(Vec3::splat(1.25)));
        // Piers and moored barges out to the anchor, and what the tide has got to.
        for (size, x, z) in [
            ([240.0, 36.0, 10.0], 250.0, -420.0),
            ([90.0, 90.0, 170.0], -330.0, -520.0),
            ([56.0, 56.0, 112.0], -240.0, -430.0),
            ([140.0, 100.0, 150.0], 420.0, -760.0),
            ([80.0, 80.0, 240.0], -760.0, -1150.0),
            ([200.0, 60.0, 64.0], 150.0, -900.0),
            ([120.0, 120.0, 210.0], 1150.0, -1300.0),
            ([24.0, 24.0, 130.0], 150.0, -330.0),
            ([260.0, 24.0, 24.0], -120.0, -260.0),
            ([48.0, 10.0, 20.0], 86.0, -90.0),
            ([40.0, 10.0, 12.0], -72.0, -60.0),
            ([60.0, 60.0, 34.0], -150.0, -150.0),
        ] {
            self.block(size, Vec3::new(x, if size[0] == 240.0 { 50.0 } else { -3.0 }, z));
        }
        for x in [150.0, 350.0] {
            self.block([20.0, 28.0, 42.0], Vec3::new(x, 8.0, -420.0));
        }
        for i in 0..26 {
            let (x, z) = (self.dice.spread(900.0) + 200.0, -260.0 - self.dice.unit() * 1500.0);
            self.colony("mast", Transform::from_xyz(x, -2.0, z));
            if i % 3 == 0 {
                self.colony("gantry", Transform::from_xyz(x * 0.8 - 60.0, -2.0, z - 200.0).with_scale(Vec3::splat(1.6)));
            }
        }
        for i in 0..16 {
            let z = -220.0 - i as f32 * 110.0;
            self.colony("mast", Transform::from_xyz(110.0 + i as f32 * 22.0, -2.0, z));
        }
        // Mirrored buildings would show in still water: a dim copy under the surface is hidden by it,
        // so only the sky is reflected here.
        let light = Light {
            sun: Vec3::new(-0.2, 0.2, -1.0).normalize(),
            color: Color::srgb(1.0, 0.5, 0.24),
            lux: 9_000.0,
            fill: (Vec3::new(-0.35, 0.55, 0.8).normalize(), Color::srgb(0.6, 0.66, 1.0), 2_600.0),
            haze: Some(DistanceFog {
                color: Color::linear_rgb(0.42, 0.18, 0.1),
                falloff: FogFalloff::Exponential { density: 0.00021 },
                ..default()
            }),
        };
        self.light(
            light,
            move |way| {
                let glow = way.with_y(way.y.abs()).dot(sun).max(0.0).powi(3);
                Vec3::new(0.12, 0.11, 0.18) + Vec3::new(0.9, 0.36, 0.13) * glow * (1.0 - way.y.abs() * 0.8)
            },
            3000.0,
        );
        sun
    }

    fn forge(&mut self, skies: &mut Assets<IdeaMaterial>) -> Vec3 {
        let sun = Vec3::new(0.34, 0.42, -1.0).normalize();
        self.sky(skies, sun, 3.0);
        let melt = skies.add(IdeaMaterial { idea: sun.extend(6.0), stars: self.scenery.sky.stars() });
        for i in -9..=9 {
            for j in -14..=3 {
                // Two channels cross the floor, so nothing is laid there.
                if i == 1 || j == -5 {
                    continue;
                }
                let (x, z) = (i as f32 * 120.0 - 40.0, j as f32 * 120.0);
                self.colony(if (i + j * 2) % 5 == 0 { "deck_c" } else { "deck_a" }, Transform::from_xyz(x, 0.0, z));
            }
        }
        for (size, at) in
            [(Vec2::new(126.0, 2200.0), Vec3::new(80.0, -5.0, -700.0)), (Vec2::new(2300.0, 126.0), Vec3::new(0.0, -5.4, -600.0))]
        {
            let sheet = self.scenery.workshop.meshes.add(Plane3d::default().mesh().size(size.x, size.y));
            self.commands.spawn((
                Mesh3d(sheet),
                MeshMaterial3d(melt.clone()),
                Transform::from_translation(at),
                NotShadowCaster,
                ChildOf(self.root),
            ));
        }
        for (x, z) in [(80.0, -170.0), (80.0, -380.0), (80.0, -880.0)] {
            self.block([240.0, 36.0, 10.0], Vec3::new(x, 30.0, z));
            for s in [-1.0, 1.0] {
                self.block([20.0, 28.0, 42.0], Vec3::new(x + s * 96.0, -10.0, z));
            }
        }
        self.landmark("crucible", Transform::from_xyz(80.0, 0.0, -640.0).with_scale(Vec3::splat(1.35)));
        self.landmark(
            "crucible",
            Transform::from_xyz(-520.0, 0.0, -1000.0).with_rotation(Quat::from_rotation_y(0.9)).with_scale(Vec3::splat(1.5)),
        );
        // The pour.
        let stream = self.scenery.workshop.meshes.add(Cylinder::new(9.0, 236.0));
        self.commands.spawn((
            Mesh3d(stream),
            MeshMaterial3d(melt.clone()),
            Transform::from_xyz(80.0, 112.0, -800.0),
            NotShadowCaster,
            ChildOf(self.root),
        ));
        for (at, power) in [
            (Vec3::new(80.0, 40.0, -760.0), 9.0e8),
            (Vec3::new(80.0, 20.0, -260.0), 2.6e8),
            (Vec3::new(80.0, 14.0, -30.0), 1.2e8),
            (Vec3::new(-330.0, 20.0, -600.0), 3.0e8),
            (Vec3::new(480.0, 20.0, -600.0), 3.0e8),
        ] {
            self.commands.spawn((
                PointLight { color: Color::srgb(1.0, 0.4, 0.1), intensity: power, range: 520.0, radius: 20.0, ..default() },
                Transform::from_translation(at),
                ChildOf(self.root),
            ));
        }
        for (size, x, z) in [
            ([90.0, 90.0, 170.0], -260.0, -330.0),
            ([56.0, 56.0, 150.0], -170.0, -430.0),
            ([120.0, 120.0, 210.0], 380.0, -430.0),
            ([80.0, 80.0, 240.0], 560.0, -840.0),
            ([140.0, 100.0, 150.0], -300.0, -820.0),
            ([70.0, 160.0, 84.0], 250.0, -210.0),
            ([60.0, 60.0, 56.0], -130.0, -170.0),
            ([24.0, 24.0, 130.0], 170.0, -330.0),
            ([24.0, 24.0, 130.0], -30.0, -330.0),
            ([40.0, 10.0, 12.0], -60.0, -60.0),
            ([48.0, 10.0, 20.0], -46.0, -210.0),
            ([60.0, 200.0, 48.0], -420.0, -160.0),
            ([90.0, 90.0, 128.0], 760.0, -480.0),
        ] {
            self.block(size, Vec3::new(x, 0.0, z));
        }
        for (x, z) in [(-190.0, -90.0), (210.0, -80.0), (-90.0, -480.0)] {
            self.colony("tanks", Transform::from_xyz(x, 0.0, z).with_scale(Vec3::splat(1.5)));
        }
        for i in 0..14 {
            let (x, z) = ((i as f32 - 6.5) * 190.0, -1500.0 - (i % 3) as f32 * 190.0);
            self.landmark(
                "mirror",
                Transform::from_xyz(x, 0.0, z).with_rotation(Quat::from_rotation_y(-x / 2600.0)).with_scale(Vec3::splat(1.5)),
            );
        }
        let light = Light {
            sun,
            color: Color::srgb(1.0, 0.56, 0.28),
            lux: 13_000.0,
            fill: (Vec3::new(-0.6, 0.5, 0.7).normalize(), Color::srgb(0.46, 0.6, 1.0), 2_700.0),
            haze: Some(DistanceFog {
                color: Color::linear_rgb(0.2, 0.06, 0.022),
                falloff: FogFalloff::Exponential { density: 0.00022 },
                ..default()
            }),
        };
        self.light(
            light,
            move |way| {
                let star = ((way.dot(sun) - 0.78) / 0.12).clamp(0.0, 1.0);
                Vec3::new(0.05, 0.04, 0.05) + Vec3::new(1.0, 0.4, 0.12) * star + Vec3::new(0.16, 0.06, 0.03) * (-way.y).max(0.0)
            },
            3000.0,
        )
    }

    fn cloud(&mut self, skies: &mut Assets<IdeaMaterial>) -> Vec3 {
        let sun = Vec3::new(-0.62, 0.2, -1.0).normalize();
        self.sky(skies, sun, 4.0);
        // Decks at different heights with open air between them.
        let turned =
            |x: f32, y: f32, z: f32, q: f32| Transform::from_xyz(x, y, z).with_rotation(Quat::from_rotation_y(q * PI / 2.0));
        for (name, place) in [
            ("platform_a", turned(-90.0, 0.0, -20.0, 0.0)),
            ("platform_b", turned(210.0, 34.0, -210.0, 1.0)),
            ("platform_a", turned(-190.0, -26.0, -400.0, 1.0)),
            ("platform_b", turned(90.0, 10.0, -520.0, 0.0)),
            ("platform_a", turned(480.0, 70.0, -560.0, 0.0)),
            ("platform_b", turned(-470.0, 60.0, -250.0, 0.0)),
            ("platform_a", turned(-560.0, 30.0, -800.0, 0.0)),
            ("platform_a", turned(180.0, -50.0, -980.0, 1.0)),
            ("platform_b", turned(760.0, 20.0, -980.0, 0.0)),
            ("platform_b", turned(-150.0, 60.0, -1180.0, 0.0)),
        ] {
            self.landmark(name, place);
        }
        for (size, x, y, z) in [
            ([56.0, 56.0, 95.0], -180.0, 0.0, -80.0),
            ([24.0, 24.0, 130.0], 252.0, 34.0, -240.0),
            ([90.0, 90.0, 170.0], -210.0, -26.0, -440.0),
            ([56.0, 56.0, 60.0], -140.0, -26.0, -330.0),
            ([80.0, 80.0, 240.0], 520.0, 70.0, -590.0),
            ([56.0, 56.0, 112.0], 420.0, 70.0, -520.0),
            ([70.0, 70.0, 120.0], -490.0, 60.0, -270.0),
            ([120.0, 120.0, 210.0], -600.0, 30.0, -830.0),
            ([56.0, 56.0, 150.0], 180.0, -50.0, -1000.0),
            ([80.0, 80.0, 240.0], 770.0, 20.0, -990.0),
            ([40.0, 10.0, 12.0], -30.0, 0.0, -60.0),
            ([48.0, 10.0, 20.0], 110.0, 10.0, -480.0),
            ([60.0, 60.0, 82.0], 70.0, 10.0, -540.0),
            ([240.0, 36.0, 10.0], 60.0, 20.0, -230.0),
            ([240.0, 36.0, 10.0], 280.0, 40.0, -530.0),
        ] {
            self.block(size, Vec3::new(x, y, z));
        }
        self.colony("tanks", Transform::from_xyz(180.0, 34.0, -170.0).with_scale(Vec3::splat(1.6)));
        self.colony("tanks", Transform::from_xyz(-120.0, 0.0, -110.0).with_scale(Vec3::splat(1.2)));
        for (x, y, z, turn) in [
            (-330.0, 420.0, -950.0, 0.5),
            (420.0, 470.0, -1350.0, 0.2),
            (1100.0, 380.0, -2300.0, -0.3),
            (-1300.0, 330.0, -2500.0, 0.1),
            (-60.0, 560.0, -2700.0, 0.8),
        ] {
            self.landmark(
                "balloon",
                Transform::from_xyz(x, y, z).with_rotation(Quat::from_rotation_y(turn)).with_scale(Vec3::splat(1.2)),
            );
        }
        // Cables from the gasbags down to the decks.
        let steel = self.scenery.workshop.paint("steel");
        let cable = self.scenery.workshop.meshes.add(Cylinder::new(1.6, 1.0));
        for (a, b) in [
            (Vec3::new(-430.0, 330.0, -900.0), Vec3::new(-600.0, 240.0, -830.0)),
            (Vec3::new(-250.0, 330.0, -1000.0), Vec3::new(-210.0, 144.0, -440.0)),
            (Vec3::new(330.0, 380.0, -1340.0), Vec3::new(180.0, 100.0, -1000.0)),
            (Vec3::new(500.0, 380.0, -1350.0), Vec3::new(520.0, 310.0, -590.0)),
            (Vec3::new(-250.0, 330.0, -1000.0), Vec3::new(-490.0, 180.0, -270.0)),
        ] {
            let place = Transform::from_translation((a + b) / 2.0)
                .with_rotation(Quat::from_rotation_arc(Vec3::Y, (b - a).normalize()))
                .with_scale(Vec3::new(1.0, a.distance(b), 1.0));
            self.commands.spawn((Mesh3d(cable.clone()), MeshMaterial3d(steel.clone()), place, ChildOf(self.root)));
        }
        let light = Light {
            sun: Vec3::new(-0.75, 0.32, -0.7).normalize(),
            color: Color::srgb(1.0, 0.76, 0.52),
            lux: 12_000.0,
            fill: (Vec3::new(0.35, 0.5, 0.85).normalize(), Color::srgb(0.62, 0.8, 1.0), 3_000.0),
            haze: Some(DistanceFog {
                color: Color::linear_rgb(0.62, 0.44, 0.31),
                falloff: FogFalloff::Exponential { density: 0.00008 },
                ..default()
            }),
        };
        self.light(
            light,
            move |way| {
                let glow = way.dot(sun).max(0.0).powi(3);
                Vec3::new(0.13, 0.2, 0.26)
                    + Vec3::new(0.5, 0.34, 0.2) * (1.0 - way.y.abs()) * 0.6
                    + Vec3::new(0.7, 0.45, 0.24) * glow
            },
            3000.0,
        );
        sun
    }
}
