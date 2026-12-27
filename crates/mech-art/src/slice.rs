//! Cuts models apart: along a plane, or along the sides of a lump that a blast tears out.
//!
//! It works on the triangles as they are drawn. Those on one side of the plane stay as they are, and those that it
//! goes through are cut in two. What was inside is open then, so the outline that the plane leaves is filled in with
//! a face of its own. Paint, scars and damage lie on the corners and in the part's own space, so both halves
//! keep them.
//!
//! None of it touches the graphics card or the game, so it can all be done beside the game, on other threads.

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, MeshVertexAttribute, PrimitiveTopology, VertexAttributeValues},
    platform::collections::HashMap,
    prelude::*,
};

/// A plane: a place on it, and the way out of it.
#[derive(Clone, Copy, Debug)]
pub struct Plane {
    pub at: Vec3,
    pub out: Vec3,
}

impl Plane {
    pub fn new(at: Vec3, out: Vec3) -> Self {
        Self { at, out: out.normalize_or(Vec3::Y) }
    }

    /// How far a place is on the outer side.
    pub fn off(&self, at: Vec3) -> f32 {
        self.out.dot(at - self.at)
    }

    /// The same plane for what is drawn with this transform, in its own space.
    pub fn within(&self, place: &Transform) -> Self {
        let own = place.compute_affine().inverse();
        let out = Mat3::from_quat(place.rotation).transpose() * self.out * place.scale;
        Self::new(own.transform_point3(self.at), out)
    }

    /// Two directions along it, so that they and the way out are right-handed.
    fn along(&self) -> (Vec3, Vec3) {
        let right = self.out.any_orthonormal_vector();
        (right, self.out.cross(right))
    }
}

/// One of the values that every corner of a model has.
#[derive(Clone)]
enum Column {
    Two(Vec<[f32; 2]>),
    Three(Vec<[f32; 3]>),
    Four(Vec<[f32; 4]>),
    Color(Vec<[u16; 4]>),
}

impl Column {
    fn empty(&self) -> Self {
        match self {
            Self::Two(_) => Self::Two(Vec::new()),
            Self::Three(_) => Self::Three(Vec::new()),
            Self::Four(_) => Self::Four(Vec::new()),
            Self::Color(_) => Self::Color(Vec::new()),
        }
    }

    /// Adds these corners of another.
    fn take(&mut self, from: &Self, corners: &[u32]) {
        match (self, from) {
            (Self::Two(to), Self::Two(from)) => to.extend(corners.iter().map(|i| from[*i as usize])),
            (Self::Three(to), Self::Three(from)) => to.extend(corners.iter().map(|i| from[*i as usize])),
            (Self::Four(to), Self::Four(from)) => to.extend(corners.iter().map(|i| from[*i as usize])),
            (Self::Color(to), Self::Color(from)) => to.extend(corners.iter().map(|i| from[*i as usize])),
            _ => unreachable!("both are the same column"),
        }
    }

    /// Adds a corner between two of another's.
    fn mix(&mut self, from: &Self, [a, b]: [u32; 2], share: f32) {
        fn between<const N: usize>(a: [f32; N], b: [f32; N], share: f32) -> [f32; N] {
            std::array::from_fn(|i| a[i] + (b[i] - a[i]) * share)
        }
        let (a, b) = (a as usize, b as usize);
        match (self, from) {
            (Self::Two(to), Self::Two(from)) => to.push(between(from[a], from[b], share)),
            (Self::Three(to), Self::Three(from)) => to.push(between(from[a], from[b], share)),
            (Self::Four(to), Self::Four(from)) => to.push(between(from[a], from[b], share)),
            (Self::Color(to), Self::Color(from)) => {
                to.push(between(from[a].map(f32::from), from[b].map(f32::from), share).map(|value| value as u16));
            }
            _ => unreachable!("both are the same column"),
        }
    }
}

/// A model that is being cut up.
#[derive(Clone)]
pub struct Solid {
    at: Vec<Vec3>,
    more: Vec<(MeshVertexAttribute, Column)>,
    index: Vec<u32>,
}

/// A line that a plane leaves on a model. What is solid lies to its left, seen from the plane's outer side.
type Line = [Vec3; 2];

impl Solid {
    /// Nothing if it isn't made of triangles that can still be read.
    pub fn of(mesh: &Mesh) -> Option<Self> {
        let mut at = Vec::new();
        let mut more = Vec::new();
        for (attribute, values) in mesh.try_attributes().ok()? {
            let column = match values {
                VertexAttributeValues::Float32x3(all) if attribute.id == Mesh::ATTRIBUTE_POSITION.id => {
                    at = all.iter().copied().map(Vec3::from).collect();
                    continue;
                }
                VertexAttributeValues::Float32x2(all) => Column::Two(all.clone()),
                VertexAttributeValues::Float32x3(all) => Column::Three(all.clone()),
                VertexAttributeValues::Float32x4(all) => Column::Four(all.clone()),
                VertexAttributeValues::Unorm16x4(all) => Column::Color(all.clone()),
                _ => return None,
            };
            more.push((*attribute, column));
        }
        let index = match mesh.try_indices_option().ok()? {
            Some(index) => index.iter().map(|corner| corner as u32).collect(),
            None => (0..at.len() as u32).collect(),
        };
        (!at.is_empty()).then_some(Self { at, more, index })
    }

    pub fn mesh(self) -> Mesh {
        let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.at.iter().map(Vec3::to_array).collect::<Vec<_>>());
        for (attribute, column) in self.more {
            let values = match column {
                Column::Two(all) => VertexAttributeValues::Float32x2(all),
                Column::Three(all) => VertexAttributeValues::Float32x3(all),
                Column::Four(all) => VertexAttributeValues::Float32x4(all),
                Column::Color(all) => VertexAttributeValues::Unorm16x4(all),
            };
            mesh.insert_attribute(attribute, values);
        }
        mesh.with_inserted_indices(Indices::U32(self.index))
    }

    pub fn is_empty(&self) -> bool {
        self.index.is_empty()
    }

    fn like(&self) -> Self {
        let more = self.more.iter().map(|(attribute, column)| (*attribute, column.empty())).collect();
        Self { at: Vec::new(), more, index: Vec::new() }
    }

    fn take(&mut self, from: &Self, corners: &[u32]) {
        self.at.extend(corners.iter().map(|i| from.at[*i as usize]));
        for ((_, to), (_, from)) in self.more.iter_mut().zip(&from.more) {
            to.take(from, corners);
        }
    }

    fn mix(&mut self, from: &Self, corners: [u32; 2], share: f32) -> u32 {
        let [a, b] = corners.map(|i| from.at[i as usize]);
        self.at.push(a.lerp(b, share));
        for ((_, to), (_, from)) in self.more.iter_mut().zip(&from.more) {
            to.mix(from, corners, share);
        }
        self.at.len() as u32 - 1
    }

    /// What of it is on the outer side of a plane, what is on the inner one, and the lines between.
    pub fn split(&self, plane: &Plane) -> ([Self; 2], Vec<Line>) {
        // A corner right on the plane is put on one side, or it would leave triangles with no width.
        let off = |at: &Vec3| {
            let off = plane.off(*at);
            if off.abs() < 1e-5 { 1e-5 } else { off }
        };
        let off: Vec<f32> = self.at.iter().map(off).collect();
        let mut sides = [self.like(), self.like()];
        // Where each corner went, and which of them go where.
        let mut to = vec![u32::MAX; self.at.len()];
        let mut goes: [Vec<u32>; 2] = default();
        for (corner, off) in off.iter().enumerate() {
            let side = &mut goes[usize::from(*off < 0.0)];
            to[corner] = side.len() as u32;
            side.push(corner as u32);
        }
        for (side, goes) in sides.iter_mut().zip(&goes) {
            side.take(self, goes);
        }
        let mut lines = Vec::new();
        for triangle in self.index.as_chunks::<3>().0 {
            let inner = triangle.map(|corner| off[corner as usize] < 0.0);
            if inner[0] == inner[1] && inner[1] == inner[2] {
                sides[usize::from(inner[0])].index.extend(triangle.map(|corner| to[corner as usize]));
                continue;
            }
            // The corner that is alone on its side comes first.
            let alone = if inner[1] == inner[2] {
                0
            } else if inner[0] == inner[2] {
                1
            } else {
                2
            };
            let [a, b, c] = [0, 1, 2].map(|step| triangle[(alone + step) % 3]);
            let share = |other: u32| {
                let (from, to) = (off[a as usize], off[other as usize]);
                from / (from - to)
            };
            let (first, second) = (share(b), share(c));
            let here = usize::from(inner[alone]);
            let own = [([a, b], first), ([a, c], second)];
            let [ab, ac] = own.map(|(ends, share)| sides[here].mix(self, ends, share));
            sides[here].index.extend([to[a as usize], ab, ac]);
            let line = [ab, ac].map(|corner| sides[here].at[corner as usize]);
            let other = &mut sides[1 - here];
            let [ab, ac] = own.map(|(ends, share)| other.mix(self, ends, share));
            let [b, c] = [b, c].map(|corner| to[corner as usize]);
            other.index.extend([ab, b, c, ab, c, ac]);
            // The triangle's front is out of what is solid, which says which way round the line goes.
            let corners = triangle.map(|corner| self.at[corner as usize]);
            let front = (corners[1] - corners[0]).cross(corners[2] - corners[0]);
            let way = plane.out.cross(front);
            let [from, to] = line;
            if from.distance_squared(to) > 1e-8 {
                lines.push(if (to - from).dot(way) >= 0.0 { [from, to] } else { [to, from] });
            }
        }
        (sides, lines)
    }

    /// The part of its surface that is no further than `wide` from a plane, a little raised, as something to glow.
    fn skin(&self, plane: &Plane, wide: f32) -> Option<Mesh> {
        const RAISED: f32 = 0.012;
        let fresh = |at: Vec3| 1.0 - (plane.off(at).abs() / wide).min(1.0);
        let mut made = Face::default();
        for triangle in self.index.as_chunks::<3>().0 {
            let corners = triangle.map(|corner| self.at[corner as usize]);
            if corners.iter().all(|at| fresh(*at) == 0.0) {
                continue;
            }
            let out = (corners[1] - corners[0]).cross(corners[2] - corners[0]).normalize_or_zero();
            made.index.extend([0, 1, 2].map(|corner| made.at.len() as u32 + corner));
            for at in corners {
                made.at.push((at + out * RAISED).to_array());
                made.out.push(out.to_array());
                // The shader works out how near it is from how far off each corner lies.
                made.uv.push([plane.off(at), wide]);
                made.edge.push([1.0; 4]);
            }
        }
        (!made.index.is_empty()).then(|| made.mesh())
    }

    /// Everything of both in one.
    fn with(mut self, other: Self) -> Self {
        let first = self.at.len() as u32;
        let all: Vec<u32> = (0..other.at.len() as u32).collect();
        self.take(&other, &all);
        self.index.extend(other.index.iter().map(|corner| corner + first));
        self
    }
}

/// The face that closes a cut, as it is put together. Its texture coordinates are meters along the plane.
#[derive(Default)]
struct Face {
    at: Vec<[f32; 3]>,
    out: Vec<[f32; 3]>,
    uv: Vec<[f32; 2]>,
    /// The last value is 1 at an edge and 0 away from it.
    edge: Vec<[f32; 4]>,
    index: Vec<u32>,
}

impl Face {
    fn solid(self) -> Solid {
        let more = vec![
            (Mesh::ATTRIBUTE_NORMAL, Column::Three(self.out)),
            (Mesh::ATTRIBUTE_UV_0, Column::Two(self.uv)),
            (Mesh::ATTRIBUTE_COLOR, Column::Four(self.edge)),
        ];
        Solid { at: self.at.into_iter().map(Vec3::from).collect(), more, index: self.index }
    }

    fn mesh(self) -> Mesh {
        self.solid().mesh()
    }

    /// Four corners, counter-clockwise as seen from where `out` points.
    fn quad(&mut self, corners: [Vec3; 4], uv: [Vec2; 4], out: Vec3, edge: [f32; 4]) {
        let first = self.at.len() as u32;
        self.at.extend(corners.map(|at| at.to_array()));
        self.uv.extend(uv.map(|at| at.to_array()));
        self.out.extend([out.to_array(); 4]);
        self.edge.extend(edge.map(|edge| [1.0, 1.0, 1.0, edge]));
        self.index.extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
    }
}

/// A stretch between two lines that is solid, open to the top until one of the two ends.
struct Span {
    left: usize,
    right: usize,
    from: f32,
}

/// Corners nearer than this to each other count as one.
const FINE: f32 = 0.004;

/// Makes one line of those that go on straight into each other. A face that is cut again is made of many triangles, and
/// without this it would have many times as many after every cut.
fn joined(lines: Vec<[Vec2; 2]>) -> Vec<[Vec2; 2]> {
    let key = |at: Vec2| (at / FINE).round().as_ivec2();
    // The line that begins at a place and the one that ends there, if there is only one of each.
    let mut meet: HashMap<IVec2, [Option<Option<usize>>; 2]> = HashMap::default();
    for (index, line) in lines.iter().enumerate() {
        for (at, end) in line.iter().zip(0..) {
            let met = &mut meet.entry(key(*at)).or_default()[end];
            *met = Some(met.is_none().then_some(index));
        }
    }
    let way = |line: usize| (lines[line][1] - lines[line][0]).normalize_or_zero();
    let mut after = vec![None; lines.len()];
    let mut first = vec![true; lines.len()];
    for met in meet.values() {
        if let [Some(Some(next)), Some(Some(line))] = *met
            && way(line).dot(way(next)) > 0.0
            && way(line).perp_dot(way(next)).abs() < 0.002
        {
            after[line] = Some(next);
            first[next] = false;
        }
    }
    let begins = (0..lines.len()).filter(|line| first[*line]);
    let whole = begins.map(|line| {
        let last = std::iter::successors(Some(line), |line| after[*line]).last().unwrap_or(line);
        [lines[line][0], lines[last][1]]
    });
    whole.collect()
}

/// Fills in what the lines go round, facing the plane's outer side. Models are many closed shells pushed into
/// each other, with gaps here and there, so this counts how many shells a place is inside of. Where a shell isn't closed
/// it leaves a gap rather than a sheet right across the mech.
fn fill(lines: &[Line], plane: &Plane, rim: f32) -> Face {
    let (right, up) = plane.along();
    let flat = |at: Vec3| Vec2::new(right.dot(at - plane.at), up.dot(at - plane.at));
    let raise = |at: Vec2| plane.at + right * at.x + up * at.y;
    let mut face = Face::default();
    let lines = joined(lines.iter().map(|line| line.map(flat)).collect());
    // Each as its lower and its upper end, and whether what is solid is to its right.
    let mut slopes: Vec<(Vec2, Vec2, bool)> = Vec::with_capacity(lines.len());
    let mut stops: Vec<f32> = Vec::with_capacity(lines.len() * 2);
    for line in &lines {
        let [from, to] = line.map(|at| Vec2::new(at.x, (at.y / FINE).round() * FINE));
        if from.y == to.y {
            continue;
        }
        stops.extend([from.y, to.y]);
        slopes.push(if from.y < to.y { (from, to, false) } else { (to, from, true) });
    }
    slopes.sort_unstable_by(|a, b| a.0.y.total_cmp(&b.0.y));
    stops.sort_unstable_by(f32::total_cmp);
    stops.dedup();
    let x = |slope: usize, y: f32| {
        let (low, high, _) = slopes[slope];
        low.x + (high.x - low.x) * ((y - low.y) / (high.y - low.y)).clamp(0.0, 1.0)
    };
    let mut close = |span: &Span, to: f32| {
        let corners = [(span.left, span.from), (span.right, span.from), (span.right, to), (span.left, to)];
        let corners = corners.map(|(slope, y)| Vec2::new(x(slope, y), y));
        face.quad(corners.map(raise), corners, plane.out, [0.0; 4]);
    };
    let (mut next, mut active, mut open) = (0, Vec::<(f32, usize)>::new(), Vec::<Span>::new());
    let mut waiting: Vec<(usize, usize)> = Vec::new();
    for pair in stops.windows(2) {
        let (low, high) = (pair[0], pair[1]);
        let middle = (low + high) / 2.0;
        active.retain(|(_, slope)| slopes[*slope].1.y > middle);
        while next < slopes.len() && slopes[next].0.y < middle {
            if slopes[next].1.y > middle {
                active.push((0.0, next));
            }
            next += 1;
        }
        active.iter_mut().for_each(|(at, slope)| *at = x(*slope, middle));
        active.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        // From left to right: into a shell, out of one. What is inside another is part of that.
        waiting.clear();
        let mut into: Vec<(usize, usize)> = Vec::new();
        for &(_, slope) in &active {
            if slopes[slope].2 {
                into.push((slope, waiting.len()));
            } else if let Some((left, before)) = into.pop() {
                waiting.truncate(before);
                waiting.push((left, slope));
            }
        }
        // What goes on between the same two lines stays one piece.
        open.retain(|span| {
            let goes_on = waiting.iter().any(|(left, right)| (span.left, span.right) == (*left, *right));
            if !goes_on {
                close(span, low);
            }
            goes_on
        });
        for &(left, right) in &waiting {
            if !open.iter().any(|span| (span.left, span.right) == (left, right)) {
                open.push(Span { left, right, from: low });
            }
        }
    }
    if let Some(end) = stops.last() {
        open.iter().for_each(|span| close(span, *end));
    }
    // A bright line along every shell that was cut, which shows the frame and the engines inside the armor.
    for line in lines.iter().filter(|_| rim > 0.0) {
        let [from, to] = *line;
        let inward = (to - from).normalize_or_zero().perp() * rim;
        let corners = [from, to, to + inward, from + inward];
        face.quad(corners.map(|at| raise(at) + plane.out * 0.008), corners, plane.out, [1.0, 1.0, 0.0, 0.0]);
    }
    face
}

/// The other side of the same face.
fn turned(mut solid: Solid) -> Solid {
    solid.index.as_chunks_mut::<3>().0.iter_mut().for_each(|triangle| triangle.swap(1, 2));
    for (attribute, column) in &mut solid.more {
        if let Column::Three(all) = column
            && attribute.id == Mesh::ATTRIBUTE_NORMAL.id
        {
            all.iter_mut().for_each(|out| *out = out.map(|part| -part));
        }
    }
    solid
}

/// How many triangles a mesh has, or 0 if it can't be read any more.
pub(crate) fn triangles(mesh: &Mesh) -> usize {
    mesh.try_indices_option().map_or(0, |index| index.map_or(mesh.count_vertices(), Indices::len) / 3)
}

/// The box round what a mesh draws.
pub(crate) fn ends(mesh: &Mesh) -> Option<(Vec3, Vec3)> {
    let solid = Solid::of(mesh)?;
    let used = solid.index.iter().map(|corner| solid.at[*corner as usize]);
    used.fold(None, |ends: Option<(Vec3, Vec3)>, at| {
        let (low, high) = ends.unwrap_or((at, at));
        Some((low.min(at), high.max(at)))
    })
}

/// One half of something that was cut in two.
pub struct Half {
    /// What is left of each of its models, by their place in the list. The ones with nothing left are not here.
    pub models: Vec<(usize, Mesh)>,
    /// What was inside, and the hot edge of the skin around it.
    pub face: Option<Mesh>,
    pub skin: Option<Mesh>,
    /// Corners of a box around it.
    pub bounds: (Vec3, Vec3),
    /// Where the cut is, and how far it reaches.
    pub cut: Option<(Vec3, f32)>,
}

/// A model, and whether it is solid. What is only painted on, or glows, leaves no face.
pub type Model<'a> = (&'a Mesh, bool);

/// How far from the cut the skin glows, and how wide the line round it is, in meters.
const GLOWS: f32 = 0.7;
const RIM: f32 = 0.09;

/// Cuts something made of several models in two: what is on the outer side of the plane, and the rest. Nothing if
/// it isn't on both sides. The skin and a line round the cut glow, and `hot` is how wide: 1 for a mech, more for a building, and 0 if
/// nothing does.
pub fn halve(models: &[Model], plane: &Plane, hot: f32) -> Option<[Half; 2]> {
    let mut lines = Vec::new();
    let mut halves: [Vec<(usize, Solid)>; 2] = default();
    let mut skins: [Option<Solid>; 2] = default();
    for (index, (mesh, solid)) in models.iter().enumerate() {
        let Some(whole) = Solid::of(mesh) else { continue };
        let (sides, own) = whole.split(plane);
        if *solid {
            lines.extend(own);
        }
        for ((side, half), skin) in sides.into_iter().zip(&mut halves).zip(&mut skins) {
            if side.is_empty() {
                continue;
            }
            if hot > 0.0
                && *solid
                && let Some(hot) = side.skin(plane, GLOWS * hot)
            {
                let hot = Solid::of(&hot).expect("it was just made");
                *skin = Some(match skin.take() {
                    Some(all) => all.with(hot),
                    None => hot,
                });
            }
            half.push((index, side));
        }
    }
    if halves.iter().any(Vec::is_empty) {
        return None;
    }
    let ends = lines.iter().flatten();
    let (low, high) = ends.fold((Vec3::MAX, Vec3::MIN), |(low, high), at| (low.min(*at), high.max(*at)));
    let cut = (!lines.is_empty()).then(|| ((low + high) / 2.0, low.distance(high) / 2.0));
    let face = fill(&lines, plane, RIM * hot).solid();
    // The outer half was cut from below, so its face looks the other way.
    let mut faces = [Some(turned(face.clone())), Some(face)].into_iter();
    let mut skins = skins.into_iter();
    Some(halves.map(|models| {
        let corners = models.iter().flat_map(|(_, solid)| solid.index.iter().map(|corner| solid.at[*corner as usize]));
        let bounds = corners.fold((Vec3::MAX, Vec3::MIN), |(low, high), at| (low.min(at), high.max(at)));
        let models = models.into_iter().map(|(index, solid)| (index, solid.mesh())).collect();
        let face = faces.next().flatten().filter(|face| !face.is_empty()).map(Solid::mesh);
        Half { models, face, skin: skins.next().flatten().map(Solid::mesh), bounds, cut }
    }))
}

/// What a blast leaves of something, and the lump that it tears out.
pub struct Blown {
    /// What is left of each model. The ones with nothing left are not here.
    pub models: Vec<(usize, Mesh)>,
    /// The walls of the hole.
    pub hole: Option<Mesh>,
    /// The lump, its models and what was inside it.
    pub lump: Vec<(usize, Mesh)>,
    pub torn: Option<Mesh>,
}

/// Tears a lump out of something. The planes go round it, and all of them face out of it. Nothing if it holds nothing.
///
/// The lump is cut out one side after another. Everything that is outside of one of them stays.
pub fn blow(models: &[Model], lump: &[Plane]) -> Option<Blown> {
    let mut left: HashMap<usize, Solid> = HashMap::default();
    let mut inside: Vec<(usize, bool, Solid)> = Vec::new();
    for (index, (mesh, solid)) in models.iter().enumerate() {
        inside.push((index, *solid, Solid::of(mesh)?));
    }
    // The faces that close it as it gets smaller. They are cut like the rest of it.
    let mut faces: Option<Solid> = None;
    for plane in lump {
        let mut lines = Vec::new();
        let mut next = Vec::with_capacity(inside.len());
        for (index, solid, whole) in inside {
            let ([outer, inner], own) = whole.split(plane);
            if solid {
                lines.extend(own);
            }
            if !outer.is_empty() {
                let all = left.remove(&index);
                left.insert(index, if let Some(all) = all { all.with(outer) } else { outer });
            }
            if !inner.is_empty() {
                next.push((index, solid, inner));
            }
        }
        inside = next;
        if let Some(all) = faces.take() {
            let ([_, inner], own) = all.split(plane);
            lines.extend(own);
            faces = Some(inner);
        }
        // Without a rim, which would be counted as more shells.
        let new = fill(&lines, plane, 0.0).solid();
        faces = Some(match faces.take() {
            Some(all) => all.with(new),
            None => new,
        });
    }
    if inside.is_empty() {
        return None;
    }
    let faces = faces.filter(|faces| !faces.is_empty());
    let mut models: Vec<_> = left.into_iter().map(|(index, solid)| (index, solid.mesh())).collect();
    models.sort_unstable_by_key(|(index, _)| *index);
    Some(Blown {
        models,
        hole: faces.clone().map(turned).map(Solid::mesh),
        lump: inside.into_iter().map(|(index, _, solid)| (index, solid.mesh())).collect(),
        torn: faces.map(Solid::mesh),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fx::Dice;

    /// The space inside a closed model. What is not closed gives a number that depends on where it is.
    fn volume(meshes: &[&Mesh]) -> f32 {
        let of = |mesh: &&Mesh| {
            let solid = Solid::of(mesh).unwrap();
            let six = |t: &[u32; 3]| {
                let [a, b, c] = t.map(|i| solid.at[i as usize] + Vec3::new(3.0, 5.0, 7.0));
                a.dot(b.cross(c)) / 6.0
            };
            solid.index.as_chunks::<3>().0.iter().map(six).sum::<f32>()
        };
        meshes.iter().map(of).sum()
    }

    fn area(mesh: &Mesh) -> f32 {
        let solid = Solid::of(mesh).unwrap();
        let one = |t: &[u32; 3]| {
            let [a, b, c] = t.map(|i| solid.at[i as usize]);
            (b - a).cross(c - a).length() / 2.0
        };
        solid.index.as_chunks::<3>().0.iter().map(one).sum()
    }

    /// Without the bright lines, which lie on top of it.
    fn close(lines: &[Line], plane: &Plane) -> Mesh {
        fill(lines, plane, 0.0).mesh()
    }

    #[test]
    fn halves_of_a_ball_are_closed_and_make_up_the_whole_at_any_angle() {
        let ball = Sphere::new(2.0).mesh().uv(48, 32);
        let whole = volume(&[&ball]);
        let mut dice = Dice(5);
        for _ in 0..200 {
            let plane = Plane::new(dice.ball() * 1.2, dice.ball());
            let (halves, lines) = Solid::of(&ball).unwrap().split(&plane);
            let face = close(&lines, &plane);
            let other = turned(Solid::of(&face).unwrap()).mesh();
            let [outer, inner] = halves.map(Solid::mesh);
            let parts = [volume(&[&outer, &other]), volume(&[&inner, &face])];
            assert!((parts[0] + parts[1] - whole).abs() < 0.01, "{parts:?} of {whole}");
            let deep = plane.off(Vec3::ZERO);
            // What a plane cuts off a ball, on the side that the middle isn't on.
            let cap = std::f32::consts::PI * (2.0 - deep).powi(2) * (4.0 + deep) / 3.0;
            assert!((parts[1] - cap).abs() < 0.35, "{} and not {cap}", parts[1]);
        }
    }

    #[test]
    fn a_model_without_a_list_of_corners_is_cut_like_any_other() {
        let mut block = Mesh::from(Cuboid::from_length(2.0));
        block.duplicate_vertices();
        let [outer, inner] = halve(&[(&block, true)], &Plane::new(Vec3::Y * 0.5, Vec3::Y), 1.0).unwrap();
        assert_eq!((outer.bounds.0.y, inner.bounds.1.y), (0.5, 0.5));
        let out_of_reach = Plane::new(Vec3::Y * 3.0, Vec3::Y);
        assert!(halve(&[(&block, true)], &out_of_reach, 1.0).is_none());
    }

    #[test]
    fn what_is_cut_again_and_again_stays_simple() {
        let mut dice = Dice(11);
        let mut parts = vec![vec![Mesh::from(Cuboid::from_length(8.0))]];
        for _ in 0..5 {
            let cut = |part: Vec<Mesh>| {
                let plane = Plane::new(dice.ball(), dice.ball());
                let models: Vec<Model> = part.iter().map(|mesh| (mesh, true)).collect();
                match halve(&models, &plane, 0.0) {
                    Some(halves) => halves
                        .map(|half| half.models.into_iter().map(|(_, mesh)| mesh).chain(half.face).collect::<Vec<_>>())
                        .to_vec(),
                    None => vec![part],
                }
            };
            parts = parts.into_iter().flat_map(cut).collect();
        }
        let whole: f32 = parts.iter().map(|part| volume(&part.iter().collect::<Vec<_>>())).sum();
        assert!((whole - 512.0).abs() < 0.5, "{whole}");
        let most = parts.iter().map(|part| part.iter().map(triangles).sum::<usize>()).max().unwrap();
        assert!(most < 260, "{most} triangles for a block with at most eleven sides");
    }

    #[test]
    fn a_pipe_keeps_its_hole_and_shells_in_each_other_are_filled_once() {
        let plane = Plane::new(Vec3::ZERO, Vec3::Y);
        let pipe = Mesh::from(Extrusion::new(Annulus::new(1.0, 2.0), 6.0));
        let pipe = pipe.rotated_by(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2));
        let (_, lines) = Solid::of(&pipe).unwrap().split(&plane);
        let ring = std::f32::consts::PI * 3.0;
        assert!((area(&close(&lines, &plane)) - ring).abs() < 0.15);
        let (_, mut lines) = Solid::of(&Mesh::from(Cuboid::from_length(4.0))).unwrap().split(&plane);
        lines.extend(Solid::of(&Mesh::from(Cuboid::from_length(2.0))).unwrap().split(&plane).1);
        assert!((area(&close(&lines, &plane)) - 16.0).abs() < 0.05);
    }

    #[test]
    fn a_shell_with_a_gap_leaves_no_sheet_across_everything() {
        let plane = Plane::new(Vec3::ZERO, Vec3::Y);
        let (_, mut lines) = Solid::of(&Mesh::from(Cuboid::from_length(2.0))).unwrap().split(&plane);
        // A lone plate far off, that is not closed at all.
        lines.push([Vec3::new(50.0, 0.0, -9.0), Vec3::new(50.0, 0.0, 9.0)]);
        lines.push([Vec3::new(-50.0, 0.0, -9.0), Vec3::new(-50.0, 0.0, 9.0)]);
        assert!(area(&close(&lines, &plane)) < 4.1);
    }

    #[test]
    fn a_blast_takes_a_lump_out_and_leaves_the_rest_closed() {
        let wall = Mesh::from(Cuboid::new(20.0, 10.0, 4.0));
        let lump: Vec<Plane> = [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y, Vec3::Z, Vec3::NEG_Z]
            .map(|out| Plane::new(Vec3::new(1.0, 1.0, 2.0) + out * 2.0, out))
            .to_vec();
        let blown = blow(&[(&wall, true)], &lump).unwrap();
        let (left, hole) = (volume(&[&blown.models[0].1, blown.hole.as_ref().unwrap()]), 4.0 * 4.0 * 2.0);
        assert!((left - (800.0 - hole)).abs() < 0.1, "{left}");
        let torn = volume(&[&blown.lump[0].1, blown.torn.as_ref().unwrap()]);
        assert!((torn - hole).abs() < 0.1, "{torn}");
        let nowhere: Vec<Plane> = lump.iter().map(|side| Plane { at: side.at + Vec3::X * 90.0, ..*side }).collect();
        assert!(blow(&[(&wall, true)], &nowhere).is_none());
    }
}
