//! Things that fly off and lie about: empty casings, torn metal, broken deck and ice. They tumble,
//! bounce off the ground and the buildings, and come to rest.
//!
//! There is a fixed number of each. A new one takes the place of the oldest.

use crate::fx::{Dice, Fx, Kind, Puff};
use bevy::{
    asset::RenderAssetUsages, camera::visibility::NoFrustumCulling, light::NotShadowCaster, mesh::PrimitiveTopology, prelude::*,
};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Thing {
    /// From the rotary cannon.
    Casing,
    /// From the great gun: as long as a car.
    GreatCasing,
    /// Torn plate.
    Shard,
    /// Broken deck.
    Chunk,
    /// Broken ice.
    Splinter,
    /// A lump of whatever lies about in this place: snow, ash or sand. It breaks up where it lands.
    Clod,
}

/// Whether it lies any way up.
fn lump(thing: Thing) -> bool {
    matches!(thing, Thing::Chunk | Thing::Splinter | Thing::Clod)
}

struct Kindred {
    thing: Thing,
    most: usize,
    /// Seconds it stays.
    life: f32,
    bounce: f32,
    /// Half its thickness, which is how high its middle lies at rest.
    half: f32,
    spin: f32,
}

const KINDS: [Kindred; 6] = [
    Kindred { thing: Thing::Casing, most: 90, life: 11.0, bounce: 0.42, half: 0.12, spin: 17.0 },
    Kindred { thing: Thing::GreatCasing, most: 10, life: 25.0, bounce: 0.36, half: 0.36, spin: 6.0 },
    Kindred { thing: Thing::Shard, most: 130, life: 6.0, bounce: 0.3, half: 0.12, spin: 16.0 },
    Kindred { thing: Thing::Chunk, most: 150, life: 7.0, bounce: 0.24, half: 0.45, spin: 9.0 },
    Kindred { thing: Thing::Splinter, most: 150, life: 9.0, bounce: 0.34, half: 0.4, spin: 10.0 },
    Kindred { thing: Thing::Clod, most: 140, life: 3.2, bounce: 0.06, half: 0.25, spin: 5.0 },
];

/// Falling as fast as it really would makes the mechs look small. The simulation has its own reasons
/// to pull harder; this is for show.
const GRAVITY: f32 = 24.0;

#[derive(Component, Clone, Copy)]
pub struct Piece {
    thing: Thing,
    velocity: Vec3,
    spin: Vec3,
    born: f32,
    size: f32,
    /// Trails smoke and glows for a moment.
    burning: bool,
    resting: bool,
}

struct Throw {
    thing: Thing,
    at: Vec3,
    velocity: Vec3,
    size: f32,
    burning: bool,
    born: f32,
}

#[derive(Resource)]
pub struct Loose {
    dice: Dice,
    waiting: Vec<Throw>,
    pools: Vec<Vec<Entity>>,
    next: [usize; KINDS.len()],
    /// What things bounce off, besides the ground: the least and greatest corner of each.
    solids: Vec<(Vec3, Vec3)>,
    /// What nothing falls past.
    pub floor: f32,
    /// Nothing falls or comes to rest in open space.
    pub weightless: bool,
    /// Something that things may have been lying on is gone.
    moved: bool,
}

impl Default for Loose {
    fn default() -> Self {
        Self {
            dice: Dice(31),
            waiting: Vec::new(),
            pools: Vec::new(),
            next: [0; KINDS.len()],
            solids: Vec::new(),
            floor: 0.0,
            weightless: false,
            moved: false,
        }
    }
}

impl Loose {
    pub fn solids(&self) -> &[(Vec3, Vec3)] {
        &self.solids
    }

    pub fn set_solids(&mut self, solids: impl Iterator<Item = (Vec3, Vec3)>) {
        self.solids = solids.collect();
        self.moved = true;
    }

    pub fn throw(&mut self, thing: Thing, at: Vec3, velocity: Vec3, size: f32, burning: bool, now: f32) {
        self.waiting.push(Throw { thing, at, velocity, size, burning, born: now });
    }

    /// The first solid that a place is inside of, as the way out and how far.
    pub fn way_out(&self, at: Vec3) -> Option<(Vec3, f32)> {
        if at.y < self.floor {
            return Some((Vec3::Y, self.floor - at.y));
        }
        let (min, max) = self.solids.iter().find(|(min, max)| at.cmpgt(*min).all() && at.cmplt(*max).all())?;
        let (low, high) = (at - *min, *max - at);
        let sides = [(Vec3::NEG_X, low.x), (Vec3::X, high.x), (Vec3::Y, high.y), (Vec3::NEG_Z, low.z), (Vec3::Z, high.z)];
        sides.into_iter().min_by(|a, b| a.1.total_cmp(&b.1))
    }
}

/// Makes every piece there will be, under `parent`. `clods` is the color of what lies about here.
pub fn spawn(
    commands: &mut Commands,
    parent: Entity,
    loose: &mut Loose,
    clods: Vec3,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let mut paint = |color: Vec3, metallic: f32, perceptual_roughness: f32| {
        let base_color = Color::linear_rgb(color.x, color.y, color.z);
        materials.add(StandardMaterial {
            base_color,
            metallic,
            perceptual_roughness,
            cull_mode: None,
            double_sided: true,
            ..default()
        })
    };
    let brass = paint(Vec3::new(0.86, 0.54, 0.19), 1.0, 0.27);
    let looks = [
        (meshes.add(casing(0.72, 0.125)), brass.clone()),
        (meshes.add(casing(2.7, 0.37)), brass),
        (meshes.add(shard()), paint(Vec3::splat(0.13), 0.85, 0.5)),
        (meshes.add(chunk(Vec3::ONE)), paint(Vec3::new(0.4, 0.38, 0.35), 0.0, 0.95)),
        (meshes.add(chunk(Vec3::new(0.6, 1.5, 0.7))), paint(Vec3::new(0.42, 0.6, 0.68), 0.0, 0.2)),
        (meshes.add(chunk(Vec3::new(0.9, 0.6, 0.8))), paint(clods, 0.0, 0.95)),
    ];
    loose.pools.clear();
    for (kind, (mesh, material)) in KINDS.iter().zip(looks) {
        let piece = Piece {
            thing: kind.thing,
            velocity: Vec3::ZERO,
            spin: Vec3::ZERO,
            born: 0.0,
            size: 1.0,
            burning: false,
            resting: true,
        };
        let one = || (piece, Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()), Visibility::Hidden, ChildOf(parent));
        let pool = (0..kind.most).map(|index| {
            let mut entity = commands.spawn(one());
            // One is there from the start, too small to see, so that the graphics card is ready for
            // the first shot. It goes away like any other piece.
            if index == 0 {
                let place = Transform::from_xyz(0.0, 0.05, 0.0).with_scale(Vec3::splat(0.001));
                entity.insert((place, Visibility::Inherited, NoFrustumCulling));
            }
            // Too small and too many for a shadow of their own.
            if kind.thing != Thing::GreatCasing {
                entity.insert(NotShadowCaster);
            }
            entity.id()
        });
        loose.pools.push(pool.collect());
    }
}

/// Moves everything on by a frame.
pub fn tumble(
    time: Res<Time>,
    mut loose: ResMut<Loose>,
    mut fx: ResMut<Fx>,
    mut pieces: Query<(&mut Piece, &mut Transform, &mut Visibility)>,
) {
    let loose = &mut *loose;
    for thrown in std::mem::take(&mut loose.waiting) {
        let k = thrown.thing as usize;
        let Some(&entity) = loose.pools.get(k).and_then(|pool| pool.get(loose.next[k])) else { continue };
        loose.next[k] = (loose.next[k] + 1) % loose.pools[k].len();
        let Ok((mut piece, mut place, mut visibility)) = pieces.get_mut(entity) else { continue };
        *piece = Piece {
            thing: thrown.thing,
            velocity: thrown.velocity,
            spin: loose.dice.ball() * KINDS[k].spin,
            born: thrown.born,
            size: thrown.size,
            burning: thrown.burning,
            resting: false,
        };
        let ways = loose.dice.ball().normalize_or(Vec3::Y);
        *place = Transform {
            translation: thrown.at,
            rotation: Quat::from_axis_angle(ways, loose.dice.range(0.0, TAU)),
            scale: Vec3::splat(thrown.size),
        };
        *visibility = Visibility::Inherited;
    }

    let (now, seconds) = (fx.now, time.delta_secs().min(0.05));
    if seconds == 0.0 {
        return;
    }
    let moved = std::mem::take(&mut loose.moved);
    for (mut piece, mut place, mut visibility) in &mut pieces {
        if *visibility == Visibility::Hidden {
            continue;
        }
        let kind = &KINDS[piece.thing as usize];
        let age = now - piece.born;
        if age > kind.life || age < 0.0 {
            *visibility = Visibility::Hidden;
            continue;
        }
        // It shrinks away at the end, which nobody sees from a mech's height.
        let left = ((kind.life - age) / 0.6).min(1.0);
        if left < 1.0 {
            place.scale = Vec3::splat(piece.size * left);
        }
        if moved && place.translation.y > 1.5 {
            piece.resting = false;
        }
        if piece.resting {
            continue;
        }
        if !loose.weightless {
            piece.velocity.y -= GRAVITY * seconds;
        }
        place.translation += piece.velocity * seconds;
        let spin = piece.spin * seconds;
        place.rotation = (Quat::from_scaled_axis(spin) * place.rotation).normalize();
        let half = kind.half * if lump(kind.thing) { piece.size } else { 1.0 };
        if let Some((out, far)) = loose.way_out(place.translation - Vec3::Y * half) {
            place.translation += out * far;
            let into = piece.velocity.dot(out);
            if into < 0.0 {
                let along = piece.velocity - out * into;
                piece.velocity = along * 0.72 - out * into * kind.bounce;
                let change = loose.dice.ball() * kind.spin * 0.6;
                piece.spin = piece.spin * 0.5 + change * (-into / 20.0).min(1.0);
                clang(&mut fx, &mut loose.dice, piece.thing, place.translation, out, -into);
            }
            if out == Vec3::Y && !loose.weightless {
                // It comes down on its side.
                let long = if piece.thing == Thing::Shard { Vec3::Z } else { Vec3::Y };
                let axis = place.rotation * long;
                let flat = if piece.thing == Thing::Shard {
                    Vec3::Y * axis.y.signum()
                } else {
                    (axis * Vec3::new(1.0, 0.0, 1.0)).normalize_or(Vec3::X)
                };
                if !lump(piece.thing) {
                    let lying = Quat::from_rotation_arc(axis, flat) * place.rotation;
                    place.rotation = place.rotation.slerp(lying, 0.4);
                }
                if piece.velocity.length() < 1.6 {
                    piece.resting = true;
                    if !lump(piece.thing) {
                        place.rotation = Quat::from_rotation_arc(axis, flat) * place.rotation;
                    }
                }
            }
        }
        if piece.burning {
            trail(&mut fx, &mut loose.dice, &piece, &place, age, seconds);
        }
    }
}

/// A great casing rings and strikes sparks. The rest are too light.
fn clang(fx: &mut Fx, dice: &mut Dice, thing: Thing, at: Vec3, out: Vec3, hard: f32) {
    if thing != Thing::GreatCasing || hard < 5.0 {
        return;
    }
    let born = fx.now;
    for _ in 0..7 {
        fx.puff(Puff {
            kind: Kind::Streak,
            born,
            life: dice.range(0.2, 0.5),
            at,
            velocity: (out + dice.ball()) * dice.range(5.0, 16.0),
            drag: 1.0,
            size: Vec2::new(0.07, 0.03),
            color: Vec3::new(8.0, 4.4, 1.6),
            hide: 0.0,
            seed: 0.0,
            weight: 24.0,
        });
    }
    for _ in 0..4 {
        fx.puff(Puff {
            kind: Kind::Smoke,
            born,
            life: dice.range(0.7, 1.3),
            at,
            velocity: (dice.ball() * Vec3::new(1.0, 0.1, 1.0) + out * 0.2) * 9.0,
            drag: 2.5,
            size: Vec2::new(0.6, 2.4),
            color: Vec3::new(0.64, 0.61, 0.57),
            hide: 0.35,
            seed: dice.unit(),
            weight: 0.0,
        });
    }
}

/// What a piece leaves in the air while it is still hot.
fn trail(fx: &mut Fx, dice: &mut Dice, piece: &Piece, place: &Transform, age: f32, seconds: f32) {
    let casing = matches!(piece.thing, Thing::Casing | Thing::GreatCasing);
    let last = if casing { 0.9 } else { 1.3 };
    let left = 1.0 - age / last;
    if left <= 0.0 {
        return;
    }
    let at = place.translation;
    if !casing {
        let tail = at - piece.velocity * 0.035;
        fx.streak(tail, at, 0.22 + 0.3 * piece.size, Vec3::new(5.5, 1.9, 0.4) * left * left);
    }
    // A great casing smokes from its mouth. Big debris drags smoke; small bits only glow.
    let (rate, size) = match piece.thing {
        Thing::Casing => (9.0, 0.34),
        Thing::GreatCasing => (40.0, 0.7),
        _ if piece.size > 0.45 => (26.0, piece.size),
        _ => return,
    };
    if dice.unit() < rate * seconds {
        let mouth =
            if casing { place.rotation * Vec3::Y * if piece.thing == Thing::Casing { 0.4 } else { 1.4 } } else { Vec3::ZERO };
        fx.puff(Puff {
            kind: Kind::Smoke,
            born: fx.now,
            life: dice.range(0.6, 1.2),
            at: at + mouth,
            velocity: piece.velocity * 0.2 + Vec3::Y * 1.5,
            drag: 1.0,
            size: Vec2::new(size, size * 3.6),
            color: Vec3::splat(if casing { 0.7 } else { 0.18 }),
            hide: 0.42 * left,
            seed: dice.unit(),
            weight: 0.0,
        });
    }
}

/// Hides everything, for a new game.
pub fn clear(loose: &mut Loose, pieces: &mut Query<&mut Visibility, With<Piece>>) {
    loose.waiting.clear();
    for mut visibility in pieces {
        *visibility = Visibility::Hidden;
    }
}

/// An open cartridge along y, `long` with a radius of `wide`: rim, groove, body, shoulder and neck,
/// and the dark inside.
fn casing(long: f32, wide: f32) -> Mesh {
    let outline: [(f32, f32); 11] = [
        (0.0, 0.0),
        (1.12, 0.0),
        (1.12, 0.035),
        (0.9, 0.05),
        (0.9, 0.08),
        (1.0, 0.1),
        (0.95, 0.7),
        (0.7, 0.8),
        (0.69, 1.0),
        (0.6, 1.0),
        (0.56, 0.12),
    ];
    const SIDES: usize = 14;
    let at = |(r, y): (f32, f32), k: usize| {
        let (sin, cos) = (k as f32 / SIDES as f32 * TAU).sin_cos();
        Vec3::new(r * wide * cos, (y - 0.5) * long, r * wide * sin)
    };
    let mut points = Vec::new();
    let mut normals = Vec::new();
    for pair in outline.windows(2) {
        let (dr, dy) = ((pair[1].0 - pair[0].0) * wide, (pair[1].1 - pair[0].1) * long);
        for k in 0..SIDES {
            let round = |k: usize| {
                let (sin, cos) = (k as f32 / SIDES as f32 * TAU).sin_cos();
                Vec3::new(dy * cos, -dr, dy * sin).normalize_or(Vec3::Y)
            };
            let (a, b, c, d) = (at(pair[0], k), at(pair[1], k), at(pair[1], k + 1), at(pair[0], k + 1));
            points.extend([a, b, c, a, c, d]);
            normals.extend([round(k), round(k), round(k + 1), round(k), round(k + 1), round(k + 1)]);
        }
    }
    mesh(points, Some(normals))
}

/// A torn, bent piece of plate about 1 m across, flat along z.
fn shard() -> Mesh {
    let mut dice = Dice(12);
    let edge: Vec<Vec3> = (0..7)
        .map(|k| {
            let (sin, cos) = (k as f32 / 7.0 * TAU).sin_cos();
            let far = dice.range(0.3, 0.75);
            Vec3::new(cos * far, sin * far * 0.7, dice.spread(0.1) + 0.16 * cos * cos)
        })
        .collect();
    let mut points = Vec::new();
    let thick = Vec3::Z * 0.05;
    for k in 0..edge.len() {
        let (a, b) = (edge[k], edge[(k + 1) % edge.len()]);
        points.extend([thick, a + thick, b + thick, -thick, b - thick, a - thick]);
        points.extend([a + thick, a - thick, b - thick, a + thick, b - thick, b + thick]);
    }
    mesh(points, None)
}

/// A broken lump about 1 m across, or drawn out as `along` says.
fn chunk(along: Vec3) -> Mesh {
    let mut dice = Dice(5);
    // Rings of points round an uneven ball.
    let (rows, columns) = (4, 6);
    let mut grid = vec![vec![Vec3::ZERO; columns]; rows + 1];
    for (row, line) in grid.iter_mut().enumerate() {
        for (column, point) in line.iter_mut().enumerate() {
            let (up, round) = (row as f32 / rows as f32 * PI, (column as f32 + 0.5 * (row % 2) as f32) / columns as f32 * TAU);
            let far = if row == 0 || row == rows { 0.42 } else { dice.range(0.34, 0.6) };
            *point = Vec3::new(up.sin() * round.cos(), up.cos() * 0.75, up.sin() * round.sin()) * far * along;
        }
    }
    let mut points = Vec::new();
    for row in 0..rows {
        for column in 0..columns {
            let next = (column + 1) % columns;
            let (a, b) = (grid[row][column], grid[row][next]);
            let (c, d) = (grid[row + 1][column], grid[row + 1][next]);
            points.extend([a, b, c, b, d, c]);
        }
    }
    mesh(points, None)
}

fn mesh(points: Vec<Vec3>, normals: Option<Vec<Vec3>>) -> Mesh {
    let count = points.len();
    let mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0_f32; 2]; count]);
    match normals {
        Some(normals) => mesh.with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals),
        None => mesh.with_computed_flat_normals(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn things_fall_bounce_and_lie_still_outside_what_is_solid() {
        let mut app = App::new();
        app.init_resource::<Loose>().init_resource::<Fx>().init_resource::<Time>();
        app.init_resource::<Assets<Mesh>>().init_resource::<Assets<StandardMaterial>>();
        app.add_systems(
            Startup,
            |mut commands: Commands,
             mut loose: ResMut<Loose>,
             mut meshes: ResMut<Assets<Mesh>>,
             mut paints: ResMut<Assets<StandardMaterial>>| {
                let parent = commands.spawn_empty().id();
                spawn(&mut commands, parent, &mut loose, Vec3::ONE, &mut meshes, &mut paints);
            },
        );
        app.add_systems(Update, tumble);
        app.update();
        let block = (Vec3::new(5.0, 0.0, -20.0), Vec3::new(15.0, 9.0, 20.0));
        let mut loose = app.world_mut().resource_mut::<Loose>();
        loose.solids.push(block);
        for i in 0..400 {
            let thing = [Thing::Casing, Thing::GreatCasing, Thing::Shard, Thing::Chunk][i % 4];
            loose.throw(thing, Vec3::new(0.0, 12.0, 0.0), Vec3::new(i as f32 * 0.1 - 10.0, 5.0, 3.0), 1.0, true, 0.0);
        }
        let mut pieces = app.world_mut().query::<(&Piece, &Transform, &Visibility)>();
        for _ in 0..330 {
            app.world_mut().resource_mut::<Time>().advance_by(std::time::Duration::from_millis(16));
            app.world_mut().resource_mut::<Fx>().now += 0.016;
            app.update();
            for (_, place, visibility) in pieces.iter(app.world()) {
                let at = place.translation;
                let inside = at.cmpgt(block.0 + 0.6).all() && at.cmplt(block.1 - 0.6).all();
                assert!(at.is_finite() && *visibility == Visibility::Hidden || (at.y > -0.01 && !inside), "at {at}");
            }
        }
        let shown: Vec<_> = pieces.iter(app.world()).filter(|(_, _, visibility)| **visibility != Visibility::Hidden).collect();
        assert!(shown.len() > 100);
        let still = shown.iter().filter(|(piece, _, _)| piece.resting).count();
        assert!(still * 10 > shown.len() * 9, "{still} of {} lie still", shown.len());
    }
}
