//! The outskirts of a city at dawn, and the Ostinato, a fortress that walks through them. The simulation says
//! where its hull and each of its spars are, and everything here follows from that.
//!
//! Its models are made as seen from the middle of its main deck, with its bow toward +z. The spars are made as seen from
//! their feet, in two parts: when one breaks, its shoe stays where it stood.

use super::{
    Backdrop, Block, Picture, Scenery, candlemas, drum,
    fireball::{self, Blast, Shape, swells},
    tether,
};
use crate::{
    heavens, shadows,
    surfaces::{Kind, Textures, flat, lit, works},
};
use bevy::{
    camera::visibility::NoFrustumCulling,
    light::{CascadeShadowConfigBuilder, GeneratedEnvironmentMapLight, NotShadowCaster, NotShadowReceiver},
    mesh::MeshTag,
    prelude::*,
};
use std::f32::consts::TAU;

/// Its sky, its fire, and all that the city in the drum is made of.
pub(super) const PICTURES: [Picture; 16] = {
    let mut all = [("", Kind::Color); 16];
    let mut index = 0;
    while index < drum::PICTURES.len() {
        all[index] = drum::PICTURES[index];
        index += 1;
    }
    all[13] = ("dawn.jpg", Kind::Color);
    all[14] = ("waves.png", Kind::Numbers);
    all[15] = ("blaze.jpg", Kind::Numbers);
    all
};

/// Where it is seen: low behind the fortress. art/blender/dawn.py has the same.
fn dawn() -> Vec3 {
    Vec3::new(0.36, 0.115, -0.93).normalize()
}

/// Where its light comes from. From as low as it is seen, the whole town would be in shadow.
pub fn sun() -> Vec3 {
    Vec3::new(0.4, 0.34, -0.9).normalize()
}

pub(super) fn paint(name: &str, t: &Textures) -> Option<StandardMaterial> {
    Some(match name {
        // Red lead, as on a hull before its last coat.
        "tread" => works(t, Vec3::new(0.34, 0.105, 0.06), 0.7, 0.3),
        "tread_dark" => works(t, Vec3::new(0.075, 0.068, 0.07), 0.62, 0.55),
        "tread_pale" => works(t, Vec3::new(0.45, 0.4, 0.33), 0.75, 0.2),
        "tread_trim" => works(t, Vec3::new(0.56, 0.35, 0.1), 0.68, 0.3),
        "tread_lit" => lit(Vec3::new(3.0, 1.75, 0.7)),
        "tread_hot" => lit(Vec3::new(10.0, 2.4, 0.42)),
        "keep" => works(t, Vec3::new(0.2, 0.19, 0.185), 0.7, 0.4),
        "keep_dark" => works(t, Vec3::new(0.08, 0.075, 0.075), 0.65, 0.5),
        "keep_pale" => works(t, Vec3::new(0.42, 0.38, 0.32), 0.75, 0.2),
        "keep_trim" => works(t, Vec3::new(0.56, 0.35, 0.1), 0.68, 0.3),
        "field" => flat(&t.own("lawn_color.png"), Vec3::new(0.62, 0.5, 0.29), 0.95),
        "earth" => flat(&t.own("lawn_color.png"), Vec3::new(0.2, 0.135, 0.095), 0.95),
        _ => return drum::paint(name, t),
    })
}

/// How the fortress goes. The game says so in every frame.
#[derive(Resource, Clone, Debug, Default)]
pub struct Walk {
    /// The middle of its main deck, for as long as there is a fortress.
    pub hull: Option<Transform>,
    /// Of each spar: where all of it over its joint is, and where its shoe is.
    pub spars: Vec<[Transform; 2]>,
    /// How far round the wheels at its stern are, in radians, and the plates about its furnace.
    pub wheels: f32,
    pub spin: f32,
    /// How far those have sunk into the floor, from 0 to 1.
    pub sunk: f32,
    /// Whether these still shut the way into its hall and the way out.
    pub hatch: bool,
    pub gate: bool,
    /// Meters that the hatch and the gate have been thrown since they were opened.
    pub thrown: [f32; 2],
    /// How strong the low and the high sheets of fire from its furnace are, from 0 to 1.
    pub jets: [f32; 2],
    /// Its main gun, for as long as it has one.
    pub maw: Option<Aim>,
    /// The places it has stepped on.
    pub steps: Vec<Vec3>,
    /// The blast it ends in.
    pub blast: Option<Blast>,
}

/// Which way its main gun points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aim {
    /// From the bow, to the side and then down, as seen from the hull.
    pub turn: f32,
    pub down: f32,
    /// How far the jaws over its muzzle are open, from 0 to 1.
    pub open: f32,
}

impl Aim {
    fn rotation(self) -> Quat {
        Quat::from_rotation_y(self.turn) * Quat::from_rotation_x(self.down)
    }

    /// The middle of it, which it turns about, as seen from the middle of the main deck.
    pub fn pivot(self) -> Vec3 {
        MAW
    }

    /// Where its muzzle is, as seen from the middle of the main deck.
    pub fn muzzle(self) -> Vec3 {
        MAW + self.rotation() * Vec3::Z * 26.0
    }
}

/// Seconds after which its hull is all inside the fire. From then on it isn't drawn.
pub const SWALLOWED: f32 = 1.35;

/// Out of its furnace and its hatch first, then out of its sides, and then all of it goes up over the fields. Seen
/// from the middle of its main deck.
const BLAST: Shape = Shape {
    balls: &[
        swells([0.0, -20.0, 20.0], [0.0, 10.0, 0.0], 0.04, 330.0),
        swells([-10.0, -40.0, 230.0], [0.0, 2.0, 8.0], 0.18, 300.0),
        swells([10.0, -20.0, -230.0], [0.0, 6.0, -12.0], 0.26, 300.0),
        swells([-230.0, -70.0, 60.0], [-16.0, 0.0, 2.0], 0.4, 290.0),
        swells([240.0, -60.0, -30.0], [17.0, 0.0, -4.0], 0.46, 300.0),
        swells([0.0, 210.0, 10.0], [0.0, 40.0, -2.0], 0.42, 340.0),
        swells([30.0, -60.0, -470.0], [2.0, 6.0, -20.0], 0.95, 380.0),
        // The head of the cloud, which goes on up.
        swells([-120.0, 470.0, -60.0], [-9.0, 62.0, -8.0], 0.85, 370.0),
        swells([190.0, 560.0, 10.0], [13.0, 70.0, -4.0], 1.2, 380.0),
        swells([-20.0, 760.0, -120.0], [-3.0, 82.0, -10.0], 1.6, 420.0),
        swells([-330.0, 640.0, -90.0], [-22.0, 66.0, -8.0], 1.9, 300.0),
    ],
    cools: 0.15,
    grows: 8.0,
    front_tears: (3.1, 1.5),
    tears: (9.0, 22.0),
};

/// What a part goes by. All but the spars and the steps hang on the hull.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub(crate) enum Limb {
    Hull,
    /// What is over the joint of a spar, and its shoe.
    Shaft(usize),
    Shoe(usize),
    /// The left one or the right one, as -1 or 1.
    Wheel(f32),
    Hatch,
    Gate,
    /// The plates round the furnace, and what burns between them.
    Cage,
    Plates,
    Jet(usize),
    /// What the main gun hangs in, the gun, and one of what closes over its muzzle.
    Yoke,
    Maw,
    Jaw(usize),
    Step(usize),
}

/// As crates/mech-sim/src/places/outskirts.rs has them.
const SPARS: usize = 6;
const FURNACE: Vec3 = Vec3::new(0.0, -115.0, 30.0);
/// The middle of its main gun, as crates/mech-sim/src/maw.rs has it, and how many jaws that has.
const MAW: Vec3 = Vec3::new(0.0, -66.0, 362.0);
const JAWS: usize = 6;
/// Where the wheels turn that haul the spars.
const WHEEL: Vec3 = Vec3::new(56.0, -72.0, -250.0);
/// More steps than are seen at once are not kept.
pub const STEPS: usize = 48;

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Walk>().add_systems(Update, walk);
}

pub(super) fn raise(scenery: &mut Scenery, commands: &mut Commands, parent: Entity, blocks: &[Block]) -> Backdrop {
    let textures = &scenery.workshop.models.textures;
    let sky = tether::sky_of(textures.own("dawn.jpg"), textures.own("waves.png"), dawn());
    let maps = textures.own("blaze.jpg");
    let sky = scenery.tether.add(sky);
    heavens::spawn(commands, parent, &mut scenery.workshop.meshes, sky);
    lights(commands, parent);

    for block in blocks {
        let name = drum::building_name(block.size());
        if !put(scenery, commands, parent, &name, block.stand(), Shadow::Both) {
            warn!("no model for {name}. art/blender/outskirts.py makes them.");
        }
    }
    put(scenery, commands, parent, "land", Transform::IDENTITY, Shadow::Receives);
    put(scenery, commands, parent, "hills", Transform::IDENTITY, Shadow::None);
    for part in 0..6 {
        put(scenery, commands, parent, &format!("grove_{part}"), Transform::IDENTITY, Shadow::Both);
    }
    for part in 0..5 {
        put(scenery, commands, parent, &format!("skyline_{part}"), Transform::IDENTITY, Shadow::None);
    }

    fireball::raise(scenery, commands, parent, sun(), &BLAST);

    let limb = |commands: &mut Commands, on: Entity, limb: Limb, at: Transform| {
        commands.spawn((limb, at, Visibility::Hidden, ChildOf(on))).id()
    };
    let still = Transform::IDENTITY;
    let hull = limb(commands, parent, Limb::Hull, still);
    put(scenery, commands, hull, "hull", still, Shadow::Both);
    for (part, name) in [(Limb::Hatch, "hatch"), (Limb::Gate, "gate")] {
        let part = limb(commands, hull, part, still);
        put(scenery, commands, part, name, still, Shadow::Both);
    }
    for side in [-1.0, 1.0] {
        let wheel = limb(commands, hull, Limb::Wheel(side), Transform::from_translation(WHEEL * Vec3::new(side, 1.0, 1.0)));
        put(scenery, commands, wheel, "wheel", still, Shadow::Both);
    }
    let cage = limb(commands, hull, Limb::Cage, Transform::from_translation(FURNACE));
    let plates = limb(commands, cage, Limb::Plates, still);
    for third in 0..3 {
        let turn = Transform::from_rotation(Quat::from_rotation_y(-(third as f32) * TAU / 3.0));
        put(scenery, commands, plates, "plate", turn, Shadow::Both);
    }
    // As the simulation has them, from behind the plates to where the hall ends.
    let fire = scenery.blaze.add(candlemas::blaze(maps));
    for (index, high) in [[0.0, 12.0], [23.0, 98.0]].into_iter().enumerate() {
        let mesh = scenery.workshop.meshes.add(candlemas::jets([34.0, 178.0], high, 3.6));
        commands.spawn((
            Limb::Jet(index),
            Mesh3d(mesh),
            MeshMaterial3d(fire.clone()),
            MeshTag::new(0),
            // Its shader puts it where it is.
            NoFrustumCulling,
            NotShadowCaster,
            NotShadowReceiver,
            Transform::default(),
            Visibility::Hidden,
            ChildOf(cage),
        ));
    }
    let yoke = limb(commands, hull, Limb::Yoke, Transform::from_translation(MAW));
    put(scenery, commands, yoke, "yoke", still, Shadow::Both);
    let maw = limb(commands, hull, Limb::Maw, Transform::from_translation(MAW));
    put(scenery, commands, maw, "maw", still, Shadow::Both);
    for index in 0..JAWS {
        let jaw = limb(commands, maw, Limb::Jaw(index), jaw(index, 0.0));
        put(scenery, commands, jaw, "jaw", still, Shadow::Both);
    }
    for spar in 0..SPARS {
        for (part, name) in [(Limb::Shaft(spar), "spar"), (Limb::Shoe(spar), "shoe")] {
            let part = limb(commands, parent, part, still);
            put(scenery, commands, part, name, still, Shadow::Both);
        }
    }
    for index in 0..STEPS {
        let step = limb(commands, parent, Limb::Step(index), still);
        put(scenery, commands, step, "step", still, Shadow::Receives);
    }

    let probe = heavens::probe(|way| {
        let toward = way.dot(dawn()).max(0.0);
        let up = way.y.clamp(0.0, 1.0);
        // Gold low toward the sun, rose behind, blue overhead, and brown fields below.
        let low = Vec3::new(0.42, 0.31, 0.3).lerp(Vec3::new(1.3, 0.72, 0.36), toward.powi(2));
        let sky = low.lerp(Vec3::new(0.14, 0.21, 0.36), up.powf(0.55)) + Vec3::new(1.2, 0.7, 0.32) * toward.powi(14);
        let ground = Vec3::new(0.19, 0.14, 0.11);
        ground.lerp(sky, ((way.y + 0.05) * 9.0).clamp(0.0, 1.0))
    });
    Backdrop {
        stars: None,
        light: GeneratedEnvironmentMapLight { environment_map: scenery.images.add(probe), intensity: 3_000.0, ..default() },
        haze: Some(DistanceFog {
            color: Color::linear_rgb(0.46, 0.34, 0.31),
            // The light's own color and strength come on top of this.
            directional_light_color: Color::linear_rgb(0.1, 0.105, 0.06),
            directional_light_exponent: 6.0,
            falloff: FogFalloff::Exponential { density: 0.000_17 },
        }),
    }
}

fn lights(commands: &mut Commands, parent: Entity) {
    commands.spawn((
        DirectionalLight { color: Color::srgb(1.0, 0.75, 0.5), illuminance: 11_500.0, shadow_maps_enabled: true, ..default() },
        CascadeShadowConfigBuilder { num_cascades: 4, first_cascade_far_bound: 45.0, maximum_distance: 1_900.0, ..default() }
            .build(),
        shadows::layers(),
        Transform::default().looking_to(-sun(), Vec3::Y),
        ChildOf(parent),
    ));
    // The sky over the city, for what faces away from the sun: from there the fortress is seen.
    commands.spawn((
        DirectionalLight { color: Color::srgb(0.72, 0.8, 1.0), illuminance: 3_000.0, ..default() },
        Transform::default().looking_to(-Vec3::new(-0.45, 0.6, 0.7), Vec3::Y),
        ChildOf(parent),
    ));
}

#[derive(Clone, Copy, PartialEq)]
enum Shadow {
    Both,
    Receives,
    None,
}

/// One of the models in outskirts.glb, and whether it was found.
fn put(scenery: &mut Scenery, commands: &mut Commands, parent: Entity, name: &str, at: Transform, shadow: Shadow) -> bool {
    let Some(pieces) = scenery.workshop.pieces(name) else { return false };
    for (mesh, slot) in pieces {
        let paint = scenery.workshop.paint(&slot);
        let mut piece = commands.spawn((Mesh3d(mesh), MeshMaterial3d(paint), at, ChildOf(parent)));
        if shadow != Shadow::Both || matches!(slot.as_str(), "lamp" | "warning" | "tread_lit" | "tread_hot") {
            piece.insert(NotShadowCaster);
        }
        if shadow == Shadow::None {
            piece.insert(NotShadowReceiver);
        }
    }
    true
}

/// Where one of the jaws is, on the gun.
fn jaw(index: usize, open: f32) -> Transform {
    /// How far they open, in radians.
    const WIDE: f32 = 1.05;
    let round = Quat::from_rotation_z(index as f32 / JAWS as f32 * TAU);
    Transform::from_translation(round * Vec3::new(0.0, 15.0, 24.0)).with_rotation(round * Quat::from_rotation_x(-WIDE * open))
}

/// Moves all that moves.
fn walk(walk: Res<Walk>, mut limbs: Query<(&Limb, &mut Transform, &mut Visibility, Option<&mut MeshTag>)>) {
    for (limb, mut place, mut visibility, tag) in &mut limbs {
        let (at, shows) = match *limb {
            Limb::Hull => (walk.hull, true),
            Limb::Shaft(spar) => (walk.spars.get(spar).map(|spar| spar[0]), true),
            Limb::Shoe(spar) => (walk.spars.get(spar).map(|spar| spar[1]), true),
            Limb::Wheel(side) => (Some(place.with_rotation(Quat::from_rotation_z(walk.wheels * side))), true),
            // One falls down its shaft, turning over, and the other flies out of the bow.
            Limb::Hatch => {
                let far = walk.thrown[0];
                let turn = Quat::from_rotation_z(far * 0.012);
                let middle = Vec3::new(0.0, 135.0, -90.0);
                let at = Transform::from_translation(middle - Vec3::Y * far - turn * middle).with_rotation(turn);
                (Some(at), walk.hatch || far < 130.0)
            }
            Limb::Gate => {
                let far = walk.thrown[1];
                let turn = Quat::from_rotation_x(far * 0.014);
                let middle = Vec3::new(0.0, -85.0, 236.0);
                let at = middle + Vec3::new(0.0, -far * far * 0.0006, far) - turn * middle;
                (Some(Transform::from_translation(at).with_rotation(turn)), walk.gate || far < 260.0)
            }
            Limb::Cage => (Some(place.with_rotation(Quat::from_rotation_y(-walk.spin))), true),
            // A little of them is left to be seen.
            Limb::Plates => (Some(Transform::from_xyz(0.0, -86.0 * walk.sunk, 0.0)), true),
            Limb::Jet(index) => {
                let strong = walk.jets[index];
                if let Some(mut tag) = tag {
                    tag.set_if_neq(MeshTag::new((strong.clamp(0.0, 1.0) * 1023.0) as u32));
                }
                (Some(*place), strong > 0.004)
            }
            Limb::Yoke => (walk.maw.map(|maw| place.with_rotation(Quat::from_rotation_y(maw.turn))), true),
            Limb::Maw => (walk.maw.map(|maw| place.with_rotation(maw.rotation())), true),
            Limb::Jaw(index) => (walk.maw.map(|maw| jaw(index, maw.open)), true),
            Limb::Step(index) => (walk.steps.get(index).map(|at| Transform::from_translation(*at)), true),
        };
        visibility.set_if_neq(if shows && at.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        if let Some(at) = at {
            place.set_if_neq(at);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fireball::tests::drawn;

    /// From the moment that the hull is no longer drawn, there is fire round all of it.
    #[test]
    fn the_fire_has_swallowed_the_hull_by_the_time_it_is_gone() {
        let balls = drawn(&BLAST, &Blast { middle: Vec3::ZERO, seconds: SWALLOWED, front: 0.0 });
        // Its bow, its stern, its keel, the top of its keep and what holds its spars.
        for (x, y, z) in [
            (40.0, -10.0, 380.0),
            (115.0, 0.0, 250.0),
            (115.0, 0.0, -270.0),
            (50.0, 150.0, -60.0),
            (165.0, -5.0, 200.0),
            (30.0, -158.0, 270.0),
        ] {
            for side in [-1.0, 1.0] {
                let corner = Vec3::new(x * side, y, z);
                assert!(balls.iter().any(|(at, radius)| at.distance(corner) < *radius), "{corner}");
            }
        }
    }

    #[test]
    fn it_all_goes_in_the_end() {
        let left = |seconds| drawn(&BLAST, &Blast { middle: Vec3::ZERO, seconds, front: 2_000.0 }).len();
        assert_eq!((left(3.0), left(6.0), left(30.0)), (BLAST.balls.len() + 1, BLAST.balls.len(), 0));
    }
}
