//! What a blade cuts in two: the pieces stay where they are for a moment, with the cut glowing, while the models are
//! cut beside the game. Then they slide apart, fall, and lie there until they are gone.
//!
//! A mech is up to 60 pieces on joints. The plane goes through some of them, and leaves the rest whole. What still hangs together is
//! found by following the joints: an arm that is cut off falls by itself. An arm that is torn off a mech that fights on is in
//! limbs.rs.

use crate::{
    cloak::ClothMaterial,
    loose::Loose,
    mech::{Hanging, Jointed, Mech},
    models::Rehearsal,
    shadows::{self, Caster, Shapes},
    slice::{self, Half, Plane},
    surfaces::{BattleMaterial, ColonyMaterial, FrostMaterial},
};
use bevy::{
    ecs::system::SystemParam,
    light::NotShadowCaster,
    mesh::MeshTag,
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
    tasks::{AsyncComputeTaskPool, Task, block_on, poll_once},
};
use std::sync::Arc;

/// What shows where something was opened. Which of them it is, as cut.wesl has them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Inside {
    Machine,
    /// The hot skin beside a cut.
    Skin,
    Rooms,
    Rubble,
    Ice,
    /// A building that was cut across, seen from above.
    Storey,
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct CutMaterial {
    #[uniform(0)]
    kind: Vec4,
}

impl CutMaterial {
    fn is_skin(&self) -> bool {
        self.kind.x == Inside::Skin as u32 as f32
    }
}

impl Material for CutMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/cut.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        if self.is_skin() { AlphaMode::Add } else { AlphaMode::Opaque }
    }
    fn depth_bias(&self) -> f32 {
        if self.is_skin() { 4.0 } else { 0.0 }
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}

/// One material of each kind, for all cuts there are.
#[derive(Resource)]
pub struct Insides([Handle<CutMaterial>; 6]);

impl Insides {
    pub fn of(&self, inside: Inside) -> Handle<CutMaterial> {
        self.0[inside as usize].clone()
    }
}

impl FromWorld for Insides {
    fn from_world(world: &mut World) -> Self {
        let mut all = world.resource_mut::<Assets<CutMaterial>>();
        Self([0.0, 1.0, 2.0, 3.0, 4.0, 5.0].map(|kind| all.add(CutMaterial { kind: Vec4::new(kind, 0.0, 0.0, 0.0) })))
    }
}

/// Glows, and cools down. Its [`MeshTag`] tells the shader.
#[derive(Component)]
pub struct Hot {
    pub born: f32,
    /// Seconds until it is down to a third.
    pub lasts: f32,
}

#[derive(Clone)]
pub enum Paint {
    Battle(Handle<BattleMaterial>),
    Plain(Handle<StandardMaterial>),
    Colony(Handle<ColonyMaterial>),
    Frost(Handle<FrostMaterial>),
    Cloth(Handle<ClothMaterial>),
    /// The wall of a hole, which was hot when it was blown.
    Open(Handle<CutMaterial>, f32),
}

/// One model that something is made of.
#[derive(Clone)]
pub struct Drawn {
    pub mesh: Handle<Mesh>,
    pub paint: Paint,
    /// What is only painted on or glows leaves no face where it is cut.
    pub solid: bool,
    pub tag: u32,
}

/// One rigid piece of something that is about to be cut.
pub struct Piece {
    /// In the world.
    pub place: Transform,
    /// Which piece it hangs from, and where in the world the joint is.
    pub parent: Option<usize>,
    pub joint: Vec3,
    pub drawn: Vec<Drawn>,
    pub shadow: Option<Handle<Mesh>>,
    /// The box round it, in its own space.
    pub bounds: (Vec3, Vec3),
    /// Cloth: it weighs nothing, and nothing lies on it.
    pub soft: bool,
}

impl Piece {
    fn corners(&self) -> [Vec3; 8] {
        corners(self.bounds).map(|at| self.place.transform_point(at))
    }

    fn middle(&self) -> Vec3 {
        self.place.transform_point((self.bounds.0 + self.bounds.1) / 2.0)
    }

    /// How much there is of it, more or less.
    fn bulk(&self) -> f32 {
        if self.soft {
            return 0.3;
        }
        ((self.bounds.1 - self.bounds.0) * self.place.scale).element_product().abs().max(0.01)
    }
}

fn corners((low, high): (Vec3, Vec3)) -> [Vec3; 8] {
    std::array::from_fn(|i| Vec3::select(BVec3::new(i & 1 == 0, i & 2 == 0, i & 4 == 0), low, high))
}

/// A piece that the plane goes through, once it has been cut.
pub(crate) struct Done {
    pub halves: [Half; 2],
    shadows: [Option<Mesh>; 2],
    /// Milliseconds that it took.
    pub took: f32,
}

enum Work {
    /// It is on one side: 0 is the outer one.
    Whole(usize),
    /// Its models still have to be copied.
    Waiting,
    Running(Task<Option<Done>>),
    Cut(Box<Cut>),
}

/// The halves of a piece, on their way to the graphics card.
pub(crate) struct Cut {
    /// Which of the models each of the `drawn` ones is a half of.
    models: [Vec<usize>; 2],
    pub drawn: [Vec<Drawn>; 2],
    pub face: [Option<Handle<Mesh>>; 2],
    pub skin: [Option<Handle<Mesh>>; 2],
    pub shadow: [Option<Handle<Mesh>>; 2],
    bounds: [(Vec3, Vec3); 2],
    pub cut: Option<(Vec3, f32)>,
}

impl Cut {
    /// Sends the halves of what was `drawn` like this off to the graphics card.
    pub fn of(Done { halves, shadows, .. }: Done, drawn: &[Drawn], post: &mut Post, meshes: &Assets<Mesh>) -> Self {
        let mut add = |mesh: Option<Mesh>| mesh.map(|mesh| post.add(meshes, mesh));
        let cut = halves[0].cut;
        let bounds = halves.each_ref().map(|half| half.bounds);
        let models = halves.each_ref().map(|half| half.models.iter().map(|(index, _)| *index).collect());
        let shadow = shadows.map(&mut add);
        let [outer, inner] = halves.map(|half| {
            let (face, skin) = (add(half.face), add(half.skin));
            let models = half.models.into_iter().map(|(index, mesh)| (index, add(Some(mesh)).expect("there is one")));
            let drawn = models.map(|(index, mesh)| Drawn { mesh, ..drawn[index].clone() }).collect::<Vec<_>>();
            (drawn, face, skin)
        });
        Self { models, drawn: [outer.0, inner.0], face: [outer.1, inner.1], skin: [outer.2, inner.2], shadow, bounds, cut }
    }

    /// What is left on this side of the model with that number.
    pub fn half_of(&self, side: usize, index: usize) -> Option<Handle<Mesh>> {
        self.models[side].iter().position(|own| *own == index).map(|at| self.drawn[side][at].mesh.clone())
    }

    /// What shows where it was cut, on this side: which model, what it is, and how much slower than usual it cools.
    pub fn open(&self, side: usize, inside: Inside) -> impl Iterator<Item = (&Handle<Mesh>, Inside, f32)> {
        let looks = [(&self.face[side], inside, 1.4), (&self.skin[side], Inside::Skin, 1.0)];
        looks.into_iter().filter_map(|(mesh, inside, lasts)| Some((mesh.as_ref()?, inside, lasts)))
    }
}

/// Something that is being cut in two. It hangs in the air as it was until it falls apart.
#[derive(Component)]
pub struct Severing {
    pieces: Vec<(Piece, Entity, Work)>,
    post: Post,
    plane: Option<Plane>,
    velocity: Vec3,
    /// Which way the blade went.
    swing: Vec3,
    age: f32,
    /// Seconds from the cut until it falls apart, at least.
    holds: f32,
    /// For a cut that is watched.
    slowly: Option<Slowly>,
    since: f32,
    /// What shows where it is cut.
    pub inside: Inside,
    /// The lower part stands fast in the ground, until something throws it over.
    pub rooted: bool,
    /// How fast the upper part begins to go over, the way that the blade went, in radians a second.
    pub topples: f32,
    /// How much faster than usual the halves part, where nobody watches the blade go through.
    pub parts: f32,
    pub took: Took,
}

/// A cut that follows a blade that can be seen going through. Times are those of [`Time::elapsed_secs`].
#[derive(Clone)]
pub struct Slowly {
    /// When the blade is at a place, which is when it begins to glow there.
    pub passes: Arc<dyn Fn(Vec3) -> f32 + Send + Sync>,
    /// When the halves begin to move.
    pub lets_go: f32,
    /// How much faster than usual they part.
    pub hard: f32,
}

/// What a cut cost, for the log.
#[derive(Clone, Copy, Default, Debug)]
pub struct Took {
    /// Milliseconds of work on other threads, all of it and the longest piece.
    pub beside: f32,
    pub longest: f32,
    /// The most in one frame of the game.
    pub frame: f32,
    pub pieces: usize,
    pub triangles: usize,
}

/// A part that came off, with everything that still hangs together.
#[derive(Component)]
pub struct Chunk {
    /// What it was a part of.
    pub of: Entity,
    pub velocity: Vec3,
    /// Radians a second.
    spin: Vec3,
    /// Its mass, and one over how hard it is to turn about each of its own axes.
    mass: f32,
    turns: Vec3,
    /// What touches the ground first, whichever way it lies.
    points: Vec<Vec3>,
    /// Hangs where it is until then.
    free: f32,
    rooted: bool,
    /// Where it has just hit the ground, and how fast.
    pub struck: Option<(Vec3, f32)>,
    /// Its cut: where, the way out of it, and how far it reaches.
    pub face: Option<(Vec3, Vec3, f32)>,
    side: usize,
    pub age: f32,
    still: f32,
}

impl Chunk {
    /// A rigid thing that weighs this much and has these outermost points, seen from its middle.
    fn new(of: Entity, mass: f32, points: &[Vec3]) -> Self {
        let points = furthest(points);
        let reach = points.iter().fold(Vec3::splat(0.4), |reach, at| reach.max(at.abs()));
        let square = reach * reach;
        // As a box would be, but less stubborn, because most of a mech is near its middle.
        let stubborn = Vec3::new(square.y + square.z, square.x + square.z, square.x + square.y) / 3.0 * 0.7;
        Self {
            of,
            velocity: Vec3::ZERO,
            spin: Vec3::ZERO,
            mass,
            turns: stubborn.recip() / mass,
            points,
            free: 0.0,
            rooted: false,
            struck: None,
            face: None,
            side: 0,
            age: 0.0,
            still: 0.0,
        }
    }

    /// These pieces as one thing, and where in the world its middle is.
    pub(crate) fn whole(of: Entity, pieces: &[Piece]) -> (Self, Vec3) {
        let mass: f32 = pieces.iter().map(Piece::bulk).sum();
        let middle = pieces.iter().map(|piece| piece.middle() * piece.bulk()).sum::<Vec3>() / mass;
        let points: Vec<_> = pieces.iter().flat_map(Piece::corners).map(|at| at - middle).collect();
        (Self::new(of, mass, &points), middle)
    }

    pub fn mass(&self) -> f32 {
        self.mass
    }

    /// Whether this place in the world, `at` where the chunk is, is no further from it than that.
    pub fn is_near(&self, at: &Transform, place: Vec3, reach: f32) -> bool {
        let (low, high) =
            self.points.iter().fold((Vec3::ZERO, Vec3::ZERO), |(low, high), point| (low.min(*point), high.max(*point)));
        let own = at.rotation.inverse() * (place - at.translation);
        own.distance_squared(own.clamp(low, high)) < reach * reach
    }

    /// Something went off beside it.
    pub fn throw(&mut self, speed: Vec3, spin: Vec3) {
        if self.rooted {
            (self.velocity, self.spin, self.rooted) = (Vec3::ZERO, Vec3::ZERO, false);
        }
        self.velocity += speed;
        self.spin += spin;
        self.still = 0.0;
    }
}

/// Seconds that chunks lie about.
const STAYS: f32 = 11.0;
/// The same pull that loose pieces fall with.
const GRAVITY: f32 = 24.0;
/// Triangles that are copied for the other threads in one frame.
const A_FRAME: usize = 24_000;

/// Everything it takes to put pieces up.
#[derive(SystemParam)]
pub struct Bench<'w> {
    pub meshes: ResMut<'w, Assets<Mesh>>,
    plain: ResMut<'w, Assets<StandardMaterial>>,
    shapes: ResMut<'w, Shapes>,
    pub insides: Res<'w, Insides>,
}

pub(crate) fn put_up(commands: &mut Commands, bench: &mut Bench, parent: Entity, drawn: &[Drawn], shadow: Option<&Handle<Mesh>>) {
    for Drawn { mesh, paint, tag, .. } in drawn {
        // Its shadow is a simple shape of its own, as everywhere.
        let one = (Mesh3d(mesh.clone()), MeshTag::new(*tag), NotShadowCaster, ChildOf(parent));
        match paint {
            Paint::Battle(paint) => commands.spawn((one, MeshMaterial3d(paint.clone()))),
            Paint::Plain(paint) => commands.spawn((one, MeshMaterial3d(paint.clone()))),
            Paint::Colony(paint) => commands.spawn((one, MeshMaterial3d(paint.clone()))),
            Paint::Frost(paint) => commands.spawn((one, MeshMaterial3d(paint.clone()))),
            Paint::Cloth(paint) => commands.spawn((one, MeshMaterial3d(paint.clone()))),
            Paint::Open(paint, born) => commands.spawn((one, MeshMaterial3d(paint.clone()), Hot { born: *born, lasts: 1.5 })),
        };
    }
    if let Some(shadow) = shadow {
        let paint = bench.shapes.paint(&mut bench.plain);
        commands.spawn((shadows::cast(shadow.clone(), paint), ChildOf(parent)));
    }
}

/// What a mech that is drawn is made of.
#[derive(SystemParam)]
pub struct Made<'w, 's> {
    children: Query<'w, 's, &'static Children>,
    drawn: Query<'w, 's, (&'static Mesh3d, &'static MeshMaterial3d<BattleMaterial>, &'static MeshTag)>,
    casters: Query<'w, 's, &'static Mesh3d, With<Caster>>,
    cloths: Query<'w, 's, &'static MeshMaterial3d<ClothMaterial>>,
    /// Where it was cut before.
    opened: Query<'w, 's, (&'static Mesh3d, &'static MeshMaterial3d<CutMaterial>, &'static Hot)>,
    paints: Res<'w, Assets<BattleMaterial>>,
}

impl Made<'_, '_> {
    pub fn pieces(&self, mech: &Mech, meshes: &mut Assets<Mesh>) -> Vec<Piece> {
        let mut pieces = self.of(mech.joints());
        let cloth = |(entity, sheet): (Entity, Hanging)| {
            let paint = self.cloths.get(entity).ok()?;
            Some(Piece {
                place: Transform::from_translation(sheet.from),
                parent: sheet.parent,
                joint: sheet.at,
                drawn: vec![Drawn { mesh: meshes.add(sheet.mesh), paint: Paint::Cloth(paint.0.clone()), solid: false, tag: 0 }],
                shadow: None,
                bounds: sheet.bounds,
                soft: true,
            })
        };
        pieces.extend(mech.cloths().into_iter().filter_map(cloth));
        pieces
    }

    /// These parts of a mech.
    pub(crate) fn of(&self, parts: Vec<Jointed>) -> Vec<Piece> {
        let piece = |part: Jointed| {
            let own = || self.children.get(part.entity).into_iter().flatten();
            let drawn = own().filter_map(|child| self.drawn.get(*child).ok()).map(|(mesh, paint, tag)| Drawn {
                mesh: mesh.0.clone(),
                paint: Paint::Battle(paint.0.clone()),
                // Lamps and markings are only skin.
                solid: self.paints.get(&paint.0).is_none_or(|paint| !matches!(paint.extension.settings.kind, 2 | 4)),
                // Without the flash of the blow that was too much, which would stay.
                tag: tag.value & 0xff00_ffff,
            });
            let inner = own().filter_map(|child| self.children.get(*child).ok()).flatten();
            let opened = inner.filter_map(|child| self.opened.get(*child).ok()).map(|(mesh, paint, hot)| Drawn {
                mesh: mesh.0.clone(),
                paint: Paint::Open(paint.0.clone(), hot.born),
                solid: false,
                tag: 0,
            });
            Piece {
                place: part.place,
                parent: part.parent,
                joint: part.at,
                drawn: drawn.chain(opened).collect(),
                shadow: own().find_map(|child| self.casters.get(*child).ok()).map(|mesh| mesh.0.clone()),
                bounds: part.bounds.unwrap_or((Vec3::splat(-0.2), Vec3::splat(0.2))),
                soft: false,
            }
        };
        parts.into_iter().map(piece).collect()
    }
}

/// Takes a thing over to cut it. What it returns goes onto the entity, and it stays as it is until
/// [`Severing::along`] says where the blade went.
pub fn begin(commands: &mut Commands, bench: &mut Bench, root: Entity, pieces: Vec<Piece>, velocity: Vec3) -> (Entity, Severing) {
    let owner = commands.spawn((Transform::default(), Visibility::default(), ChildOf(root))).id();
    let pieces = pieces.into_iter().map(|piece| {
        let entity = commands.spawn((piece.place, Visibility::default(), ChildOf(owner))).id();
        put_up(commands, bench, entity, &piece.drawn, piece.shadow.as_ref());
        (piece, entity, Work::Waiting)
    });
    let pieces = pieces.collect();
    let severing = Severing {
        pieces,
        post: Post::default(),
        plane: None,
        velocity,
        swing: Vec3::X,
        age: 0.0,
        holds: 0.0,
        slowly: None,
        since: 0.0,
        inside: Inside::Machine,
        rooted: false,
        topples: 0.0,
        parts: 1.0,
        took: Took::default(),
    };
    (owner, severing)
}

impl Severing {
    pub fn is_cut(&self) -> bool {
        self.plane.is_some()
    }

    pub fn age(&self) -> f32 {
        self.age
    }

    /// The same as [`Severing::along`] for a cut that is watched.
    pub fn slowly_along(&mut self, plane: Plane, swing: Vec3, slowly: Slowly) {
        self.along(plane, swing, 0.0);
        self.slowly = Some(slowly);
    }

    /// The blade went along this plane, that way. It holds together for so many more seconds.
    pub fn along(&mut self, plane: Plane, swing: Vec3, holds: f32) {
        (self.plane, self.swing, self.holds) = (Some(plane), swing, holds);
        for (piece, _, work) in &mut self.pieces {
            let off = piece.corners().map(|at| plane.off(at));
            if off.iter().all(|off| *off >= 0.0) {
                *work = Work::Whole(0);
            } else if off.iter().all(|off| *off <= 0.0) {
                *work = Work::Whole(1);
            }
        }
    }
}

/// Tells how long something took, for the log and for nothing else.
#[allow(clippy::disallowed_types, clippy::disallowed_methods, reason = "nothing in the simulation depends on it")]
pub(crate) fn stopwatch() -> std::time::Instant {
    std::time::Instant::now()
}

/// Everything that a task needs of one piece.
pub(crate) struct Copied {
    meshes: Vec<(Mesh, bool)>,
    plane: Plane,
}

impl Copied {
    /// `plane` is in the world, as the piece is.
    pub fn of(piece: &Piece, plane: &Plane, meshes: &Assets<Mesh>) -> Self {
        let own = piece.drawn.iter().map(|drawn| (meshes.get(&drawn.mesh).cloned(), drawn.solid));
        let own = own.map(|(mesh, solid)| (mesh.unwrap_or_else(|| Mesh::from(Triangle3d::default())), solid));
        Self { meshes: own.collect(), plane: plane.within(&piece.place) }
    }

    fn triangles(&self) -> usize {
        self.meshes.iter().map(|(mesh, _)| slice::triangles(mesh)).sum()
    }

    pub fn cut(self) -> Option<Done> {
        let from = stopwatch();
        let models: Vec<_> = self.meshes.iter().map(|(mesh, solid)| (mesh, *solid)).collect();
        let halves = slice::halve(&models, &self.plane, 1.0)?;
        let shadows = halves.each_ref().map(|half| {
            let solid = half.models.iter().filter(|(index, _)| self.meshes[*index].1);
            shadows::simple(solid.map(|(_, mesh)| mesh).chain(&half.face))
        });
        Some(Done { halves, shadows, took: from.elapsed().as_secs_f32() * 1000.0 })
    }
}

/// Cuts what is to be cut, a little in each frame, and lets it fall apart once it is.
pub fn sever(mut commands: Commands, time: Res<Time>, mut bench: Bench, mut all: Query<(Entity, &mut Severing, &ChildOf)>) {
    let (now, seconds) = (time.elapsed_secs(), time.delta_secs());
    let mut sent = 0;
    for (owner, mut severing, parent) in &mut all {
        let from = stopwatch();
        let severing = &mut *severing;
        severing.age += seconds;
        let drift = severing.velocity * seconds;
        // It hangs in the air, and hardly moves.
        severing.velocity *= (-6.0 * seconds).exp();
        for (piece, entity, _) in &mut severing.pieces {
            piece.place.translation += drift;
            piece.joint += drift;
            commands.entity(*entity).insert(piece.place);
        }
        let Some(plane) = &mut severing.plane else { continue };
        plane.at += drift;
        let plane = *plane;
        severing.since += seconds;
        let mut copied = 0;
        let mut busy = false;
        for (piece, _, work) in &mut severing.pieces {
            match work {
                Work::Waiting => {
                    busy = true;
                    if copied > A_FRAME {
                        continue;
                    }
                    let copy = Copied::of(piece, &plane, &bench.meshes);
                    copied += copy.triangles();
                    severing.took.triangles += copy.triangles();
                    severing.took.pieces += 1;
                    *work = Work::Running(AsyncComputeTaskPool::get().spawn(async move { copy.cut() }));
                }
                Work::Running(task) => {
                    let Some(done) = block_on(poll_once(task)) else {
                        busy = true;
                        continue;
                    };
                    let Some(done) = done else {
                        // Its box was on both sides and it was not.
                        *work = Work::Whole(usize::from(plane.off(piece.middle()) < 0.0));
                        continue;
                    };
                    severing.took.beside += done.took;
                    severing.took.longest = severing.took.longest.max(done.took);
                    *work = Work::Cut(Box::new(Cut::of(done, &piece.drawn, &mut severing.post, &bench.meshes)));
                }
                _ => {}
            }
        }
        busy |= !severing.post.send(&mut bench.meshes, &mut sent);
        if !busy && severing.since >= severing.holds {
            fall_apart(&mut commands, &mut bench, now, owner, severing, plane, parent.0);
        }
        let took = from.elapsed().as_secs_f32() * 1000.0;
        severing.took.frame = severing.took.frame.max(took);
        if !busy && severing.since >= severing.holds {
            let Took { beside, longest, frame, pieces, triangles } = severing.took;
            info!(
                "cut {pieces} of {} pieces, {triangles} triangles: {beside:.1} ms on other threads, the longest {longest:.1}, \
                 and at most {frame:.1} ms in one frame",
                severing.pieces.len()
            );
            commands.entity(owner).remove::<Severing>();
        }
    }
}

/// Which half of which pieces still hang together, each with the pieces in it and the side they are on.
fn hang_together(pieces: &[(Piece, Entity, Work)], plane: &Plane) -> Vec<Vec<(usize, usize)>> {
    let is_cut = |index: usize| matches!(pieces[index].2, Work::Cut(_));
    let mut group: Vec<usize> = (0..pieces.len() * 2).collect();
    fn first(group: &mut [usize], mut one: usize) -> usize {
        while group[one] != one {
            group[one] = group[group[one]];
            one = group[one];
        }
        one
    }
    let side_of = |index: usize| if let Work::Whole(side) = pieces[index].2 { Some(side) } else { None };
    for (index, (piece, ..)) in pieces.iter().enumerate() {
        let Some(parent) = piece.parent else { continue };
        let at_joint = usize::from(plane.off(piece.joint) < 0.0);
        let (own, other) = match (side_of(index), side_of(parent)) {
            (Some(own), Some(other)) => (own, other),
            (Some(own), None) => (own, own),
            (None, Some(other)) => (other, other),
            (None, None) => (at_joint, at_joint),
        };
        if own == other {
            let (a, b) = (first(&mut group, index * 2 + own), first(&mut group, parent * 2 + other));
            group[a] = b;
        }
    }
    let mut found: Vec<(usize, Vec<(usize, usize)>)> = Vec::new();
    for index in 0..pieces.len() {
        for side in 0..2 {
            if !is_cut(index) && side_of(index) != Some(side) {
                continue;
            }
            let of = first(&mut group, index * 2 + side);
            match found.iter_mut().find(|(known, _)| *known == of) {
                Some((_, all)) => all.push((index, side)),
                None => found.push((of, vec![(index, side)])),
            }
        }
    }
    found.into_iter().map(|(_, all)| all).collect()
}

fn fall_apart(
    commands: &mut Commands,
    bench: &mut Bench,
    now: f32,
    owner: Entity,
    severing: &mut Severing,
    plane: Plane,
    root: Entity,
) {
    let pieces = &severing.pieces;
    let mut total = 0.0;
    for (index, group) in hang_together(pieces, &plane).into_iter().enumerate() {
        let side = group[0].1;
        let away = if side == 0 { plane.out } else { -plane.out };
        // Where all of it is, by how much there is of each piece.
        let (mut mass, mut middle) = (0.0, Vec3::ZERO);
        let mut points: Vec<Vec3> = Vec::new();
        let mut face: Option<(Vec3, Vec3)> = None;
        for &(index, side) in &group {
            let (piece, _, work) = &pieces[index];
            let (bulk, at, ends) = match work {
                Work::Cut(cut) => {
                    let bounds = cut.bounds[side];
                    let share =
                        ((bounds.1 - bounds.0) / (piece.bounds.1 - piece.bounds.0).max(Vec3::splat(0.01))).element_product();
                    let ends = corners(bounds).map(|at| {
                        // The box reaches over the cut, and what is there is gone.
                        let at = piece.place.transform_point(at);
                        at - plane.out * if side == 0 { plane.off(at).min(0.0) } else { plane.off(at).max(0.0) }
                    });
                    if let Some((at, reach)) = cut.cut {
                        let (at, reach) = (piece.place.transform_point(at), Vec3::splat(reach * piece.place.scale.max_element()));
                        let (low, high) = face.unwrap_or((Vec3::MAX, Vec3::MIN));
                        face = Some((low.min(at - reach), high.max(at + reach)));
                    }
                    let middle = ends.iter().sum::<Vec3>() / 8.0;
                    (piece.bulk() * share.clamp(0.02, 1.0), middle, ends)
                }
                _ => (piece.bulk(), piece.middle(), piece.corners()),
            };
            mass += bulk;
            middle += at * bulk;
            if !piece.soft || group.iter().all(|(index, _)| pieces[*index].0.soft) {
                points.extend(ends);
            }
        }
        middle /= mass;
        total += mass;
        let points: Vec<_> = points.iter().map(|at| at - middle).collect();
        let chunk = commands.spawn((Transform::from_translation(middle), Visibility::default(), ChildOf(root))).id();
        for &(index, side) in &group {
            let (piece, entity, work) = &pieces[index];
            let place = piece.place.with_translation(piece.place.translation - middle);
            match work {
                Work::Cut(cut) => {
                    let half = commands.spawn((place, Visibility::default(), ChildOf(chunk))).id();
                    put_up(commands, bench, half, &cut.drawn[side], cut.shadow[side].as_ref());
                    for (mesh, inside, lasts) in cut.open(side, severing.inside) {
                        let paint = MeshMaterial3d(bench.insides.of(inside));
                        // It glows from where the blade has already been.
                        let at = cut.cut.map_or(place.translation + middle, |(at, _)| piece.place.transform_point(at));
                        let born = severing.slowly.as_ref().map_or(now, |slowly| (slowly.passes)(at));
                        let hot = (Hot { born, lasts }, MeshTag::new(if born > now { 0 } else { 255 }), NotShadowCaster);
                        commands.spawn((Mesh3d(mesh.clone()), paint, hot, ChildOf(half)));
                    }
                }
                _ => {
                    commands.entity(*entity).insert((place, ChildOf(chunk)));
                }
            }
        }
        // The outer half is thrown the way the blade went, and all of them a little apart.
        let mut swing = severing.swing;
        // Cut from top to bottom, neither half can stand on its one leg.
        let topples = 0.12 + 0.5 * (1.0 - plane.out.y.abs());
        swing -= plane.out * swing.dot(plane.out);
        let small = (0.02 / (mass / total.max(mass))).clamp(1.0, 2.2);
        let (free, hard) = severing.slowly.as_ref().map_or((now, severing.parts), |slowly| (slowly.lets_go, slowly.hard));
        let velocity = (away * 6.0 * small + swing * if side == 0 { 5.0 } else { -1.2 }) * hard + severing.velocity;
        let spin = plane.out.cross(swing) * if side == 0 { 0.2 } else { -0.08 }
            + away.cross(Vec3::Y) * -topples * small
            + Vec3::Y * 0.05 * (index as f32 - 1.0);
        let over = if side == 0 { Vec3::Y.cross(swing.with_y(0.0).normalize_or(Vec3::X)) * severing.topples } else { Vec3::ZERO };
        let spin = spin * hard + over;
        let face = face.map(|(low, high)| {
            let at = (low + high) / 2.0;
            (at - plane.out * plane.off(at) - middle, -away, low.distance(high) * 0.32)
        });
        let rooted = severing.rooted && side == 1;
        let whole = Chunk::new(owner, mass, &points);
        commands.entity(chunk).insert(Chunk { velocity, spin, free, rooted, face, side, ..whole });
    }
    for (_, entity, work) in pieces {
        if matches!(work, Work::Cut(_)) {
            commands.entity(*entity).despawn();
        }
    }
}

/// Of many points only those that are the furthest out some way.
fn furthest(points: &[Vec3]) -> Vec<Vec3> {
    let mut found: Vec<Vec3> = Vec::new();
    for x in -2..=2i32 {
        for y in -2..=2i32 {
            for z in -2..=2i32 {
                if x.abs().max(y.abs()).max(z.abs()) != 2 || (x * y * z) % 2 != 0 {
                    continue;
                }
                let way = Vec3::new(x as f32, y as f32, z as f32);
                let best = points.iter().copied().max_by(|a, b| a.dot(way).total_cmp(&b.dot(way)));
                if let Some(best) = best.filter(|best| found.iter().all(|known| known.distance_squared(*best) > 0.2)) {
                    found.push(best);
                }
            }
        }
    }
    found
}

/// A push at a place on a chunk, along `out`, that stops what comes in there. Returns how hard it was.
fn push(chunk: &mut Chunk, turn: Quat, arm: Vec3, out: Vec3, bounce: f32, rough: f32) {
    let own = |v: Vec3| turn * ((turn.inverse() * v) * chunk.turns);
    let speed = chunk.velocity + chunk.spin.cross(arm);
    let into = speed.dot(out);
    if into >= 0.0 {
        return;
    }
    let give = |way: Vec3| 1.0 / chunk.mass + own(arm.cross(way)).cross(arm).dot(way);
    let hard = -(1.0 + if into < -4.0 { bounce } else { 0.0 }) * into / give(out);
    let side = speed - out * into;
    let slide = side.normalize_or_zero();
    let drag = if slide == Vec3::ZERO { 0.0 } else { (side.length() / give(slide)).min(hard * rough) };
    let all = out * hard - slide * drag;
    let turned = own(arm.cross(all));
    chunk.velocity += all / chunk.mass;
    chunk.spin += turned;
}

/// Lets what came apart fall, slide off each other, and come to rest.
pub fn fall(mut commands: Commands, time: Res<Time>, loose: Res<Loose>, mut chunks: Query<(Entity, &mut Chunk, &mut Transform)>) {
    let seconds = time.delta_secs().min(0.05);
    if seconds == 0.0 || chunks.is_empty() {
        return;
    }
    let steps = (seconds * 120.0).ceil().max(1.0);
    let step = seconds / steps;
    let now = time.elapsed_secs();
    let mut all: Vec<_> = chunks.iter_mut().filter(|(_, chunk, _)| chunk.free <= now).collect();
    for _ in 0..steps as u32 {
        for (_, chunk, place) in &mut all {
            if chunk.still > 0.5 || chunk.rooted {
                continue;
            }
            let chunk = &mut **chunk;
            if !loose.weightless {
                chunk.velocity.y -= GRAVITY * step;
            }
            chunk.spin *= 1.0 - 0.25 * step;
            let turn = place.rotation;
            let mut deepest: Option<(Vec3, f32)> = None;
            for index in 0..chunk.points.len() {
                let arm = turn * chunk.points[index];
                let Some((out, far)) = loose.way_out(place.translation + arm) else { continue };
                let into = -(chunk.velocity + chunk.spin.cross(arm)).dot(out);
                if into > 9.0 && chunk.struck.is_none_or(|(_, most)| into > most) {
                    chunk.struck = Some((place.translation + arm, into));
                }
                push(chunk, turn, arm, out, 0.16, 0.55);
                if deepest.is_none_or(|(_, most)| far > most) {
                    deepest = Some((out, far));
                }
            }
            if let Some((out, far)) = deepest {
                place.translation += out * (far - 0.02).max(0.0) * 0.35;
                let settled = (-3.0 * step).exp();
                chunk.spin *= settled;
                chunk.velocity *= (-0.8 * step).exp();
                let calm = chunk.velocity.length() < 0.9 && chunk.spin.length() < 0.12;
                chunk.still = if calm { chunk.still + step } else { 0.0 };
            }
        }
        // One half lies on the cut of the other, and slides down it.
        for one in 0..all.len() {
            for other in 0..all.len() {
                if let Ok([(_, a, at), (_, b, on)]) = all.get_disjoint_mut([one, other]) {
                    rest_on((a, at), (b, on));
                }
            }
        }
        for (_, chunk, place) in &mut all {
            if chunk.still > 0.5 || chunk.rooted {
                continue;
            }
            place.translation += chunk.velocity * step;
            place.rotation = (Quat::from_scaled_axis(chunk.spin * step) * place.rotation).normalize();
        }
    }
    for (entity, chunk, place) in &mut all {
        chunk.age += seconds;
        if chunk.age > STAYS {
            commands.entity(*entity).despawn();
        } else if chunk.age > STAYS - 0.7 {
            place.scale = Vec3::splat(((STAYS - chunk.age) / 0.7).max(0.001));
        }
    }
}

/// Keeps the outer half of something from sinking through the cut of the inner one.
fn rest_on((a, at): (&mut Chunk, &mut Transform), (b, on): (&mut Chunk, &mut Transform)) {
    /// Deeper than this it isn't lying on it but beside it.
    const DEEP: f32 = 1.6;
    if a.of != b.of || a.side != 0 || b.side != 1 || a.age > 3.0 {
        return;
    }
    let Some((face, out, reach)) = b.face else { return };
    let (face, out) = (on.translation + on.rotation * face, on.rotation * out);
    for index in 0..a.points.len() {
        let arm = at.rotation * a.points[index];
        let place = at.translation + arm;
        let off = out.dot(place - face);
        let aside = (place - face - out * off).length();
        if !(-DEEP..0.0).contains(&off) || aside > reach {
            continue;
        }
        // As if the lower half stood fast. It gets a share of the push.
        let before = a.velocity;
        push(a, at.rotation, arm, out, 0.0, 0.12);
        let given = (before - a.velocity) * a.mass;
        if !b.rooted {
            b.velocity += given / b.mass * 0.5;
        }
        at.translation -= out * off * 0.12;
    }
}

/// Lets what glows cool down.
pub fn cool(
    time: Res<Time>,
    mut hot: Query<(&Hot, &mut MeshTag, &mut Visibility, &MeshMaterial3d<CutMaterial>)>,
    insides: Res<Insides>,
) {
    let skin = insides.of(Inside::Skin);
    for (hot, mut tag, mut visibility, paint) in &mut hot {
        let age = time.elapsed_secs() - hot.born;
        let left = if age < 0.0 { 0.0 } else { (-age / hot.lasts).exp() };
        let value = (left * 255.0) as u32;
        if tag.value != value {
            tag.value = value;
        }
        // Cold skin is only a layer over the paint that nobody sees.
        if paint.0 == skin {
            visibility.set_if_neq(if left < 0.03 { Visibility::Hidden } else { Visibility::Inherited });
        }
    }
}

/// Triangles that go to the graphics card in one frame. More would hold up the game.
const POSTS: usize = 12_000;

/// New models on their way to the graphics card, a few in each frame. Whatever is made of them waits until all are there.
#[derive(Default)]
pub(crate) struct Post(Vec<(Handle<Mesh>, Mesh)>);

impl Post {
    pub(crate) fn add(&mut self, meshes: &Assets<Mesh>, mesh: Mesh) -> Handle<Mesh> {
        let handle = meshes.reserve_handle();
        self.0.push((handle.clone(), mesh));
        handle
    }

    /// Whether everything is there. `sent` counts what has gone in this frame.
    pub(crate) fn send(&mut self, meshes: &mut Assets<Mesh>, sent: &mut usize) -> bool {
        while *sent < POSTS
            && let Some((handle, mesh)) = self.0.pop()
        {
            *sent += slice::triangles(&mesh);
            let _ = meshes.insert(&handle, mesh);
        }
        self.0.is_empty()
    }
}

/// What a blast has left of a building, and what it tore out.
struct Blew {
    post: Post,
    left: Vec<Drawn>,
    shadow: Option<Handle<Mesh>>,
    lump: Vec<Drawn>,
    torn: Option<Handle<Mesh>>,
    falls: Option<Handle<Mesh>>,
    took: f32,
}

/// What a blast is to tear out, worked out beside the game.
#[derive(Component)]
pub struct Blasting {
    task: Option<Task<Option<(slice::Blown, [Option<Mesh>; 2], f32)>>>,
    blew: Option<Blew>,
    of: Vec<Drawn>,
    place: Transform,
    goes: Goes,
    owner: Entity,
}

/// What becomes of something that is torn out of a building.
#[derive(Clone, Copy)]
pub enum Goes {
    /// A blast went in this way, and it flies to bits.
    Bursts(Vec3),
    /// All that is above has lost its hold, and comes down as one.
    Falls(Drop),
}

/// The way down for something as large as a house.
#[derive(Clone, Copy)]
pub struct Drop {
    /// The box that it is in, and the height that it comes down to.
    pub min: Vec3,
    pub max: Vec3,
    pub low: f32,
    /// The way it topples, along x or z. Nothing if it goes straight down. If it swings, this end goes down first, and the
    /// other one stays up.
    pub way: Vec3,
    pub swings: bool,
    /// When it came loose, as [`Time::elapsed_secs`] has it, and how many seconds it takes.
    pub born: f32,
    pub takes: f32,
}

impl Drop {
    /// Where it has got to, as what is done to all of it.
    fn at(&self, now: f32) -> Transform {
        let share = ((now - self.born) / self.takes).clamp(0.0, 1.0);
        let middle = (self.min + self.max) / 2.0;
        if self.way == Vec3::ZERO {
            // It never goes down quite level.
            let lean = Quat::from_scaled_axis(Vec3::new(0.05, 0.0, -0.035) * share);
            let down = Vec3::Y * (self.min.y - self.low) * share * share;
            return Transform { translation: middle - lean * middle - down, rotation: lean, scale: Vec3::ONE };
        }
        let half = (self.max - self.min) / 2.0 * self.way;
        if self.swings {
            let hinge = (middle - half).with_y(self.min.y);
            let far = ((self.min.y - self.low) / (half.length() * 2.0)).min(1.0).asin();
            let turn = Quat::from_axis_angle(Vec3::Y.cross(self.way), far * share * share);
            return Transform { translation: hinge - turn * hinge, rotation: turn, scale: Vec3::ONE };
        }
        // Over the edge of its foot, slowly at first, and off what is left of the foot by the time it lies there.
        let edge = (middle + half).with_y(self.min.y);
        let lean = 0.05 * share + 0.95 * share.powi(3);
        let turn = Quat::from_axis_angle(Vec3::Y.cross(self.way), lean * std::f32::consts::FRAC_PI_2);
        let down = Vec3::Y * (self.min.y - self.low) * share.powf(1.5);
        Transform { translation: edge - turn * edge - down, rotation: turn, scale: Vec3::ONE }
    }

    fn is_down(&self, now: f32) -> bool {
        now - self.born >= self.takes
    }
}

/// A building or whatever else stands still and can have holes blown into it.
#[derive(Component)]
pub struct Breakable {
    pub drawn: Vec<Drawn>,
    pub place: Transform,
    /// What it was drawn as before the first hole. That is only hidden, for when it is whole again.
    pub whole: Vec<Entity>,
    /// What is drawn of it since.
    shown: Vec<Entity>,
    /// Lumps that still have to be torn out, one after another.
    pub waiting: Vec<(Vec<Plane>, Goes)>,
    busy: bool,
}

/// The models of buildings.
#[derive(SystemParam)]
pub struct Standing<'w, 's> {
    models: Query<
        'w,
        's,
        (
            Entity,
            &'static Mesh3d,
            &'static Transform,
            Option<&'static MeshMaterial3d<ColonyMaterial>>,
            Option<&'static MeshMaterial3d<FrostMaterial>>,
        ),
        (Without<Rehearsal>, Or<(With<MeshMaterial3d<ColonyMaterial>>, With<MeshMaterial3d<FrostMaterial>>, With<Caster>)>),
    >,
    paints: Res<'w, Assets<ColonyMaterial>>,
}

impl Breakable {
    /// Whether it is one of the ice's own blocks.
    pub(crate) fn is_ice(&self) -> bool {
        matches!(self.drawn.first(), Some(Drawn { paint: Paint::Frost(_), .. }))
    }
}

impl Standing<'_, '_> {
    /// The building whose models all stand at this place, which is the middle of its foot.
    pub fn at(&self, foot: Vec3) -> Option<Breakable> {
        let own: Vec<_> =
            self.models.iter().filter(|(_, _, place, ..)| place.translation.distance_squared(foot) < 0.01).collect();
        let place = *own.first()?.2;
        let drawn = own.iter().filter_map(|(_, mesh, _, paint, frost)| {
            if let Some(frost) = frost {
                return Some(Drawn { mesh: mesh.0.clone(), paint: Paint::Frost(frost.0.clone()), solid: true, tag: 0 });
            }
            let paint = &(*paint)?.0;
            let solid = self.paints.get(paint).is_none_or(|paint| paint.base.alpha_mode == AlphaMode::Opaque);
            Some(Drawn { mesh: mesh.0.clone(), paint: Paint::Colony(paint.clone()), solid, tag: 0 })
        });
        let (drawn, whole) = (drawn.collect(), own.iter().map(|(entity, ..)| *entity).collect());
        Some(Breakable { drawn, place, whole, shown: Vec::new(), waiting: Vec::new(), busy: false })
    }
}

/// The sides of a box as they are, for something to fall off along them.
pub fn block(min: Vec3, max: Vec3) -> Vec<Plane> {
    let sides = [Vec3::X, Vec3::Y, Vec3::Z];
    sides.into_iter().flat_map(|out| [Plane::new(max, out), Plane::new(min, -out)]).collect()
}

/// An uneven lump round a box, for a blast to tear out. `half` is half its size, along the world's axes.
///
/// Its top and its bottom come first, then its other sides, and its edges and corners last: each cut goes through all
/// that the ones before it left, and this way that is soon not much.
pub fn lump(at: Vec3, half: Vec3, dice: &mut crate::fx::Dice) -> Vec<Plane> {
    let part = |index: i32| Vec3::new((index / 9 - 1) as f32, (index % 3 - 1) as f32, (index / 3 % 3 - 1) as f32);
    let mut ways: Vec<Vec3> = (0..27).map(part).filter(|way| *way != Vec3::ZERO).collect();
    ways.sort_by_key(|way| (way.length_squared() as u32, way.y == 0.0));
    let mut sides = Vec::with_capacity(ways.len());
    for way in ways {
        // A side of the box as it is, an edge or a corner knocked off, and none of them straight.
        let far = match way.length_squared() as u32 {
            1 => dice.range(0.98, 1.1),
            2 => dice.range(0.72, 0.86) * 2.0,
            _ => dice.range(0.62, 0.8) * 3.0,
        };
        let out = way / half;
        let far = far / out.length();
        let out = (out.normalize() + dice.ball() * 0.16).normalize();
        sides.push(Plane::new(at + out * far, out));
    }
    sides
}

/// Tears lumps out of what was struck.
pub fn blast(
    mut commands: Commands,
    time: Res<Time>,
    mut bench: Bench,
    mut struck: Query<(Entity, &mut Breakable)>,
    mut working: Query<(Entity, &mut Blasting)>,
) {
    let now = time.elapsed_secs();
    let mut sent = 0;
    for (entity, mut work) in &mut working {
        if let Some(task) = &mut work.task {
            let Some(done) = block_on(poll_once(task)) else { continue };
            work.task = None;
            // Its walls are a part of the building from now on, so that the next hole beside it goes through them.
            let born = if matches!(work.goes, Goes::Falls(_)) { f32::MIN } else { now };
            let walls = Paint::Open(bench.insides.of(Inside::Rooms), born);
            work.blew = done.map(|(blown, [shadow, falls], took)| {
                let mut post = Post::default();
                let mut add = |mesh| post.add(&bench.meshes, mesh);
                let [mut left, lump] = [blown.models, blown.lump].map(|all| -> Vec<Drawn> {
                    all.into_iter().map(|(index, mesh)| Drawn { mesh: add(mesh), ..work.of[index].clone() }).collect()
                });
                left.extend(blown.hole.map(|hole| Drawn { mesh: add(hole), paint: walls, solid: true, tag: 0 }));
                let [shadow, torn, falls] = [shadow, blown.torn, falls].map(|mesh| mesh.map(&mut add));
                Blew { post, left, shadow, lump, torn, falls, took }
            });
        }
        if let Some(blew) = &mut work.blew
            && !blew.post.send(&mut bench.meshes, &mut sent)
        {
            continue;
        }
        commands.entity(entity).despawn();
        let Ok((owner, mut breakable)) = struck.get_mut(work.owner) else { continue };
        breakable.busy = false;
        let Some(Blew { left, shadow, lump, torn, falls, took, .. }) = work.blew.take() else { continue };
        for old in &breakable.whole {
            commands.entity(*old).try_insert(Visibility::Hidden);
        }
        breakable.shown.drain(..).for_each(|old| commands.entity(old).despawn());
        let whole = commands.spawn((work.place, Visibility::default(), ChildOf(owner))).id();
        put_up(&mut commands, &mut bench, whole, &left, shadow.as_ref());
        breakable.drawn = left;
        breakable.shown.push(whole);
        let piece = commands.spawn((Transform::default(), Visibility::default(), ChildOf(owner))).id();
        if let Goes::Falls(drop) = work.goes {
            let whole = commands.spawn((work.place, Visibility::default(), ChildOf(piece))).id();
            let paint = Paint::Open(bench.insides.of(Inside::Rooms), f32::MIN);
            let torn = torn.iter().map(|torn| Drawn { mesh: torn.clone(), paint: paint.clone(), solid: true, tag: 0 });
            let all: Vec<_> = lump.iter().cloned().chain(torn).collect();
            put_up(&mut commands, &mut bench, whole, &all, falls.as_ref());
            commands.entity(piece).insert(drop.at(now));
        }
        commands.entity(piece).insert(Torn { drawn: lump, torn, goes: work.goes, place: work.place });
        let of = |all: &[Drawn]| all.iter().filter_map(|one| bench.meshes.get(&one.mesh)).map(slice::triangles).sum::<usize>();
        info!("blew a hole: {took:.1} ms on another thread, {} triangles of the building are left", of(&breakable.drawn));
    }
    for (owner, mut breakable) in &mut struck {
        if breakable.busy || breakable.waiting.is_empty() {
            continue;
        }
        let (lump, goes) = breakable.waiting.remove(0);
        breakable.busy = true;
        let place = breakable.place;
        let of = breakable.drawn.clone();
        let copied: Vec<_> = of.iter().map(|drawn| (bench.meshes.get(&drawn.mesh).cloned(), drawn.solid)).collect();
        let inner: Vec<_> = of.iter().map(|drawn| matches!(drawn.paint, Paint::Open(..))).collect();
        let task = AsyncComputeTaskPool::get().spawn(async move {
            let from = stopwatch();
            let lump: Vec<Plane> = lump.iter().map(|side| side.within(&place)).collect();
            let copied: Vec<_> = copied.into_iter().map(|(mesh, solid)| mesh.map(|mesh| (mesh, solid))).collect::<Option<_>>()?;
            let models: Vec<_> = copied.iter().map(|(mesh, solid): &(Mesh, bool)| (mesh, *solid)).collect();
            let blown = slice::blow(&models, &lump)?;
            let built =
                |all: &[(usize, Mesh)]| shadows::simple(all.iter().filter(|(index, _)| !inner[*index]).map(|(_, mesh)| mesh));
            let falls = if matches!(goes, Goes::Falls(_)) { built(&blown.lump) } else { None };
            let shadows = [built(&blown.models), falls];
            Some((blown, shadows, from.elapsed().as_secs_f32() * 1000.0))
        });
        commands.spawn((Blasting { task: Some(task), blew: None, of, place, goes, owner }, ChildOf(owner)));
    }
}

/// The lump out of a building, before it comes apart.
#[derive(Component)]
pub struct Torn {
    drawn: Vec<Drawn>,
    torn: Option<Handle<Mesh>>,
    goes: Goes,
    place: Transform,
}

/// How often a lump is cut again on its way out, and what falls as one when it lands.
const TIMES: (usize, usize) = (4, 5);
/// How large a block is of what was cut, since the rest of it is dust by then, and how long it lies there.
const LEFT: (f32, f32) = (0.42, 0.72);
const RUBBLE_STAYS: f32 = 5.0;
/// The same for what falls as one.
const FELL: (f32, f32) = (0.85, 1.0);

/// Moves what comes down as one.
pub fn come_down(time: Res<Time>, mut torn: Query<(&Torn, &mut Transform)>) {
    for (torn, mut place) in &mut torn {
        if let Goes::Falls(drop) = torn.goes {
            *place = drop.at(time.elapsed_secs());
        }
    }
}

/// Breaks a lump into blocks and throws them out. One that falls breaks when it lands.
pub fn crumble(
    mut commands: Commands,
    time: Res<Time>,
    mut bench: Bench,
    mut torn: Query<(Entity, &Torn, &ChildOf, Option<&mut Crumbling>)>,
) {
    let now = time.elapsed_secs();
    let mut sent = 0;
    for (entity, lump, parent, crumbling) in &mut torn {
        let Some(mut crumbling) = crumbling else {
            let models = lump.drawn.iter().map(|drawn| (bench.meshes.get(&drawn.mesh).cloned(), true));
            let models: Vec<_> = models.chain(lump.torn.iter().map(|torn| (bench.meshes.get(torn).cloned(), false))).collect();
            let seed = (now * 1000.0) as u32 | 1;
            let times = if matches!(lump.goes, Goes::Bursts(_)) { TIMES.0 } else { TIMES.1 };
            let task = AsyncComputeTaskPool::get().spawn(async move { shatter(models, seed, times) });
            commands.entity(entity).insert(Crumbling { task: Some(task), blocks: Vec::new(), post: Post::default() });
            continue;
        };
        let crumbling = &mut *crumbling;
        if let Some(task) = &mut crumbling.task {
            let Some(blocks) = block_on(poll_once(task)) else { continue };
            crumbling.task = None;
            let mut add = |(index, mesh)| (index, crumbling.post.add(&bench.meshes, mesh));
            let posted = blocks.into_iter().map(|Block { models, bounds }| (models.into_iter().map(&mut add).collect(), bounds));
            crumbling.blocks = posted.collect();
        }
        // What falls has the whole way down for this.
        if !crumbling.post.send(&mut bench.meshes, &mut sent) || matches!(lump.goes, Goes::Falls(drop) if !drop.is_down(now)) {
            continue;
        }
        let blocks = std::mem::take(&mut crumbling.blocks);
        commands.entity(entity).despawn();
        let (lies, left) = match lump.goes {
            Goes::Bursts(_) => (lump.place, LEFT),
            Goes::Falls(drop) => (drop.at(now) * lump.place, FELL),
        };
        let mut dice = crate::fx::Dice((now * 777.0) as u32 | 1);
        for (models, bounds) in blocks {
            let middle = (bounds.0 + bounds.1) / 2.0;
            let size = dice.range(left.0, left.1);
            let half = (bounds.1 - bounds.0) / 2.0 * size;
            let at = lies.transform_point(middle);
            let mass = half.element_product().abs().max(0.05) * 8.0;
            let points = furthest(&corners((-half * 0.8, half * 0.8)).map(|at| lies.rotation * at));
            let square = half * half;
            let stubborn = Vec3::new(square.y + square.z, square.x + square.z, square.x + square.y).max(Vec3::splat(0.2)) / 3.0;
            let out = match lump.goes {
                // Most of it is thrown back out of the hole, toward where the shot came from.
                Goes::Bursts(way) => -way * dice.range(8.0, 34.0) + dice.ball() * 15.0 + Vec3::Y * dice.range(0.0, 9.0),
                // It bursts apart where it lies, and still has some of its speed.
                Goes::Falls(drop) => drop.way * dice.range(2.0, 14.0) + dice.ball() * 9.0 + Vec3::Y * dice.range(3.0, 13.0),
            };
            let chunk = Chunk {
                rooted: false,
                struck: None,
                free: 0.0,
                of: entity,
                velocity: out,
                spin: dice.ball() * 2.6,
                mass,
                turns: stubborn.recip() / mass,
                points,
                face: None,
                side: 1,
                age: STAYS - RUBBLE_STAYS - dice.range(0.0, 2.0),
                still: 0.0,
            };
            let block = commands.spawn((chunk, Transform::from_translation(at), Visibility::default(), ChildOf(parent.0))).id();
            let turn = Transform { translation: lies.rotation * -middle * size, scale: Vec3::splat(size), ..lies };
            let inside = commands.spawn((turn, Visibility::default(), ChildOf(block))).id();
            for (index, mesh) in models {
                if let Some(drawn) = lump.drawn.get(index) {
                    put_up(&mut commands, &mut bench, inside, &[Drawn { mesh, ..drawn.clone() }], None);
                } else {
                    let paint = MeshMaterial3d(bench.insides.of(Inside::Rubble));
                    // Nothing burned what only fell.
                    let (born, tag) = if matches!(lump.goes, Goes::Falls(_)) { (f32::MIN, 0) } else { (now, 255) };
                    let hot = (Hot { born, lasts: 0.8 }, MeshTag::new(tag), NotShadowCaster);
                    commands.spawn((Mesh3d(mesh), paint, hot, ChildOf(inside)));
                }
            }
        }
    }
}

/// The blocks that a lump goes to: first at work on them, and then on their way to the graphics card.
#[derive(Component)]
pub struct Crumbling {
    task: Option<Task<Vec<Block>>>,
    /// The same as in a [`Block`].
    blocks: Vec<(Vec<(usize, Handle<Mesh>)>, (Vec3, Vec3))>,
    post: Post,
}

/// A piece of a lump: its models by their place in the lump's list, and all faces after them.
struct Block {
    models: Vec<(usize, Mesh)>,
    bounds: (Vec3, Vec3),
}

fn shatter(models: Vec<(Option<Mesh>, bool)>, seed: u32, times: usize) -> Vec<Block> {
    let mut dice = crate::fx::Dice(seed);
    let faces = models.len();
    let models: Vec<_> = models.into_iter().enumerate().filter_map(|(index, (mesh, _))| Some((index, mesh?))).collect();
    let around = |models: &[(usize, Mesh)]| {
        let ends = models.iter().filter_map(|(_, mesh)| slice::ends(mesh));
        ends.fold((Vec3::MAX, Vec3::MIN), |(low, high), (a, b)| (low.min(a), high.max(b)))
    };
    let mut blocks = vec![Block { bounds: around(&models), models }];
    for _ in 0..times {
        let mut next = Vec::new();
        for block in blocks {
            let (low, high) = block.bounds;
            // Across its longest side, more or less.
            let long = (high - low).max_position();
            let mut out = Vec3::ZERO;
            out[long] = 1.0;
            let at = (low + high) / 2.0 + (high - low) * dice.ball() * 0.2;
            let plane = Plane::new(at, out + dice.ball() * 0.6);
            let list: Vec<_> = block.models.iter().map(|(_, mesh)| (mesh, true)).collect();
            let Some(halves) = slice::halve(&list, &plane, 0.0) else {
                next.push(block);
                continue;
            };
            for half in halves {
                let own = half.models.into_iter().map(|(index, mesh)| (block.models[index].0, mesh));
                let models: Vec<_> = own.chain(half.face.map(|face| (faces, face))).collect();
                next.push(Block { bounds: around(&models), models });
            }
        }
        blocks = next;
    }
    blocks
}

pub(crate) fn plugin(app: &mut App) {
    app.add_plugins(MaterialPlugin::<CutMaterial>::default())
        .init_resource::<Insides>()
        .add_systems(Update, ((sever, fall).chain(), (blast, come_down, crumble).chain(), cool));
}
