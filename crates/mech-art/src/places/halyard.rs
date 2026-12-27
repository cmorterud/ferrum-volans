//! One arm of a space station over the night side of a planet, and what becomes of both once the arm is cut off. The
//! simulation says what is cut and what has broken away, and everything here follows from that.
//!
//! The arm stands still. The rest of the station is what drifts away, and the sky is what turns.

use super::{Backdrop, Picture, Scenery, drift::Hulk, gravamen::put};
use crate::{
    fx::Dice,
    heavens, shadows,
    surfaces::{Kind, Textures, lit, works},
};
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    light::{CascadeShadowConfigBuilder, GeneratedEnvironmentMapLight, NotShadowCaster, NotShadowReceiver},
    mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError},
    shader::ShaderRef,
};
use std::f32::consts::PI;

/// The planet by night, and a grain for what is molten.
pub(super) const PICTURES: [Picture; 2] = [("night.jpg", Kind::Numbers), ("descent.jpg", Kind::Numbers)];

/// Low over the edge of the planet, ahead and to the left of whoever flies in.
pub fn sun() -> Vec3 {
    Vec3::new(-0.74, 0.33, -0.56).normalize()
}

/// Toward the middle of the planet: below, and a little ahead.
fn planet() -> Vec3 {
    Vec3::new(0.16, -0.9, -0.36).normalize()
}

/// The sine of half its width.
const PLANET: f32 = 0.915;
/// How bright the sun is.
const SUN: f32 = 15_000.0;

/// A line that a blade can cut along: its two ends on the wall, and the way out of that.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seam {
    pub from: Vec3,
    pub to: Vec3,
    pub out: Vec3,
    /// Whether it is a leg of the long line, which can be seen on the hull before it is cut.
    pub leg: bool,
    /// Which side the next leg bends to at its end: -1 or 1, or 0 if it goes there by itself.
    pub bend: f32,
}

/// How many parts a line is cut in.
pub const PARTS: usize = 64;

/// How far the station is cut apart. The game says so in every frame.
#[derive(Resource, Clone, Debug, Default)]
pub struct Rending {
    /// For each line, how many seconds ago each part of it was cut. Less than 0 for one that wasn't, and far less for one
    /// that isn't there any more.
    pub cut: Vec<[f32; PARTS]>,
    /// Seconds since the arm came free.
    pub parted: Option<f32>,
    /// Seconds since each of the sections broke away.
    pub gone: Vec<Option<f32>>,
    /// Seconds since all that is left of the arm began to go at once. What goes then goes harder.
    pub ends: Option<f32>,
    /// The first of the sections that stay with the rest of the station.
    pub stays: usize,
}

impl Rending {
    /// How far the station has drifted from the arm, and how it has turned, as seen from there.
    pub fn station(&self) -> Transform {
        let Some(t) = self.parted else { return Transform::IDENTITY };
        // It tears loose with a jerk, and then it is only slow.
        let way = Vec3::new(0.05, -0.1, -1.0) * (17.0 * t + 0.5 * t * t + 80.0 * (1.0 - (-t * 0.8).exp()));
        let turn = Quat::from_scaled_axis(Vec3::new(-0.0042, 0.0016, 0.003) * t * (t / (t + 4.0)));
        let neck = Vec3::new(0.0, LEVEL, -300.0);
        self.left_behind(Transform { translation: neck + way - turn * neck, rotation: turn, ..default() }, t)
    }

    /// How far the sky has turned.
    pub fn sky(&self) -> Quat {
        let t = self.parted.unwrap_or_default();
        self.rolled(0.0) * Quat::from_axis_angle(Vec3::new(0.86, 0.12, 0.5).normalize(), 0.011 * t * (t / (t + 9.0)))
    }

    /// How far everything else has gone round the arm so many seconds ago. It is the arm that rolls over, half a turn each
    /// time that one of these pieces tears off it, but whoever is on it sees all the rest go round.
    pub fn rolled(&self, ago: f32) -> Quat {
        let turned = |pair: &usize| {
            let since = self.gone.get(pair * 2).copied().flatten()?;
            // In the end all of them go.
            let own = self.ends.is_none_or(|ends| since > ends);
            let part = ((since - ago - ROLLS.0) / ROLLS.1).clamp(0.0, 1.0);
            own.then_some(part * part * (3.0 - 2.0 * part))
        };
        let turns: f32 = TIPS_IT.iter().filter_map(turned).sum();
        Quat::from_axis_angle(ROUND, turns * PI)
    }

    /// How fast that is right now, in radians a second about the arm.
    pub fn rolls(&self) -> Vec3 {
        const STEP: f32 = 0.05;
        (self.rolled(0.0) * self.rolled(STEP).inverse()).to_scaled_axis() / STEP
    }

    /// Where something is by now that has drifted freely for so long, with the arm rolling meanwhile.
    pub fn left_behind(&self, at: Transform, seconds: f32) -> Transform {
        let turn = self.rolled(0.0) * self.rolled(seconds).inverse();
        let axis = Vec3::Y * LEVEL;
        Transform { translation: axis + turn * (at.translation - axis), rotation: turn * at.rotation, ..at }
    }
}

/// The pieces that the arm rolls over with when they go.
const TIPS_IT: [usize; 2] = [0, 3];
/// How long after that it begins to, and how long that takes.
const ROLLS: (f32, f32) = (0.5, 8.0);
/// What it rolls about, which is almost its own axis.
const ROUND: Vec3 = Vec3::new(0.0, 0.0, 1.0);

/// The height of the arm's axis, as in crates/mech-sim/src/places/halyard.rs.
const LEVEL: f32 = 1_500.0;

pub(super) fn paint(name: &str, t: &Textures) -> Option<StandardMaterial> {
    Some(match name {
        "yard" => works(t, Vec3::new(0.43, 0.45, 0.47), 0.56, 0.12),
        "yard_dark" => works(t, Vec3::new(0.062, 0.068, 0.078), 0.6, 0.55),
        "yard_pale" => works(t, Vec3::new(0.74, 0.73, 0.69), 0.5, 0.08),
        "yard_trim" => works(t, Vec3::new(0.6, 0.27, 0.12), 0.42, 0.75),
        "yard_cell" => works(t, Vec3::new(0.012, 0.022, 0.06), 0.24, 0.6),
        "yard_lit" => lit(Vec3::new(2.6, 1.75, 0.86)),
        "yard_glow" => lit(Vec3::new(0.7, 2.1, 3.0)),
        "yard_hot" => lit(Vec3::new(10.0, 3.0, 0.62)),
        "yard_ember" => lit(Vec3::new(2.4, 0.38, 0.04)),
        _ => return None,
    })
}

/// Matches `Night` in halyard.wesl.
#[derive(ShaderType, Debug, Clone, Default)]
struct Night {
    sun: Vec4,
    planet: Vec4,
    turned: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct NightMaterial {
    #[uniform(0)]
    night: Night,
    #[texture(1, dimension = "cube")]
    #[sampler(2)]
    stars: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    land: Handle<Image>,
}

impl Material for NightMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/halyard.wesl".into()
    }
    /// As for [`heavens::HeavensMaterial`]: after everything solid, and behind it.
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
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

/// Matches `Rend` in rend.wesl.
#[derive(ShaderType, Debug, Clone)]
struct Rend {
    sun: Vec4,
    size: Vec4,
    line: Vec4,
    cut: [Vec4; PARTS / 4],
}

/// The trench along one of the lines.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct RendMaterial {
    #[uniform(0)]
    rend: Rend,
    #[texture(1)]
    #[sampler(2)]
    maps: Handle<Image>,
}

impl Material for RendMaterial {
    fn vertex_shader() -> ShaderRef {
        "embedded://mech_art/shaders/rend.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/rend.wesl".into()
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

/// Everything of one section of the arm or the neck.
#[derive(Component, Clone, Copy)]
pub(crate) struct Piece {
    section: usize,
    home: Transform,
    /// Which side of the arm it is on, -1 or 1, or 0 for what goes round it.
    side: f32,
}

/// What stays with the station and isn't one of the sections.
#[derive(Component, Clone, Copy)]
pub struct Moored(pub Transform);

/// The trench along a line, by the line's place in the list, and whether that is a leg of the long one.
#[derive(Component, Clone, Copy)]
pub(crate) struct Trench {
    line: usize,
    leg: bool,
}

/// The sun, and what the planet throws back.
#[derive(Component)]
pub(crate) struct Shines(Vec3);

/// The sky, which turns once the arm is free.
#[derive(Resource)]
struct Turning(Handle<NightMaterial>);

pub(crate) fn materials(app: &mut App) {
    app.add_plugins((MaterialPlugin::<NightMaterial>::default(), MaterialPlugin::<RendMaterial>::default()))
        .init_resource::<Rending>()
        .add_systems(Update, (drift, tear, turn).run_if(resource_exists::<Turning>));
}

pub(super) fn raise(scenery: &mut Scenery, commands: &mut Commands, parent: Entity, arena: &super::Arena) -> Backdrop {
    let sky = scenery.night.add(NightMaterial {
        night: Night { sun: sun().extend(0.0), planet: planet().extend(PLANET), turned: Quat::IDENTITY.into() },
        stars: scenery.sky.stars(),
        land: scenery.workshop.models.textures.own("night.jpg"),
    });
    heavens::spawn(commands, parent, &mut scenery.workshop.meshes, sky.clone());
    commands.insert_resource(Turning(sky));
    lights(commands, parent);
    for (index, section) in arena.sections.iter().enumerate() {
        let middles = section.blocks.iter().map(|(min, max)| section.at.transform_point((min + max) / 2.0).x);
        let middle = middles.sum::<f32>() / section.blocks.len().max(1) as f32;
        let side = if middle.abs() < 40.0 { 0.0 } else { middle.signum() };
        put(scenery, commands, parent, section.name, section.at, |piece| {
            piece.insert(Piece { section: index, home: section.at, side });
        });
    }
    for Hulk { name, at } in arena.hulks.iter().chain(&beyond()) {
        put(scenery, commands, parent, name, *at, |piece| {
            piece.insert(Moored(*at));
        });
    }
    let maps = scenery.workshop.models.textures.own("descent.jpg");
    for (index, seam) in arena.seams.iter().enumerate() {
        // Half the width of the strip and of the cut, and how deep that is.
        let (strip, wide, deep) = if seam.leg { (15.6, 7.0, 30.0) } else { (24.0, 8.5, 26.0) };
        let long = seam.from.distance(seam.to);
        let paint = scenery.rend.add(RendMaterial {
            rend: Rend {
                sun: sun().extend(3.0),
                size: Vec4::new(long, strip, wide, deep),
                line: Vec4::new(f32::from(u8::from(seam.leg)), seam.bend, 0.0, 0.0),
                cut: [Vec4::splat(-1.0); PARTS / 4],
            },
            maps: maps.clone(),
        });
        commands.spawn((
            Trench { line: index, leg: seam.leg },
            Mesh3d(scenery.workshop.meshes.add(strip_of(long, strip))),
            MeshMaterial3d(paint),
            // Its x goes along the line, and its y out of the wall.
            Transform::from_translation(seam.from).with_rotation(Quat::from_mat3(&Mat3::from_cols(
                (seam.to - seam.from).normalize(),
                seam.out,
                (seam.to - seam.from).normalize().cross(seam.out),
            ))),
            // The shader lifts it.
            NoFrustumCulling,
            NotShadowCaster,
            NotShadowReceiver,
            ChildOf(parent),
        ));
    }

    let probe = heavens::probe(|way| {
        let down = way.dot(planet());
        // Dawn along the edge of the planet on the sun's side, and little from anywhere else.
        let edge = (1.0 - (down - 0.4).abs() * 5.0).max(0.0) * (0.35 + 0.65 * way.dot(sun())).max(0.0);
        let dawn = Vec3::new(0.62, 0.5, 0.52) * edge;
        let ground = Vec3::new(0.03, 0.04, 0.062) * ((down - 0.3) / 0.5).clamp(0.0, 1.0);
        let sun = Vec3::new(1.0, 0.82, 0.62) * way.dot(sun()).max(0.0).powi(16);
        Vec3::splat(0.014) + ground + dawn + sun
    });
    Backdrop {
        stars: None,
        light: GeneratedEnvironmentMapLight { environment_map: scenery.images.add(probe), intensity: 4_200.0, ..default() },
        // Hardly any. It makes what is far look far.
        haze: Some(DistanceFog {
            color: Color::linear_rgb(0.012, 0.02, 0.04),
            directional_light_color: Color::linear_rgb(0.16, 0.09, 0.05),
            directional_light_exponent: 7.0,
            falloff: FogFalloff::Exponential { density: 0.000_06 },
        }),
    }
}

/// The other arm, beyond the hub, that nobody gets to.
fn beyond() -> Vec<Hulk> {
    const LONG: f32 = 480.0;
    let mut all = Vec::new();
    let names = ["yard", "wing", "reach", "reach", "wing", "yard"];
    for (index, name) in names.into_iter().enumerate() {
        let z = -2_090.0 - LONG * (index as f32 + 0.5);
        for (name, turn) in [(name, 0.0), (names[(index + 3) % names.len()], PI)] {
            let at = Transform::from_xyz(0.0, LEVEL, z).with_rotation(Quat::from_rotation_y(turn));
            all.push(Hulk { name, at });
        }
    }
    all
}

/// A strip along x with its middle on it. The first two numbers of a corner are metres along and to the side.
fn strip_of(long: f32, wide: f32) -> Mesh {
    /// Across, closer together where the lips are.
    const ACROSS: [f32; 13] = [-1.0, -0.72, -0.52, -0.4, -0.3, -0.2, 0.0, 0.2, 0.3, 0.4, 0.52, 0.72, 1.0];
    let steps = (long / 6.0).ceil() as u32;
    let across = ACROSS.len() as u32;
    let (mut points, mut uvs, mut index) = (Vec::new(), Vec::new(), Vec::new());
    for step in 0..=steps {
        let along = long * step as f32 / steps as f32;
        for (column, side) in ACROSS.into_iter().enumerate() {
            points.push(Vec3::new(along, 0.0, side * wide));
            uvs.push(Vec2::new(along, side * wide));
            if step > 0 && column > 0 {
                let here = step * across + column as u32;
                index.extend([here, here - 1, here - across, here - 1, here - across - 1, here - across]);
            }
        }
    }
    let count = points.len();
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![Vec3::Y; count])
        .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, vec![Vec4::new(1.0, 0.0, 0.0, 1.0); count])
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_indices(Indices::U32(index))
}

fn lights(commands: &mut Commands, parent: Entity) {
    commands.spawn((
        Shines(sun()),
        DirectionalLight { color: Color::srgb(1.0, 0.89, 0.76), illuminance: SUN, shadow_maps_enabled: true, ..default() },
        CascadeShadowConfigBuilder { num_cascades: 4, first_cascade_far_bound: 45.0, maximum_distance: 2_400.0, ..default() }
            .build(),
        shadows::layers(),
        Transform::default().looking_to(-sun(), Vec3::Y),
        ChildOf(parent),
    ));
    // What comes from behind: the moon, and what the clouds by night throw back of it.
    let moon = Vec3::new(0.5, -0.25, 0.8).normalize();
    commands.spawn((
        Shines(moon),
        DirectionalLight { color: Color::srgb(0.56, 0.7, 1.0), illuminance: 1_900.0, ..default() },
        Transform::default().looking_to(-moon, Vec3::Y),
        ChildOf(parent),
    ));
}

// As it comes apart ------------------------------------------------------------------------------

/// Seconds after which a piece of the arm is too far away to be drawn.
const LOST: f32 = 50.0;
/// How much harder the last of it goes.
const HARD: f32 = 2.3;

/// Where a piece of the arm has got to, so many seconds after it broke away.
fn adrift(piece: &Piece, t: f32, hard: f32) -> Transform {
    let mut dice = Dice(piece.section as u32 * 41 + 3);
    let side = if piece.side == 0.0 { dice.spread(0.6) } else { piece.side };
    let push = Vec3::new(side * dice.range(16.0, 30.0), dice.range(-18.0, 10.0), dice.range(4.0, 16.0)) * hard;
    let pull = Vec3::new(side * 0.8, -0.5, 1.3);
    let spin = (dice.ball() * 0.05 + Vec3::new(0.02, side * 0.05, side * -0.09)) * hard.sqrt();
    let turn = Quat::from_scaled_axis(spin * t * (t / (t + 2.0)));
    let home = piece.home;
    // Halves turn about themselves and not about the line between them.
    let own = home.rotation * Vec3::X * 110.0;
    let middle = home.translation + if piece.side == 0.0 { Vec3::ZERO } else { own };
    let at = middle + push * t + pull * t * t / 2.0;
    Transform { translation: at + turn * (home.translation - middle), rotation: turn * home.rotation, ..home }
}

fn drift(
    rending: Res<Rending>,
    mut pieces: Query<(&Piece, &mut Transform, &mut Visibility), Without<Moored>>,
    mut moored: Query<(&Moored, &mut Transform), Without<Piece>>,
) {
    let station = rending.station();
    let stays = if rending.stays == 0 { usize::MAX } else { rending.stays };
    for (piece, mut place, mut visibility) in &mut pieces {
        let gone = rending.gone.get(piece.section).copied().flatten();
        let at = match gone {
            _ if piece.section >= stays => station * piece.home,
            Some(seconds) => {
                let last = rending.ends.is_some_and(|ends| seconds < ends);
                rending.left_behind(adrift(piece, seconds.min(LOST), if last { HARD } else { 1.0 }), seconds)
            }
            None => piece.home,
        };
        place.set_if_neq(at);
        let lost = piece.section < stays && gone.is_some_and(|seconds| seconds >= LOST);
        visibility.set_if_neq(if lost { Visibility::Hidden } else { Visibility::Inherited });
    }
    for (moored, mut place) in &mut moored {
        place.set_if_neq(station * moored.0);
    }
}

/// Tells the trenches how long ago each part of them was cut.
fn tear(
    rending: Res<Rending>,
    mut paints: ResMut<Assets<RendMaterial>>,
    mut trenches: Query<(&Trench, &MeshMaterial3d<RendMaterial>, &mut Visibility)>,
) {
    for (trench, paint, mut visibility) in &mut trenches {
        let cut = rending.cut.get(trench.line);
        // Nothing holds together any more what the four round the neck were in.
        let there = (trench.leg || rending.parted.is_none())
            && cut.is_some_and(|cut| cut.iter().any(|age| *age >= 0.0 || trench.leg && *age > -2.0));
        visibility.set_if_neq(if there { Visibility::Inherited } else { Visibility::Hidden });
        if let (true, Some(cut), Some(mut paint)) = (there, cut, paints.get_mut(&paint.0)) {
            for (all, own) in paint.rend.cut.iter_mut().zip(cut.as_chunks::<4>().0) {
                *all = Vec4::from_array(*own);
            }
        }
    }
}

/// The sky goes round the arm, and the light with it.
fn turn(
    rending: Res<Rending>,
    turning: Res<Turning>,
    mut skies: ResMut<Assets<NightMaterial>>,
    mut lights: Query<(&Shines, &mut Transform)>,
    mut around: Query<&mut GeneratedEnvironmentMapLight, crate::voyage::Main>,
) {
    if lights.is_empty() {
        return;
    }
    let sky = rending.sky();
    if skies.get(&turning.0).is_some_and(|there| there.night.turned != Vec4::from(sky))
        && let Some(mut there) = skies.get_mut(&turning.0)
    {
        there.night.turned = sky.into();
    }
    for (shines, mut place) in &mut lights {
        place.set_if_neq(Transform::default().looking_to(-(sky * shines.0), Vec3::Y));
    }
    for mut light in &mut around {
        if light.rotation != sky {
            light.rotation = sky;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_station_leaves_and_the_sky_turns_slowly() {
        let at = |seconds| Rending { parted: Some(seconds), ..default() };
        assert_eq!(at(0.0).station().translation, Vec3::ZERO);
        let mut last = 0.0;
        for second in 1..120 {
            let far = -at(second as f32).station().transform_point(Vec3::new(0.0, LEVEL, -300.0)).z;
            assert!(far > last, "it never comes back");
            last = far;
        }
        assert!((3_000.0..12_000.0).contains(&last), "{last}");
        assert!(at(110.0).sky().angle_between(Quat::IDENTITY) < 1.4);
    }

    #[test]
    fn the_arm_rolls_over_when_its_crown_goes_and_the_planet_is_above_it() {
        let after =
            |seconds: f32| Rending { parted: Some(17.0 + seconds), gone: vec![Some(seconds), Some(seconds), None], ..default() };
        assert!((after(0.0).sky() * planet()).y < -0.8 && (after(9.0).sky() * planet()).y > 0.8);
        assert_eq!(after(0.2).rolls(), Vec3::ZERO);
        assert!((0.4..0.8).contains(&after(4.5).rolls().length()), "{}", after(4.5).rolls());
        // The station is still where it was, but the arm sees it from its other side.
        let hub = Vec3::new(0.0, LEVEL + 400.0, -1_440.0);
        assert!(after(9.0).station().transform_point(hub).y < LEVEL);
        // Nothing of that comes of what goes to pieces in the end.
        let ends = Rending { ends: Some(12.0), ..after(9.0) };
        assert_eq!(ends.rolls(), Vec3::ZERO);
    }
}
