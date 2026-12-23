//! The star forge. A foundry on a platform in open space, so near a red star that it fills a third
//! of the sky. Molten channels cut through the deck, and light up as the wave of a pour runs by.

use super::{Backdrop, Block, Picture, Scenery};
use crate::{
    fx::Dice,
    heavens,
    models::block_name,
    shadows,
    surfaces::{ColonyMaterial, Kind, Textures},
};
use bevy::{
    asset::RenderAssetUsages,
    light::{CascadeShadowConfigBuilder, GeneratedEnvironmentMapLight, NotShadowCaster, NotShadowReceiver},
    mesh::{Indices, MeshTag, PrimitiveTopology},
    platform::collections::HashMap,
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};
use std::f32::consts::PI;

/// Toward the star. It stands over the far end, so both sides fight across its light.
pub fn sun() -> Vec3 {
    Vec3::new(0.34, 0.42, -1.0).normalize()
}

/// Half the star's width, in radians.
const STAR: f32 = 0.6;
/// The picture that everything hot is made of.
const FIRE: &str = "fire.png";
/// What only this place needs.
pub(super) const PICTURES: [Picture; 1] = [(FIRE, Kind::Numbers)];
/// The metal lies this far over the deck, which is not quite flat.
const SHEET: f32 = 0.35;
/// The ladle is two blocks and one model.
const NO_MODEL: Vec3 = Vec3::new(84.0, 120.0, 120.0);

/// A stretch of molten metal in the ground.
#[derive(Clone, Copy, Debug)]
pub struct Melt {
    /// Seen from above: x and z.
    pub min: Vec2,
    pub max: Vec2,
    pub level: f32,
    /// Where the metal comes in, and how far that is from the ladle along the channels.
    pub source: Vec2,
    pub begins: f32,
}

impl Melt {
    fn holds(&self, at: Vec2) -> bool {
        at.cmpgt(self.min).all() && at.cmplt(self.max).all()
    }

    /// Which way the metal runs. In the pool it runs every way.
    fn way(&self) -> Option<Vec2> {
        let (size, middle) = (self.max - self.min, (self.min + self.max) / 2.0);
        if self.min.cmplt(Vec2::ZERO).all() && self.max.cmpgt(Vec2::ZERO).all() {
            None
        } else if size.x > size.y {
            Some(Vec2::X * (middle.x - self.source.x).signum())
        } else {
            Some(Vec2::Y * (middle.y - self.source.y).signum())
        }
    }
}

/// What the ladle is doing. The game says so in every frame.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct Pour {
    /// From 0 to 1 while it gets ready.
    pub glows: f32,
    /// From 0 to 1 while the metal falls.
    pub falls: Option<f32>,
    /// How far down the channels the front of the wave has come.
    pub wave: Option<f32>,
}

/// The channels, whose shader has to know where the wave is.
#[derive(Component)]
pub struct Channels;

/// What falls out of the ladle, from its top.
#[derive(Component)]
pub struct Stream;

/// One flame of the wave.
#[derive(Component)]
pub struct Flame {
    way: Vec2,
    source: Vec2,
    begins: f32,
    ends: f32,
    /// How far behind the front it burns, and how far to one side of the middle.
    behind: f32,
    aside: f32,
}

/// A flame that turns to the camera, and stays where it is.
#[derive(Component)]
pub struct Burner {
    /// It only burns while the metal falls.
    splash: bool,
}

/// Matches `Forge` in forge.wesl.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct StarMaterial {
    #[uniform(0)]
    star: Vec4,
    #[texture(1, dimension = "cube")]
    #[sampler(2)]
    stars: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    fire: Handle<Image>,
}

impl Material for StarMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/star.wesl".into()
    }
    /// As for the other skies: drawn last, behind everything.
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

/// Which hot thing a [`HeatMaterial`] is, as melt.wesl has it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Hot {
    Sheet = 0,
    Glow = 1,
    Stream = 2,
    Flame = 3,
}

/// Everything here that gives off its own light and moves.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct HeatMaterial {
    #[uniform(0)]
    kind: Vec4,
    #[texture(1)]
    #[sampler(2)]
    fire: Handle<Image>,
    alpha: AlphaMode,
}

impl HeatMaterial {
    fn new(kind: Hot, fire: &Handle<Image>) -> Self {
        let alpha = if matches!(kind, Hot::Glow | Hot::Flame) { AlphaMode::Add } else { AlphaMode::Opaque };
        Self { kind: Vec4::new(kind as u32 as f32, 0.0, 0.0, 0.0), fire: fire.clone(), alpha }
    }
}

impl Material for HeatMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/melt.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        self.alpha
    }
    fn enable_shadows() -> bool {
        false
    }
}

/// What art/blender/forge.py calls the part of the works for a block of this size.
pub fn part_name(size: Vec3) -> Option<String> {
    (size.distance(NO_MODEL) > 1.0).then(|| format!("forge_{}x{}x{}", size.x.round(), size.z.round(), size.y.round()))
}

/// The forge's own paints.
pub(super) fn paint(name: &str, t: &Textures) -> Option<StandardMaterial> {
    use crate::surfaces::{lit, works};
    Some(match name {
        "soot" => works(t, Vec3::new(0.17, 0.155, 0.15), 0.78, 0.5),
        "soot_dark" => works(t, Vec3::new(0.065, 0.06, 0.062), 0.72, 0.6),
        "brick" => works(t, Vec3::new(0.27, 0.11, 0.065), 0.9, 0.05),
        "molten" => lit(Vec3::new(5.0, 1.15, 0.13)),
        "ember" => lit(Vec3::new(1.5, 0.2, 0.02)),
        _ => return None,
    })
}

/// What a colony building's paint has become in the smoke.
fn smoked(slot: &str) -> &str {
    match slot {
        "hull" | "bone" => "soot",
        "hull_dark" | "dark" => "soot_dark",
        "accent" => "brick",
        "sensor" => "lamp",
        slot => slot,
    }
}

pub(super) fn raise(
    scenery: &mut Scenery,
    commands: &mut Commands,
    parent: Entity,
    half: f32,
    blocks: &[Block],
    melts: &[Melt],
) -> Backdrop {
    let fire = scenery.workshop.models.textures.own(FIRE);
    let star = scenery.star.add(StarMaterial { star: sun().extend(STAR), stars: scenery.sky.stars(), fire: fire.clone() });
    heavens::spawn(commands, parent, &mut scenery.workshop.meshes, star);
    lights(commands, parent);

    let hot = [Hot::Sheet, Hot::Glow, Hot::Stream, Hot::Flame].map(|kind| scenery.heat.add(HeatMaterial::new(kind, &fire)));
    let mut site = Site { scenery, commands, parent, paints: HashMap::default(), hot };
    for block in blocks {
        site.block(block);
    }
    site.platform(half);
    site.channels(melts);
    site.wave(melts);
    site.ladle();
    for block in blocks {
        let size = block.size();
        // Chimneys, and the throats of the furnaces.
        let wide = if size.x == 26.0 && size.z == 26.0 {
            20.0
        } else if size == Vec3::new(36.0, 46.0, 36.0) {
            26.0
        } else {
            continue;
        };
        let foot = block.stand().translation + Vec3::Y * (size.y - 1.5);
        site.flame(foot, Vec2::new(wide, wide * 1.9), Burner { splash: false });
    }

    let probe = heavens::probe(|way| {
        let toward = |to: Vec3, wide: f32| ((way.dot(to) - wide) / (1.0 - wide)).clamp(0.0, 1.0);
        let star = Vec3::new(1.0, 0.33, 0.07) * toward(sun(), 0.8).sqrt() * 0.95;
        let halo = Vec3::new(0.3, 0.085, 0.03) * toward(sun(), 0.1);
        let ground = Vec3::new(0.14, 0.05, 0.022) * (-way.y * 4.0).clamp(0.0, 1.0);
        Vec3::new(0.022, 0.026, 0.038) + (star + halo) * (1.0 + way.y * 5.0).clamp(0.0, 1.0) + ground
    });
    Backdrop {
        stars: None,
        light: GeneratedEnvironmentMapLight { environment_map: scenery.images.add(probe), intensity: 3000.0, ..default() },
        // One color all round. The engine takes a light's part out of the haze where its shadow falls, and what stands
        // against the star is dark up to where the shadows end and red behind it.
        haze: Some(DistanceFog {
            color: Color::linear_rgb(0.062, 0.021, 0.011),
            falloff: FogFalloff::Exponential { density: 0.00022 },
            ..default()
        }),
    }
}

fn lights(commands: &mut Commands, parent: Entity) {
    commands.spawn((
        DirectionalLight { color: Color::srgb(1.0, 0.6, 0.33), illuminance: 13_000.0, shadow_maps_enabled: true, ..default() },
        CascadeShadowConfigBuilder { num_cascades: 4, first_cascade_far_bound: 45.0, maximum_distance: 1500.0, ..default() }
            .build(),
        shadows::layers(),
        Transform::default().looking_to(-sun(), Vec3::Y),
        ChildOf(parent),
    ));
    // Cold light from the other side, to read a mech by when it stands against the star.
    commands.spawn((
        DirectionalLight { color: Color::srgb(0.5, 0.64, 1.0), illuminance: 3_000.0, ..default() },
        Transform::default().looking_to(-Vec3::new(-0.6, 0.5, 0.7), Vec3::Y),
        ChildOf(parent),
    ));
    // The pool lights the feet of the towers and the belly of the ladle.
    commands.spawn((
        PointLight { color: Color::srgb(1.0, 0.42, 0.13), intensity: 2.2e8, range: 230.0, radius: 20.0, ..default() },
        Transform::from_xyz(0.0, 34.0, 0.0),
        ChildOf(parent),
    ));
}

/// Triangles gathered into one mesh: places, and two pairs of numbers for the shader.
#[derive(Default)]
struct Flat {
    positions: Vec<Vec3>,
    /// How far across the middle line and how far along from the ladle, in metres.
    course: Vec<Vec2>,
    /// The way it runs, as an angle, and half the channel's width.
    bed: Vec<Vec2>,
    indices: Vec<u32>,
}

impl Flat {
    fn corner(&mut self, at: Vec2, level: f32, course: Vec2, bed: Vec2) -> u32 {
        self.positions.push(Vec3::new(at.x, level, at.y));
        self.course.push(course);
        self.bed.push(bed);
        self.positions.len() as u32 - 1
    }

    /// It faces up, whichever way round it is given.
    fn triangle(&mut self, corners: [u32; 3]) {
        let [a, b, c] = corners.map(|corner| self.positions[corner as usize]);
        let up = (b - a).cross(c - a).y > 0.0;
        self.indices.extend(if up { corners } else { [corners[0], corners[2], corners[1]] });
    }

    fn mesh(self) -> Mesh {
        let normals = vec![Vec3::Y; self.positions.len()];
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.course)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, self.bed)
            .with_inserted_indices(Indices::U32(self.indices))
    }
}

/// A straight stretch of a channel's edge that no other channel joins: its ends, and the way out.
struct Edge {
    from: Vec2,
    to: Vec2,
    out: Vec2,
}

fn edges(melts: &[Melt]) -> Vec<Edge> {
    /// Where channels meet is always at a multiple of this.
    const STEP: f32 = 10.0;
    let mut edges: Vec<Edge> = Vec::new();
    for melt in melts {
        let (a, b) = (melt.min, melt.max);
        let sides = [
            (Vec2::new(a.x, b.y), Vec2::X, Vec2::Y),
            (Vec2::new(a.x, a.y), Vec2::X, Vec2::NEG_Y),
            (Vec2::new(b.x, a.y), Vec2::Y, Vec2::X),
            (Vec2::new(a.x, a.y), Vec2::Y, Vec2::NEG_X),
        ];
        for (corner, along, out) in sides {
            let mut joined = true;
            for step in 0..((b - a).dot(along) / STEP).round() as u32 {
                let from = corner + along * step as f32 * STEP;
                let open = melts.iter().any(|other| other.holds(from + along * STEP / 2.0 + out));
                match edges.last_mut() {
                    _ if open => {}
                    Some(last) if !joined => last.to = from + along * STEP,
                    _ => edges.push(Edge { from, to: from + along * STEP, out }),
                }
                joined = open;
            }
        }
    }
    edges
}

/// Everything it takes to put the works up.
struct Site<'a, 'b, 'c, 'd> {
    scenery: &'a mut Scenery<'b>,
    commands: &'a mut Commands<'c, 'd>,
    parent: Entity,
    paints: HashMap<String, Handle<ColonyMaterial>>,
    hot: [Handle<HeatMaterial>; 4],
}

impl Site<'_, '_, '_, '_> {
    fn paint(&mut self, slot: &str) -> Handle<ColonyMaterial> {
        self.paints.entry(slot.to_string()).or_insert_with(|| self.scenery.workshop.paint(slot)).clone()
    }

    /// A piece of the works, or one of the colony's black from smoke, and whether there is one.
    fn piece(&mut self, name: &str, stand: Transform, far: bool) -> bool {
        let own = self.scenery.workshop.pieces(name);
        let smoky = own.is_none();
        let Some(pieces) = own.or_else(|| self.scenery.workshop.colony_pieces(name)) else { return false };
        for (mesh, slot) in pieces {
            let slot = if smoky { smoked(&slot) } else { &slot };
            let paint = self.paint(slot);
            let mut piece = self.commands.spawn((Mesh3d(mesh), MeshMaterial3d(paint), stand, ChildOf(self.parent)));
            if far || matches!(slot, "decal" | "lamp" | "heat" | "molten" | "ember") || name.starts_with("deck") {
                piece.insert(NotShadowCaster);
            }
            if far {
                piece.insert(NotShadowReceiver);
            }
        }
        true
    }

    fn block(&mut self, block: &Block) {
        let size = block.size();
        let Some(name) = part_name(size) else { return };
        if !self.piece(&name, block.stand(), false) && !self.piece(&block_name(size), block.stand(), false) {
            warn!("a block has no model, {name}. art/blender/forge.py makes them.");
        }
    }

    /// The deck, the wall round the edge of play, and what hangs beyond it.
    fn platform(&mut self, half: f32) {
        const TILE: f32 = 120.0;
        let mut dice = Dice(11);
        let turn = |quarters: i32| Quat::from_rotation_y(quarters as f32 * PI / 2.0);
        for i in -9..=9_i32 {
            for j in -9..=9_i32 {
                let kind = if (i * 3 + j * 5) % 7 == 0 { "deck_c" } else { "deck_a" };
                let stand = Transform::from_xyz(i as f32 * TILE, 0.0, j as f32 * TILE);
                self.piece(kind, stand.with_rotation(turn((dice.unit() * 4.0) as i32)), false);
            }
        }
        // The wall faces inward.
        const LONG: f32 = 125.0;
        for side in 0..4 {
            for i in -4..=4 {
                let at = turn(side) * Vec3::new(i as f32 * LONG, 0.0, half + 12.0);
                self.piece("rampart", Transform::from_translation(at).with_rotation(turn(side)), false);
            }
        }
        // Chimneys outside, too far to reach, and one of the towers now and then.
        for side in 0..4 {
            for i in -5..=5 {
                let name = ["forge_26x26x190", "tower_a", "forge_26x26x230", "tanks", "forge_26x26x170"][(i + 5) as usize % 5];
                let at = turn(side) * Vec3::new(i as f32 * 190.0 + dice.spread(50.0), 0.0, half + 78.0);
                self.piece(name, Transform::from_translation(at).with_rotation(turn((dice.unit() * 4.0) as i32)), true);
            }
        }
        // Mirrors that gather the star's light hang all round, and face it.
        for i in 0..16 {
            let round = i as f32 / 16.0 * PI * 2.0 + dice.spread(0.12);
            let out = dice.range(1_900.0, 3_600.0);
            let at = Vec3::new(round.cos() * out, dice.range(-140.0, 700.0), round.sin() * out);
            // Not across the star.
            if at.normalize().dot(sun()) > 0.75 {
                continue;
            }
            let to = (sun() - at.normalize() * 0.9).normalize();
            let stand = Transform::from_translation(at).looking_to(to, Vec3::Y).with_scale(Vec3::splat(dice.range(2.2, 4.4)));
            self.piece("mirror", stand, true);
        }
    }

    /// The metal itself, the kerbs along it, and its light on the deck.
    fn channels(&mut self, melts: &[Melt]) {
        /// How far out the light of the metal reaches over the deck.
        const REACH: f32 = 26.0;
        let ground: Vec<Melt> = melts.iter().copied().filter(|melt| melt.level == 0.0).collect();
        let mut sheet = Flat::default();
        for melt in &ground {
            let (a, b) = (melt.min, melt.max);
            let corners = [a, Vec2::new(b.x, a.y), b, Vec2::new(a.x, b.y)];
            let Some(way) = melt.way() else {
                // Out of the middle on every side.
                for (from, to) in (0..4).map(|i| (corners[i], corners[(i + 1) % 4])) {
                    let way = ((from + to) / 2.0).normalize();
                    let bed = Vec2::new(way.to_angle(), 1.0e4);
                    let corner = |sheet: &mut Flat, at: Vec2| sheet.corner(at, SHEET, Vec2::new(0.0, at.dot(way)), bed);
                    let triangle = [Vec2::ZERO, from, to].map(|at| corner(&mut sheet, at));
                    sheet.triangle(triangle);
                }
                continue;
            };
            let across = way.perp();
            let bed = Vec2::new(way.to_angle(), (b - a).dot(across).abs() / 2.0);
            let middle = (a + b) / 2.0;
            let [p, q, r, s] = corners.map(|at| {
                let course = Vec2::new((at - middle).dot(across), melt.begins + (at - melt.source).dot(way));
                sheet.corner(at, SHEET, course, bed)
            });
            sheet.triangle([p, q, r]);
            sheet.triangle([p, r, s]);
        }
        let mut glow = Flat::default();
        for Edge { from, to, out } in edges(&ground) {
            let (long, along) = ((to - from).length(), (to - from).normalize());
            let count = (long / 60.0).round().max(1.0);
            // The model's hot side is toward -z.
            let turn = Quat::from_rotation_y(out.x.atan2(out.y));
            for i in 0..count as u32 {
                let at = from + along * (i as f32 + 0.5) * long / count;
                let stand = Transform::from_xyz(at.x, 0.0, at.y).with_rotation(turn);
                self.piece("kerb", stand.with_scale(Vec3::new(long / count / 60.0, 1.0, 1.0)), false);
            }
            // As the light passes, so does the wave: how far along each end is.
            let far = |at: Vec2| {
                let inside = at - out + along * if at == from { 1.0 } else { -1.0 };
                let melt = ground.iter().find(|melt| melt.holds(inside)).unwrap_or(&ground[0]);
                melt.begins + melt.way().map_or(at.dot(out), |way| (at - melt.source).dot(way))
            };
            let bed = Vec2::new(0.0, REACH);
            let corners = [(from, 0.0), (to, 0.0), (to, REACH), (from, REACH)]
                .map(|(at, off)| glow.corner(at + out * off, 0.16, Vec2::new(off, far(at)), bed));
            glow.triangle([corners[0], corners[1], corners[2]]);
            glow.triangle([corners[0], corners[2], corners[3]]);
        }
        for (flat, hot) in [(sheet, Hot::Sheet), (glow, Hot::Glow)] {
            let mesh = self.scenery.workshop.meshes.add(flat.mesh());
            self.commands.spawn((
                Channels,
                Mesh3d(mesh),
                MeshMaterial3d(self.hot[hot as usize].clone()),
                MeshTag::new(0),
                Transform::default(),
                NotShadowCaster,
                NotShadowReceiver,
                ChildOf(self.parent),
            ));
        }
    }

    fn card(&mut self, foot: Vec3, size: Vec2, mark: impl Component) {
        let mesh = Rectangle::from_size(size).mesh().build().translated_by(Vec3::Y * size.y / 2.0);
        let mesh = self.scenery.workshop.meshes.add(mesh);
        self.commands.spawn((
            mark,
            Mesh3d(mesh),
            MeshMaterial3d(self.hot[Hot::Flame as usize].clone()),
            MeshTag::new(0),
            Visibility::Hidden,
            Transform::from_translation(foot),
            NotShadowCaster,
            NotShadowReceiver,
            ChildOf(self.parent),
        ));
    }

    fn flame(&mut self, foot: Vec3, size: Vec2, burner: Burner) {
        self.card(foot, size, burner);
    }

    /// The flames of the wave wait out of sight, a handful for each channel.
    fn wave(&mut self, melts: &[Melt]) {
        let mut dice = Dice(5);
        for melt in melts.iter().filter(|melt| melt.level == 0.0) {
            let Some(way) = melt.way() else { continue };
            let size = melt.max - melt.min;
            let (long, wide) = ((size * way).length(), (size * way.perp()).length());
            for row in 0..5 {
                for side in [-1.0, 1.0] {
                    let flame = Flame {
                        way,
                        source: melt.source,
                        begins: melt.begins,
                        ends: melt.begins + long,
                        behind: 6.0 + 22.0 * (row as f32 + if side < 0.0 { 0.0 } else { 0.5 }),
                        aside: side * wide * dice.range(0.18, 0.3),
                    };
                    let high = 40.0 - 3.0 * row as f32 + dice.spread(3.0);
                    self.card(Vec3::ZERO, Vec2::new(wide * 0.75, high), flame);
                }
            }
        }
    }

    /// What pours out of the ladle, and the fire round its foot.
    fn ladle(&mut self) {
        /// A little narrower than what burns.
        const RADIUS: f32 = 10.0;
        const HIGH: f32 = 112.0;
        let stream = Cylinder::new(RADIUS, HIGH).mesh().resolution(28).without_caps().build();
        // It hangs from its top, so that it can come down and run out.
        let stream = self.scenery.workshop.meshes.add(stream.translated_by(Vec3::NEG_Y * HIGH / 2.0));
        self.commands.spawn((
            Stream,
            Mesh3d(stream),
            MeshMaterial3d(self.hot[Hot::Stream as usize].clone()),
            MeshTag::new(0),
            Transform::from_xyz(0.0, HIGH, 0.0),
            NotShadowCaster,
            NotShadowReceiver,
            ChildOf(self.parent),
        ));
        for i in 0..5 {
            let (sin, cos) = (i as f32 / 5.0 * PI * 2.0).sin_cos();
            self.flame(Vec3::new(cos * 17.0, 0.0, sin * 17.0), Vec2::new(40.0, 44.0), Burner { splash: true });
        }
    }
}

/// Moves the wave and everything else that burns to where the pour has come.
pub fn burn(
    pour: Option<Res<Pour>>,
    camera: Single<&Transform, With<Camera3d>>,
    mut channels: Query<&mut MeshTag, (With<Channels>, Without<Flame>, Without<Burner>)>,
    mut stream: Query<&mut Transform, (With<Stream>, Without<Camera3d>)>,
    mut flames: Query<(&Flame, &mut Transform, &mut MeshTag, &mut Visibility), (Without<Camera3d>, Without<Stream>)>,
    mut burners: Query<
        (&Burner, &mut Transform, &mut MeshTag, &mut Visibility),
        (Without<Camera3d>, Without<Stream>, Without<Flame>),
    >,
) {
    let Some(pour) = pour else { return };
    // How much is coming down: it swells at once, and thins out at its end.
    let flow = pour.falls.map_or(0.0, |part| (part * 12.0).min(1.0) * ((1.0 - part) * 7.0).min(1.0));
    let state = tag(pour.wave.unwrap_or(0.0), pour.glows.max(flow));
    for mut tag in &mut channels {
        if tag.value != state {
            tag.value = state;
        }
    }
    for mut at in &mut stream {
        // Between pours it waits in the ladle's mouth, so that it is ready to be drawn when it is needed.
        let part = pour.falls.unwrap_or(0.0);
        let thick = 0.35 + 0.65 * flow;
        at.scale = Vec3::new(thick, (part * 12.0).clamp(0.01, 1.0), thick);
    }
    let face = |at: Vec3| {
        let away = camera.translation - at;
        Quat::from_rotation_y(away.x.atan2(away.z))
    };
    let show = |force: f32, at: &mut Transform, tag: &mut MeshTag, visibility: &mut Mut<Visibility>| {
        visibility.set_if_neq(if force > 0.01 { Visibility::Inherited } else { Visibility::Hidden });
        at.rotation = face(at.translation);
        tag.value = (force.clamp(0.0, 1.0) * 1023.0) as u32;
    };
    for (flame, mut at, mut tag, mut visibility) in &mut flames {
        let along = pour.wave.unwrap_or(0.0) - flame.behind;
        let force = if along > flame.begins && along < flame.ends {
            // It leaps up at the front and dies down behind.
            let near = ((along - flame.begins) / 14.0).min((flame.ends - along) / 14.0).min(1.0);
            near * (1.0 - flame.behind / 190.0)
        } else {
            0.0
        };
        let flat = flame.source + flame.way * (along - flame.begins) + flame.way.perp() * flame.aside;
        at.translation = Vec3::new(flat.x, 0.0, flat.y);
        show(force, &mut at, &mut tag, &mut visibility);
    }
    for (burner, mut at, mut tag, mut visibility) in &mut burners {
        show(if burner.splash { flow } else { 0.72 }, &mut at, &mut tag, &mut visibility);
    }
}

/// Where the wave is, in half metres, and how hot the pool is.
fn tag(wave: f32, heat: f32) -> u32 {
    ((wave * 2.0) as u32).min(0xffff) | ((heat.clamp(0.0, 1.0) * 1023.0) as u32) << 16
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kerb_leaves_out_where_channels_meet() {
        let melt =
            |min: [f32; 2], max: [f32; 2]| Melt { min: min.into(), max: max.into(), level: 0.0, source: Vec2::ZERO, begins: 0.0 };
        // A long one, and one that leaves it in the middle of its right side.
        let edges = edges(&[melt([0.0, 0.0], [40.0, 200.0]), melt([40.0, 80.0], [200.0, 120.0])]);
        let right: Vec<_> = edges.iter().filter(|edge| edge.out == Vec2::X && edge.from.x == 40.0).collect();
        assert_eq!(right.iter().map(|edge| (edge.from.y, edge.to.y)).collect::<Vec<_>>(), [(0.0, 80.0), (120.0, 200.0)]);
        let whole: f32 = edges.iter().map(|edge| (edge.to - edge.from).length()).sum();
        assert_eq!(whole, 200.0 + 160.0 + 40.0 * 2.0 + 160.0 * 2.0 + 40.0);
    }
}
