//! A starship at full speed. It flies toward -z. The stars it passes are streaks: a few thousand
//! ribbons in one mesh, which the vertex shader keeps moving, so the processor does nothing for them.
//! They stay outside the space that is fought in, and are cool and dim next to anything that is shot.

use super::{
    Backdrop, Block, Lane, Scenery,
    gates::{self, Glow},
};
use crate::{
    fx::Dice,
    heavens, shadows,
    surfaces::{Textures, lit, surface},
};
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    light::{CascadeShadowConfigBuilder, GeneratedEnvironmentMapLight, NotShadowCaster, NotShadowReceiver},
    mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError},
    shader::ShaderRef,
};
use std::f32::consts::PI;

/// From the left and a little behind the start, so that what you look at is lit from its side.
pub fn sun() -> Vec3 {
    Vec3::new(-0.72, 0.58, 0.38).normalize()
}

/// What art/blender/headlong.py calls the part of the ship for a block of this size.
pub fn part_name(size: Vec3) -> String {
    format!("liner_{}x{}x{}", size.x.round(), size.z.round(), size.y.round())
}

/// How fast the stars go by, in metres a second. They are drawn a few kilometres off.
const SPEED: f32 = 3_600.0;
/// A tile of the deck, in metres.
const TILE: f32 = 125.0;

/// The ship's paints, by the names in its models.
pub(super) fn paint(name: &str, t: &Textures) -> Option<StandardMaterial> {
    let color = |r, g, b| Vec3::new(r, g, b);
    Some(match name {
        "liner" => surface(&t.hull, color(0.6, 0.63, 0.67), 0.62, 0.1),
        "liner_dark" => surface(&t.hull, color(0.06, 0.075, 0.105), 0.6, 0.6),
        "liner_deck" => surface(&t.hull, color(0.2, 0.225, 0.265), 0.66, 0.4),
        "liner_band" => surface(&t.hull, color(0.025, 0.1, 0.34), 0.55, 0.15),
        "liner_lit" => lit(color(2.3, 1.75, 1.1)),
        "liner_glow" => lit(color(0.55, 1.7, 3.0)),
        "liner_heat" => lit(color(3.4, 0.75, 0.16)),
        _ => return None,
    })
}

/// The sky: its glow ahead and astern, the furthest stars, and thin clouds that stream past.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct RushMaterial {
    /// Toward the sun.
    #[uniform(0)]
    sun: Vec4,
    #[texture(1, dimension = "cube")]
    #[sampler(2)]
    stars: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    clouds: Handle<Image>,
}

impl Material for RushMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/rush.wesl".into()
    }
    /// Drawn after everything solid, so that what is hidden is never worked out.
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
    /// It moves with the camera, and has to be drawn before all else that can be seen through.
    fn depth_bias(&self) -> f32 {
        -1.0e7
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}

/// The stars that go by, and the engines' plumes.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct StreakMaterial {
    /// x is how fast they go by, y how much dimmer they are than they could be, and z how far along the way
    /// what they go by has come. w is how high the middle of it all is.
    #[uniform(0)]
    pub(super) rush: Vec4,
}

impl Material for StreakMaterial {
    fn vertex_shader() -> ShaderRef {
        "embedded://mech_art/shaders/streaks.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/streaks.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Add
    }
    /// Right after the sky, so that smoke and shots are drawn over them.
    fn depth_bias(&self) -> f32 {
        -5.0e6
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    /// A ribbon turns to the camera with either side.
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

/// The light that runs along a cargo track, as fast as the track does.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct TrackMaterial {
    /// Its color. w is how fast it goes to +z.
    #[uniform(0)]
    light: Vec4,
}

impl Material for TrackMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/track.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Add
    }
    fn depth_bias(&self) -> f32 {
        -1.0e6
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}

pub(crate) fn materials(app: &mut App) {
    app.add_plugins((
        MaterialPlugin::<RushMaterial>::default(),
        MaterialPlugin::<StreakMaterial>::default(),
        MaterialPlugin::<TrackMaterial>::default(),
    ))
    .add_systems(Update, gates::pass);
}

pub(super) fn raise(
    scenery: &mut Scenery,
    commands: &mut Commands,
    parent: Entity,
    half: f32,
    blocks: &[Block],
    lanes: &[Lane],
) -> Backdrop {
    let sky = scenery.rush.add(RushMaterial {
        sun: sun().extend(SPEED),
        stars: scenery.sky.stars(),
        clouds: scenery.workshop.models.textures.steam.clone(),
    });
    heavens::spawn(commands, parent, &mut scenery.workshop.meshes, sky);
    let mut ribbons = Ribbons::default();
    ribbons.stars();
    ribbons.plumes(half);
    commands.spawn((
        Mesh3d(scenery.workshop.meshes.add(ribbons.mesh())),
        MeshMaterial3d(scenery.streaks.add(StreakMaterial { rush: Vec4::new(SPEED, 0.0, 0.0, 0.0) })),
        // Where they are is up to the shader.
        NoFrustumCulling,
        NotShadowCaster,
        NotShadowReceiver,
        Transform::default(),
        ChildOf(parent),
    ));
    gates::raise(scenery, commands, parent);
    lights(commands, parent);

    for block in blocks {
        let name = part_name(block.size());
        if !part(scenery, commands, parent, &name, block.stand(), true) {
            warn!("no model for {name}. art/blender/headlong.py makes them.");
        }
    }
    hull(scenery, commands, parent, half);
    for lane in lanes {
        track(scenery, commands, parent, lane);
    }

    let probe = heavens::probe(|way| {
        let toward = |to: Vec3, wide: f32| ((way.dot(to) - wide) / (1.0 - wide)).clamp(0.0, 1.0);
        let ahead = Vec3::new(0.5, 0.78, 1.0) * toward(Vec3::NEG_Z, 0.3).powi(2);
        let astern = Vec3::new(0.62, 0.36, 0.2) * toward(Vec3::Z, 0.4).powi(2);
        let deck = Vec3::new(0.17, 0.19, 0.22) * (-way.y * 4.0).clamp(0.0, 1.0);
        let above = Vec3::new(0.055, 0.08, 0.15);
        above + (ahead + astern) * (1.0 + way.y * 4.0).clamp(0.0, 1.0) + deck
    });
    Backdrop {
        stars: None,
        light: GeneratedEnvironmentMapLight { environment_map: scenery.images.add(probe), intensity: 2300.0, ..default() },
        haze: None,
    }
}

fn lights(commands: &mut Commands, parent: Entity) {
    commands.spawn((
        DirectionalLight { color: Color::srgb(1.0, 0.95, 0.88), illuminance: 11_000.0, shadow_maps_enabled: true, ..default() },
        CascadeShadowConfigBuilder { num_cascades: 4, first_cascade_far_bound: 45.0, maximum_distance: 1500.0, ..default() }
            .build(),
        shadows::layers(),
        Transform::default().looking_to(-sun(), Vec3::Y),
        ChildOf(parent),
    ));
    // The glow ahead, which draws a cold edge round everything seen against it.
    commands.spawn((
        Glow { toward: Vec3::new(0.25, 0.4, -1.0).normalize(), color: Vec3::new(0.34, 0.64, 1.0), lux: 3_000.0 },
        DirectionalLight::default(),
        Transform::default(),
        ChildOf(parent),
    ));
}

/// Puts one of the ship's models somewhere, and says whether there is one of that name.
fn part(scenery: &mut Scenery, commands: &mut Commands, parent: Entity, name: &str, stand: Transform, shades: bool) -> bool {
    let Some(pieces) = scenery.workshop.pieces(name) else { return false };
    for (mesh, slot) in pieces {
        let paint = scenery.workshop.paint(&slot);
        let mut piece = commands.spawn((Mesh3d(mesh), MeshMaterial3d(paint), stand, ChildOf(parent)));
        if !shades || matches!(slot.as_str(), "decal" | "lamp" | "liner_lit" | "liner_glow" | "liner_heat") {
            piece.insert(NotShadowCaster);
        }
    }
    true
}

/// The deck, the ship's sides beyond it, its bow and its engines.
fn hull(scenery: &mut Scenery, commands: &mut Commands, parent: Entity, half: f32) {
    let mut dice = Dice(9);
    let turned = |on: bool| Quat::from_rotation_y(if on { PI } else { 0.0 });
    let tiles = (half * 2.0 / TILE).round() as i32;
    let at = |i: i32| (i as f32 + 0.5) * TILE - half;
    for i in 0..tiles {
        for j in 0..tiles {
            let name = match (i * 5 + j * 3) % 11 {
                0 => "liner_deck_c",
                2 | 7 => "liner_deck_b",
                _ => "liner_deck_a",
            };
            // Turned half way at most: its plates lie along the ship.
            let stand = Transform::from_xyz(at(i), 0.0, at(j)).with_rotation(turned(dice.unit() < 0.5));
            part(scenery, commands, parent, name, stand, false);
        }
    }
    for i in 0..tiles / 2 {
        let along = (i as f32 + 0.5) * TILE * 2.0 - half;
        for side in [1.0, -1.0] {
            let stand = Transform::from_xyz(side * half, 0.0, along).with_rotation(turned(side < 0.0));
            part(scenery, commands, parent, "liner_shoulder", stand, false);
        }
    }
    part(scenery, commands, parent, "liner_bow", Transform::from_xyz(0.0, 0.0, -half), false);
    part(scenery, commands, parent, "liner_stern", Transform::from_xyz(0.0, 0.0, half), false);
}

fn track(scenery: &mut Scenery, commands: &mut Commands, parent: Entity, lane: &Lane) {
    let (middle, size) = ((lane.min + lane.max) / 2.0, lane.max - lane.min);
    let tiles = (size.y / TILE).round() as i32;
    for i in 0..tiles {
        let along = middle.y + (i as f32 + 0.5 - tiles as f32 / 2.0) * TILE;
        part(scenery, commands, parent, "liner_track", Transform::from_xyz(middle.x, 0.0, along), false);
    }
    // Cold light runs to the bow, and warm light to the engines.
    let color = if lane.flow < 0.0 { Vec3::new(0.16, 0.62, 1.15) } else { Vec3::new(1.0, 0.43, 0.1) };
    let sheet = Rectangle::new(size.x, size.y).mesh().build().rotated_by(Quat::from_rotation_x(-PI / 2.0));
    commands.spawn((
        Mesh3d(scenery.workshop.meshes.add(sheet)),
        MeshMaterial3d(scenery.tracks.add(TrackMaterial { light: color.extend(lane.flow) })),
        // Just over the ties.
        Transform::from_xyz(middle.x, 0.2, middle.y),
        NotShadowCaster,
        NotShadowReceiver,
        ChildOf(parent),
    ));
}

/// Whether something that flies along z here would meet the ship, or whoever fights on it.
fn through_the_ship(x: f32, y: f32) -> bool {
    // Its tail fins stand higher than anybody can fly.
    let top = if (400.0..750.0).contains(&x.abs()) { 780.0 } else { 540.0 };
    x.abs() < 1_400.0 && y > -650.0 && y < top
}

/// Flat ribbons that lie along z and turn to the camera. streaks.wesl has the other end of this.
#[derive(Default)]
pub(super) struct Ribbons {
    points: Vec<Vec3>,
    /// -1 and 1 for its two sides, and 0 and 1 for its two ends.
    corners: Vec<Vec2>,
    /// How long and how wide it is.
    sizes: Vec<Vec2>,
    /// w is 1 for a star and 0 for what stays with the ship.
    colors: Vec<Vec4>,
}

impl Ribbons {
    pub(super) fn add(&mut self, at: Vec3, size: Vec2, color: Vec4) {
        for corner in [Vec2::new(-1.0, 0.0), Vec2::new(1.0, 0.0), Vec2::new(1.0, 1.0), Vec2::new(-1.0, 1.0)] {
            self.points.push(at);
            self.corners.push(corner);
            self.sizes.push(size);
            self.colors.push(color);
        }
    }

    fn stars(&mut self) {
        const COUNT: usize = 24_000;
        let mut dice = Dice(77);
        while self.points.len() < COUNT * 4 {
            // As many between 1 and 2 km off as between 10 and 20.
            let off = 600.0 * (dice.unit() * 40.0_f32.ln()).exp();
            let (sin, cos) = (dice.unit() * PI * 2.0).sin_cos();
            let (x, y) = (cos * off, sin * off);
            // Not through the ship, and not through where the fight is.
            if through_the_ship(x, y) {
                continue;
            }
            let z = dice.spread(12.0 * off);
            let bright = 0.26 + 0.95 * dice.unit().powi(5);
            let tint = Vec3::new(0.62, 0.8, 1.0).lerp(Vec3::new(1.0, 0.86, 0.7), dice.unit().powi(3));
            let long = dice.range(230.0, 520.0) * (off / 1_500.0).powf(0.8);
            let wide = off * dice.range(0.0007, 0.0013) * (0.7 + bright);
            self.add(Vec3::new(x, y, z), Vec2::new(long, wide), (tint * bright).extend(1.0));
        }
    }

    /// What the four engines leave behind, and a wide glow round it.
    fn plumes(&mut self, half: f32) {
        for (x, y, radius) in [(250.0, 190.0, 150.0), (690.0, 130.0, 170.0)] {
            for side in [-1.0, 1.0] {
                let at = Vec3::new(side * x, y, half + 1_880.0);
                self.add(at, Vec2::new(5_200.0, radius), Vec4::new(2.6, 2.1, 1.7, 0.0));
                self.add(at, Vec2::new(11_000.0, radius * 2.4), Vec4::new(0.7, 0.32, 0.12, 0.0));
            }
        }
    }

    pub(super) fn mesh(self) -> Mesh {
        let quads = self.points.len() as u32 / 4;
        let corners = (0..quads).flat_map(|quad| [0, 1, 2, 0, 2, 3].map(|corner| quad * 4 + corner));
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![Vec3::Y; self.points.len()])
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.points)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.corners)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, self.sizes)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
            .with_inserted_indices(Indices::U32(corners.collect()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A star in the middle of a fight would look like a shot.
    #[test]
    fn no_star_flies_through_the_fight() {
        let mut ribbons = Ribbons::default();
        ribbons.stars();
        assert!(ribbons.points.iter().all(|at| at.x.abs() > 1_000.0 || at.y < 0.0 || at.y > 450.0));
    }
}
