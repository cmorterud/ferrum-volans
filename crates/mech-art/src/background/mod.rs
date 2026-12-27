//! Life far from the fight: ships, trains, trucks and columns of mechs on their ways, a war between two far-off sides,
//! and lights that go on and out. A place or a mission says what there is of it as a few [`Group`]s, and the game says
//! when each begins and ends.
//!
//! All of it is two meshes, one of solid things and one of light, which background.wesl moves. So it costs the same few
//! draws however much there is, and the processor does nothing for any of it. It casts no shadows, and nothing in the
//! simulation knows of it.
//!
//! None of it may look like something to dodge: it stays out of where people fight, and its fire is pale, small and
//! slow next to a real shot's, in the colors of neither side.

pub mod models;

use crate::fx::Dice;
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    light::{NotShadowCaster, NotShadowReceiver},
    mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError},
    shader::ShaderRef,
};
use models::Shape;

// These match background.wesl.
pub const GROUPS: usize = 16;
pub const ROUTES: usize = 48;
pub const POINTS: usize = 512;

/// The points that a way is drawn with, unless it is straight.
const FINE: usize = 14;
/// For what never ends.
const EVER: f32 = 1.0e9;

/// What becomes of a group when it is over.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Ends {
    /// Whoever is on the way goes on to the end of it, and nobody sets out any more. Lights go out.
    #[default]
    Leaves,
    /// Everything comes to a stand where it is.
    Halts,
    /// It is gone at once.
    Vanishes,
}

/// Things that begin and end together.
#[derive(Clone, Debug, Default)]
pub struct Group {
    pub ends: Ends,
    pub traffic: Vec<Traffic>,
    pub wars: Vec<War>,
    pub lights: Vec<Lights>,
}

/// Which way is up for something on its way.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Up {
    #[default]
    Sky,
    /// Toward the line along z at this x and y, as on the inside of a drum.
    Line(Vec2),
    /// It stands upright and faces this way, wherever it goes, as a lift does.
    Upright(Vec3),
}

/// A way to go along: a smooth line through these places.
#[derive(Clone, Debug, Default)]
pub struct Path {
    pub through: Vec<Vec3>,
    /// From the last place back to the first.
    pub round: bool,
    pub up: Up,
}

impl Path {
    pub fn new(through: impl Into<Vec<Vec3>>) -> Self {
        Self { through: through.into(), ..default() }
    }

    /// A circle that lies flat, seen from above against the clock, or with it if `radius` is below 0.
    pub fn circle(middle: Vec3, radius: f32) -> Self {
        let place = |step: u32| {
            let (sin, cos) = (step as f32 / 12.0 * std::f32::consts::TAU).sin_cos();
            middle + Vec3::new(cos * radius.abs(), 0.0, -sin * radius)
        };
        Self { round: true, ..Self::new((0..12).map(place).collect::<Vec<_>>()) }
    }

    /// To stand in one place, facing this way.
    pub fn stand(at: Vec3, facing: Vec3) -> Self {
        Self::new([at, at + facing.normalize()])
    }

    pub fn up(self, up: Up) -> Self {
        Self { up, ..self }
    }

    /// The same way with its places evenly far apart, and how long it is.
    fn even(&self) -> (Vec<Vec3>, f32) {
        let given = &self.through;
        assert!(given.len() > 1, "a way needs two places at least");
        if given.len() == 2 {
            return (given.clone(), given[0].distance(given[1]));
        }
        let count = given.len() as i32;
        let place = |i: i32| match i {
            _ if self.round => given[i.rem_euclid(count) as usize],
            -1 => given[0] * 2.0 - given[1],
            _ if i >= count => given[given.len() - 1] * 2.0 - given[given.len() - 2],
            _ => given[i as usize],
        };
        const STEPS: i32 = 24;
        let parts = if self.round { count } else { count - 1 };
        let dense: Vec<Vec3> = (0..=parts * STEPS)
            .map(|step| {
                let (i, t) = (step / STEPS, (step % STEPS) as f32 / STEPS as f32);
                let [a, b, c, d] = [place(i - 1), place(i), place(i + 1), place(i + 2)];
                b + (c - a + (a * 2.0 - b * 5.0 + c * 4.0 - d + ((b - c) * 3.0 + d - a) * t) * t) * (t * 0.5)
            })
            .collect();
        let long: f32 = dense.windows(2).map(|two| two[0].distance(two[1])).sum();
        let gaps = if self.round { FINE } else { FINE - 1 };
        let (mut even, mut gone) = (vec![dense[0]], 0.0);
        for two in dense.windows(2) {
            let step = two[0].distance(two[1]);
            while even.len() < FINE && gone + step >= long * even.len() as f32 / gaps as f32 {
                let part = (long * even.len() as f32 / gaps as f32 - gone) / step.max(1e-6);
                even.push(two[0].lerp(two[1], part));
            }
            gone += step;
        }
        if even.len() < FINE {
            even.push(dense[dense.len() - 1]);
        }
        (even, long)
    }
}

/// Many of one kind of thing on the same way, one behind the other.
#[derive(Clone, Debug)]
pub struct Traffic {
    /// One of [`models`], or your own.
    pub model: fn() -> Shape,
    pub path: Path,
    /// Metres a second. At 0 they stand along the way.
    pub speed: f32,
    /// Metres from one to the next.
    pub gap: f32,
    /// How many there are, or 0 for as many as the way has room for.
    pub count: usize,
    /// Each is a train of so many, this far one behind the other, and `gap` is from one train to the next.
    pub train: (usize, f32),
    /// They set out as the group begins, go along the way once and are gone.
    pub once: bool,
    /// How far each may be off the way: to its side, up, and along.
    pub spread: Vec3,
    /// How large each is, somewhere between these.
    pub size: [f32; 2],
    /// Radians a second that each turns about its way, for wrecks.
    pub roll: f32,
}

impl Default for Traffic {
    fn default() -> Self {
        Self {
            model: models::truck,
            path: Path::default(),
            speed: 15.0,
            gap: 60.0,
            count: 0,
            train: (1, 0.0),
            once: false,
            spread: Vec3::ZERO,
            size: [1.0, 1.0],
            roll: 0.0,
        }
    }
}

/// Two far-off sides that shoot at each other. Each is a box: its middle, and how far it reaches from there.
#[derive(Clone, Debug)]
pub struct War {
    pub sides: [(Vec3, Vec3); 2],
    /// How many bursts of fire are in the air at a time, how fast they are and how high they climb on their way.
    pub bursts: usize,
    pub speed: f32,
    pub climb: f32,
    /// How wide a shot is. Its length goes with that.
    pub wide: f32,
    /// How many ships' beams there are, one at a time each.
    pub beams: usize,
    /// How many blasts there are among them, one at a time each, and how large those get.
    pub blasts: usize,
    pub blast: f32,
    /// How far the sky lights up over it, or 0. For a war beyond the horizon.
    pub glare: f32,
    /// Columns of smoke that stand over it, and how high.
    pub smokes: usize,
    pub smoke: f32,
}

impl Default for War {
    fn default() -> Self {
        Self {
            sides: [(Vec3::ZERO, Vec3::ZERO); 2],
            bursts: 24,
            speed: 900.0,
            climb: 0.0,
            wide: 7.0,
            beams: 0,
            blasts: 10,
            blast: 60.0,
            glare: 0.0,
            smokes: 0,
            smoke: 900.0,
        }
    }
}

/// How a light burns.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Burns {
    #[default]
    Steady,
    /// Seconds from one flash to the next, and what share of that it is lit.
    Flashes(f32, f32),
    /// A fire.
    Flickers,
}

/// Small lights that stay where they are.
#[derive(Clone, Debug)]
pub struct Lights {
    pub at: Vec<Vec3>,
    pub color: Vec3,
    /// From its middle to where nothing is left of its glow, in metres.
    pub wide: f32,
    pub burns: Burns,
    /// Seconds from one going on or out to the next, in their order.
    pub after: f32,
}

impl Default for Lights {
    fn default() -> Self {
        Self { at: Vec::new(), color: Vec3::new(1.6, 1.15, 0.65), wide: 3.0, burns: Burns::Steady, after: 0.0 }
    }
}

impl Lights {
    /// So many in a row.
    pub fn row(from: Vec3, to: Vec3, count: usize) -> Vec<Vec3> {
        (0..count).map(|i| from.lerp(to, i as f32 / (count.max(2) - 1) as f32)).collect()
    }

    /// So many strewn over a box, from its lowest to its highest corner.
    pub fn strewn(min: Vec3, max: Vec3, count: usize, seed: u32) -> Vec<Vec3> {
        let mut dice = Dice(seed);
        let mut one = || Vec3::new(dice.unit(), dice.unit(), dice.unit());
        (0..count).map(|_| min + (max - min) * one()).collect()
    }
}

/// The kinds of light. These match the numbers in background.wesl.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Kind {
    Dot = 0,
    Jet,
    Fire,
    Smoke,
    Tracer,
    Beam,
    Blast,
    Glare,
}

#[derive(ShaderType, Clone, Copy, Debug)]
struct GroupUniform {
    at: Mat4,
    when: Vec4,
}

#[derive(ShaderType, Clone, Copy, Debug)]
struct Route {
    way: Vec4,
    how: Vec4,
    up: Vec4,
}

/// Matches `Background` in background.wesl.
#[derive(ShaderType, Clone, Debug)]
struct Settings {
    clock: Vec4,
    fill: Vec4,
    groups: [GroupUniform; GROUPS],
    routes: [Route; ROUTES],
    points: [Vec4; POINTS],
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
#[bind_group_data(Part)]
pub struct BackgroundMaterial {
    #[uniform(0)]
    settings: Settings,
    part: Part,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    Solids,
    Lights,
}

impl From<&BackgroundMaterial> for Part {
    fn from(material: &BackgroundMaterial) -> Self {
        material.part
    }
}

impl Material for BackgroundMaterial {
    fn vertex_shader() -> ShaderRef {
        "embedded://mech_art/shaders/background.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/background.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        if self.part == Part::Solids { AlphaMode::Opaque } else { AlphaMode::Premultiplied }
    }
    /// Right after the sky, so that smoke and shots of the fight are drawn over it.
    fn depth_bias(&self) -> f32 {
        if self.part == Part::Solids { 0.0 } else { -4.0e6 }
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _: &MaterialPipeline,
        pipeline: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if key.bind_group_data == Part::Lights {
            pipeline.vertex.shader_defs.push("LIGHTS".into());
            if let Some(fragment) = &mut pipeline.fragment {
                fragment.shader_defs.push("LIGHTS".into());
            }
            pipeline.primitive.cull_mode = None;
        }
        Ok(())
    }
}

/// The corners of one of the two meshes.
#[derive(Default)]
struct Corners {
    at: Vec<Vec3>,
    normal: Vec<Vec3>,
    /// The route, and how many metres behind the first of its kind it is.
    route: Vec<Vec2>,
    /// How a leg swings, and how high its hip is. Or which corner of a light it is.
    swing: Vec<Vec2>,
    /// The last is how high the hips of what walks are, which says how long its steps are.
    color: Vec<Vec4>,
    make: Vec<Vec4>,
    index: Vec<u32>,
}

impl Corners {
    /// One light, which is a square until the shader turns it. `size` is how wide and how long, and `make` a number of
    /// its own, how it flashes, and how long after the first it goes on.
    fn light(&mut self, at: Vec3, kind: Kind, size: Vec2, color: Vec4, route: Vec2, make: Vec4) {
        let first = self.at.len() as u32;
        // A ribbon goes from 0 to 1 along itself, and all else from -1.
        let from = if matches!(kind, Kind::Jet | Kind::Tracer | Kind::Beam | Kind::Smoke) { 0.0 } else { -1.0 };
        for corner in [Vec2::new(-1.0, from), Vec2::new(1.0, from), Vec2::new(1.0, 1.0), Vec2::new(-1.0, 1.0)] {
            self.at.push(at);
            self.normal.push(size.extend(kind as u32 as f32));
            self.route.push(route);
            self.swing.push(corner);
            self.color.push(color);
            self.make.push(make);
        }
        self.index.extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
    }

    fn mesh(self) -> Mesh {
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.at)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normal)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.route)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, self.swing)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.color)
            .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, self.make)
            .with_inserted_indices(Indices::U32(self.index))
    }
}

/// All of it, laid out.
struct Layout {
    solids: Corners,
    lights: Corners,
    settings: Settings,
    routes: usize,
    points: usize,
    dice: Dice,
}

impl Layout {
    fn of(groups: &[Group], fill: Vec3) -> Self {
        assert!(groups.len() <= GROUPS, "{} groups are more than the background has room for", groups.len());
        let none = GroupUniform { at: Mat4::IDENTITY, when: Vec4::new(EVER, EVER, 0.0, 1.0) };
        let settings = Settings {
            clock: Vec4::ZERO,
            fill: fill.extend(0.0),
            groups: [none; GROUPS],
            routes: [Route { way: Vec4::ONE, how: Vec4::ZERO, up: Vec4::Y }; ROUTES],
            points: [Vec4::ZERO; POINTS],
        };
        let mut layout =
            Self { solids: Corners::default(), lights: Corners::default(), settings, routes: 0, points: 0, dice: Dice(4_211) };
        for (index, group) in groups.iter().enumerate() {
            layout.settings.groups[index].when.z = match group.ends {
                Ends::Leaves => 0.0,
                Ends::Halts => 1.0,
                Ends::Vanishes => 2.0,
            };
            group.traffic.iter().for_each(|traffic| layout.traffic(index, traffic));
            group.wars.iter().for_each(|war| layout.war(index, war));
            if !group.lights.is_empty() {
                layout.stand(index, &group.lights);
            }
        }
        layout
    }

    fn route(&mut self, points: &[Vec3], route: Route) -> f32 {
        let (first, last) = (self.points, self.points + points.len());
        assert!(last <= POINTS && self.routes < ROUTES, "the background has too many ways: {} with {last} points", self.routes);
        for (to, from) in self.settings.points[first..last].iter_mut().zip(points) {
            *to = from.extend(0.0);
        }
        self.settings.routes[self.routes] =
            Route { way: Vec4::new(first as f32, route.way.y, route.way.z, route.way.w), ..route };
        self.points = last;
        self.routes += 1;
        (self.routes - 1) as f32
    }

    fn traffic(&mut self, group: usize, traffic: &Traffic) {
        let (points, long) = traffic.path.even();
        let (up, line) = match traffic.path.up {
            Up::Sky => (0.0, Vec3::Y),
            Up::Line(at) => (1.0, at.extend(0.0)),
            Up::Upright(facing) => (2.0, facing.with_y(0.0).normalize()),
        };
        let round = if traffic.once { 2.0 } else { f32::from(u8::from(traffic.path.round)) };
        let route = self.route(
            &points,
            Route {
                way: Vec4::new(0.0, points.len() as f32, long, traffic.speed),
                how: Vec4::new(group as f32, round, up, traffic.roll),
                up: line.extend(0.0),
            },
        );
        let count = if traffic.count > 0 { traffic.count } else { (long / traffic.gap).floor().max(1.0) as usize };
        // Where they come round again they are spread over all of the way, so that there is no hole in the row.
        let gap = if traffic.count == 0 && !traffic.once { long / count as f32 } else { traffic.gap };
        let shape = (traffic.model)();
        for index in 0..count {
            let dice = &mut self.dice;
            let off = Vec3::new(dice.spread(1.0), dice.spread(1.0), 0.0) * traffic.spread;
            let head = index as f32 * gap + dice.spread(1.0) * traffic.spread.z;
            let size = dice.range(traffic.size[0], traffic.size[1]);
            // None is quite as bright as the next.
            let (own, shade) = (dice.unit(), dice.range(0.86, 1.14));
            for car in 0..traffic.train.0 {
                let behind = head + car as f32 * traffic.train.1;
                // One that stands goes no further than its way does.
                let behind = if traffic.speed == 0.0 { behind.clamp(0.0, long) } else { behind };
                let route = Vec2::new(route, if traffic.once { behind.max(0.0) } else { behind });
                self.copy(&shape, size, shade, own, off, route);
            }
        }
    }

    fn copy(&mut self, shape: &Shape, size: f32, shade: f32, own: f32, off: Vec3, route: Vec2) {
        let first = self.solids.at.len() as u32;
        for corner in &shape.solids {
            self.solids.at.push(corner.at * size + off);
            self.solids.normal.push(corner.normal);
            self.solids.route.push(route);
            self.solids.swing.push(Vec2::new(corner.swing.x, corner.swing.y * size));
            self.solids.color.push((corner.color * shade).extend(corner.stride * size));
            self.solids.make.push(Vec4::new(corner.plate * size, corner.windows, corner.glow, own));
        }
        self.solids.index.extend(shape.index.iter().map(|corner| first + corner));
        for light in &shape.lights {
            let make = Vec4::new(own, light.beat.x, light.beat.y, 0.0);
            self.lights.light(light.at * size + off, light.kind, light.size * size, light.color.extend(0.0), route, make);
        }
    }

    /// Lights that go nowhere.
    fn stand(&mut self, group: usize, lights: &[Lights]) {
        let route = Route { way: Vec4::new(0.0, 2.0, 1.0, 0.0), how: Vec4::new(group as f32, 0.0, 0.0, 0.0), up: Vec4::Y };
        let route = self.route(&[Vec3::ZERO, Vec3::NEG_Z], route);
        for these in lights {
            let (kind, beat) = match these.burns {
                Burns::Steady => (Kind::Dot, Vec2::ZERO),
                Burns::Flashes(seconds, share) => (Kind::Dot, Vec2::new(seconds, share)),
                Burns::Flickers => (Kind::Fire, Vec2::ZERO),
            };
            for (index, at) in these.at.iter().enumerate() {
                let color = these.color * self.dice.range(0.7, 1.2);
                let make = Vec4::new(self.dice.unit(), beat.x, beat.y, index as f32 * these.after);
                self.lights.light(*at, kind, Vec2::splat(these.wide), color.extend(0.0), Vec2::new(route, 0.0), make);
            }
        }
    }

    fn war(&mut self, group: usize, war: &War) {
        let [(one, one_wide), (other, other_wide)] = war.sides;
        let far = one.distance(other) + one_wide.length() + other_wide.length();
        // Long enough for a shot to get across, and a pause.
        let round = far / war.speed + 0.7;
        let route = |layout: &mut Self, round: f32, group: usize| {
            let how = Vec4::new(group as f32, 0.0, war.climb, 0.0);
            layout.route(
                &[one, one_wide, other, other_wide],
                Route { way: Vec4::new(0.0, 0.0, round, war.speed), how, up: Vec4::Y },
            )
        };
        // Amber from one side and a pale green from the other, neither of which anybody in a fight shoots with.
        let colors = [Vec3::new(3.6, 2.5, 0.95), Vec3::new(1.6, 2.9, 1.8)];
        if war.bursts > 0 {
            let route = route(self, round, group);
            for burst in 0..war.bursts {
                let side = burst % 2;
                let seed = self.dice.unit();
                let shots = 2 + (self.dice.unit() * 4.0) as usize;
                for shot in 0..shots {
                    // It is this much later than the first.
                    let after = Vec3::X * shot as f32 * 0.14;
                    let size = Vec2::new(war.wide, war.wide * 15.0);
                    let make = Vec4::new(seed, side as f32, 1.0, 0.0);
                    self.lights.light(after, Kind::Tracer, size, colors[side].extend(0.0), Vec2::new(route, 0.0), make);
                }
            }
        }
        if war.beams > 0 {
            let route = route(self, 4.0, group);
            for beam in 0..war.beams {
                let side = beam % 2;
                let make = Vec4::new(self.dice.unit(), side as f32, 1.0, 0.0);
                let size = Vec2::new(war.wide * 1.6, 1.0);
                self.lights.light(Vec3::ZERO, Kind::Beam, size, (colors[side] * 1.5).extend(0.0), Vec2::new(route, 0.0), make);
            }
        }
        if war.blasts > 0 {
            let route = route(self, 2.9, group);
            for blast in 0..war.blasts {
                let (side, seed) = ((blast % 2) as f32, self.dice.unit());
                let lasts = self.dice.range(1.2, 2.6);
                let make = Vec4::new(seed, side, lasts, 0.0);
                let color = Vec3::new(3.6, 2.6, 1.5).extend(0.0);
                self.lights.light(Vec3::ZERO, Kind::Blast, Vec2::splat(war.blast), color, Vec2::new(route, 0.0), make);
                if war.glare > 0.0 {
                    let color = Vec3::new(0.34, 0.2, 0.1).extend(0.0);
                    let make = make.with_z(lasts * 0.7);
                    self.lights.light(Vec3::ZERO, Kind::Glare, Vec2::splat(war.glare), color, Vec2::new(route, 0.0), make);
                }
            }
        }
        if war.smokes > 0 {
            let route = Route { way: Vec4::new(0.0, 2.0, 1.0, 0.0), how: Vec4::new(group as f32, 0.0, 0.0, 0.0), up: Vec4::Y };
            let route = self.route(&[Vec3::ZERO, Vec3::NEG_Z], route);
            for smoke in 0..war.smokes {
                let (middle, wide) = war.sides[smoke % 2];
                let off = Vec3::new(self.dice.spread(1.0), -1.0, self.dice.spread(1.0));
                let high = war.smoke * self.dice.range(0.5, 1.0);
                let color = (Vec3::new(0.05, 0.045, 0.045) * self.dice.range(0.7, 1.5)).extend(0.62);
                let make = Vec4::new(self.dice.unit(), 0.0, 0.0, 0.0);
                let at = middle + wide * off;
                self.lights.light(at, Kind::Smoke, Vec2::new(high * 0.26, high), color, Vec2::new(route, 0.0), make);
                let fire = Vec3::new(2.4, 1.0, 0.3).extend(0.0);
                let wide = Vec2::splat(high * 0.05);
                self.lights.light(at + Vec3::Y * wide.x * 0.4, Kind::Fire, wide, fire, Vec2::new(route, 0.0), make);
            }
        }
    }
}

/// How one group is at a moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Now {
    /// When it began and when it ended, in seconds on the same clock as [`Background::tell`] is told. What began at 0
    /// was going on before.
    pub begins: Option<f32>,
    pub ends: Option<f32>,
    /// Where all of it is moved to.
    pub at: Transform,
    /// How much of a war there is, from 0 to 1.
    pub full: f32,
}

impl Default for Now {
    fn default() -> Self {
        Self { begins: Some(0.0), ends: None, at: Transform::IDENTITY, full: 1.0 }
    }
}

/// The background of a place that has been put up.
#[derive(Component)]
pub struct Background(Vec<Handle<BackgroundMaterial>>);

impl Background {
    /// Says how everything is in this frame: the seconds of the fight, which stand still while it does, and each group
    /// in its order.
    pub fn tell(&self, materials: &mut Assets<BackgroundMaterial>, seconds: f32, groups: &[Now]) {
        for handle in &self.0 {
            let Some(mut material) = materials.get_mut(handle) else { continue };
            let settings = &mut material.settings;
            settings.clock.x = seconds;
            for (to, now) in settings.groups.iter_mut().zip(groups) {
                to.at = now.at.to_matrix();
                to.when = Vec4::new(now.begins.unwrap_or(EVER), now.ends.unwrap_or(EVER), to.when.z, now.full);
            }
        }
    }
}

/// Puts all of this up under `parent`. `fill` is the light that comes from all round there.
pub fn raise(
    commands: &mut Commands,
    parent: Entity,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<BackgroundMaterial>,
    groups: &[Group],
    fill: Vec3,
) {
    let Layout { solids, lights, settings, .. } = Layout::of(groups, fill);
    let mut made = Vec::new();
    for (corners, part) in [(solids, Part::Solids), (lights, Part::Lights)] {
        if corners.at.is_empty() {
            continue;
        }
        let material = materials.add(BackgroundMaterial { settings: settings.clone(), part });
        made.push(material.clone());
        commands.spawn((
            Mesh3d(meshes.add(corners.mesh())),
            MeshMaterial3d(material),
            // Where they are is up to the shader.
            NoFrustumCulling,
            NotShadowCaster,
            NotShadowReceiver,
            Transform::default(),
            ChildOf(parent),
        ));
    }
    commands.spawn((Background(made), ChildOf(parent)));
}

/// Places that this group gets to, for tests: along every way, and in both boxes of a war and between them.
pub fn reaches(group: &Group) -> Vec<Vec3> {
    let mut all: Vec<Vec3> = Vec::new();
    for traffic in &group.traffic {
        let (points, _) = traffic.path.even();
        let last = if traffic.path.round { points.first().copied() } else { None };
        let points: Vec<Vec3> = points.into_iter().chain(last).collect();
        for two in points.windows(2) {
            all.extend((0..40).map(|step| two[0].lerp(two[1], step as f32 / 40.0)));
        }
        all.extend(points.last());
    }
    for war in &group.wars {
        let mut dice = Dice(5);
        for _ in 0..200 {
            let [from, to] =
                war.sides.map(|(middle, wide)| middle + wide * Vec3::new(dice.spread(1.0), dice.spread(1.0), dice.spread(1.0)));
            all.extend((0..=40).map(|step| from.lerp(to, step as f32 / 40.0)));
        }
    }
    all.extend(group.lights.iter().flat_map(|lights| lights.at.iter().copied()));
    all
}

/// Whether there is room for all of these at once, how many triangles they are, and how many lights.
pub fn weigh(groups: &[Group]) -> (usize, usize) {
    let layout = Layout::of(groups, Vec3::ZERO);
    (layout.solids.index.len() / 3, layout.lights.index.len() / 6)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_on_a_way_are_evenly_far_apart() {
        let bent = Path::new([Vec3::ZERO, Vec3::X * 150.0, Vec3::new(400.0, 50.0, 300.0), Vec3::new(500.0, 0.0, -300.0)]);
        for path in [bent, Path::circle(Vec3::Y, 200.0)] {
            let (points, long) = path.even();
            assert_eq!(points.len(), FINE);
            let gaps = if path.round { FINE } else { FINE - 1 } as f32;
            for two in points.windows(2) {
                let far = two[0].distance(two[1]);
                assert!(far <= long / gaps * 1.001 && far > long / gaps * 0.8, "{far} of {}", long / gaps);
            }
        }
        let (_, long) = Path::circle(Vec3::ZERO, 200.0).even();
        assert!((long / (std::f32::consts::TAU * 200.0) - 1.0).abs() < 0.01, "{long}");
    }

    #[test]
    fn a_row_that_comes_round_has_no_hole_in_it() {
        let traffic = Traffic { path: Path::new([Vec3::ZERO, Vec3::X * 1_000.0]), gap: 300.0, ..default() };
        let layout = Layout::of(&[Group { traffic: vec![traffic], ..default() }], Vec3::ZERO);
        let behind: std::collections::BTreeSet<i32> = layout.solids.route.iter().map(|route| route.y.round() as i32).collect();
        assert_eq!(behind.into_iter().collect::<Vec<_>>(), [0, 333, 667]);
    }

    #[test]
    fn everything_has_a_shape() {
        for (name, model) in models::ALL {
            let shape = model();
            assert!(!shape.solids.is_empty() && shape.index.len() % 3 == 0, "{name}");
            assert!(shape.index.iter().all(|corner| (*corner as usize) < shape.solids.len()), "{name}");
            assert!(shape.index.len() / 3 < 3_000, "{name} has {} triangles", shape.index.len() / 3);
            for three in shape.index.chunks_exact(3) {
                let [a, b, c] = [0, 1, 2].map(|corner| shape.solids[three[corner] as usize]);
                let out = (b.at - a.at).cross(c.at - a.at);
                assert!(out.length() < 1e-5 || out.dot(a.normal) > 0.0, "{name} has a face that looks inward at {}", a.at);
            }
        }
    }
}
