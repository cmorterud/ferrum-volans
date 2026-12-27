//! The light mechs of a battle: a hull on two short legs, with one weapon. There are many of them,
//! so each is six small meshes that all of its kind share, and the graphics card draws every hull of
//! a side in one go. All of them together have fewer triangles than one arm of a full mech.
//!
//! They look the same in the plain and the detailed look.

use crate::Draw;
use crate::menu;
use crate::rehearse::once;
use crate::sim::{Fight, Happened, Shown, Sim, Team};
use bevy::asset::RenderAssetUsages;
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;
use mech_art::surfaces::{LIONFISH, Livery, RIVAL};
use mech_sim::{EventKind, TroopKind};
use std::f32::consts::TAU;

/// The hip joints' height and how far they are apart, hip to knee, and knee to sole.
const HIPS: Vec2 = Vec2::new(1.5, 5.4);
const THIGH: f32 = 2.5;
const SHIN: f32 = 2.9;
/// Metres that a pair of steps covers at full speed.
const PACE: f32 = 15.0;

/// A piece of a light mech, and which of them it belongs to.
#[derive(Component)]
pub struct Piece(usize, Part);

impl Piece {
    pub fn of(&self) -> usize {
        self.0
    }

    pub fn part(&self) -> Part {
        self.1
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Part {
    Hull,
    /// What glows on the hull.
    Lamps,
    /// -1 is left, 1 is right.
    Thigh(f32),
    Shin(f32),
}

/// The meshes and paints of one side.
struct Kind {
    hulls: [Handle<Mesh>; 2],
    lamps: Handle<Mesh>,
    thigh: Handle<Mesh>,
    shin: Handle<Mesh>,
    glow: Handle<StandardMaterial>,
}

#[derive(Resource)]
pub struct Kinds {
    sides: [Kind; 2],
    metal: Handle<StandardMaterial>,
}

/// How each is held, carried from frame to frame.
#[derive(Resource, Default)]
struct Gaits(Vec<Gait>);

#[derive(Clone, Copy, Default)]
struct Gait {
    /// How far it is through a pair of steps, in radians.
    stride: f32,
    /// The way its legs go, from the way its hull faces.
    hips: f32,
    /// 0 stands and 1 runs.
    pace: f32,
    /// How far its last shot, or a hit, still throws it back.
    kick: f32,
    /// How far it is down on its knees: it lands hard, and braces to fire.
    squat: f32,
    /// How far it tips forward and to its right as it flies through open space, in radians.
    tip: Vec2,
    /// How far it is tipped back to aim, in radians.
    nod: f32,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Gaits>().add_systems(Startup, build).add_systems(Update, (muster, pose).chain().in_set(Draw::Mech));
}

fn build(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let mut side = |paint: &Livery, team: Team| {
        let lamp = crate::combat::side(team).hot * 1.4;
        Kind {
            hulls: [TroopKind::Lancer, TroopKind::Rocketeer].map(|kind| meshes.add(hull(kind, paint).mesh())),
            lamps: meshes.add(lamps().mesh()),
            thigh: meshes.add(thigh(paint).mesh()),
            shin: meshes.add(shin(paint).mesh()),
            glow: materials.add(StandardMaterial {
                base_color: LinearRgba::rgb(lamp.x, lamp.y, lamp.z).into(),
                unlit: true,
                ..default()
            }),
        }
    };
    // In the colors of the full mechs they follow.
    let sides = [side(&LIONFISH, Team::Friend), side(&RIVAL, Team::Foe)];
    let metal = StandardMaterial { perceptual_roughness: 0.52, metallic: 0.35, ..default() };
    commands.insert_resource(Kinds { sides, metal: materials.add(metal) });
}

/// Has them made ready to be drawn while an arena loads, for a battle there later or for a mission in which they come late.
pub fn rehearse(mut commands: Commands, kinds: Res<Kinds>) {
    let [kind, _] = &kinds.sides;
    once(&mut commands, kind.hulls[0].clone(), kinds.metal.clone());
    once(&mut commands, kind.lamps.clone(), kind.glow.clone());
}

/// Puts as many together as the match has, and takes away those of the last one.
fn muster(
    mut commands: Commands,
    sim: Res<Sim>,
    kinds: Res<Kinds>,
    mut gaits: ResMut<Gaits>,
    old: Query<Entity, With<Piece>>,
    mut fought: Local<Option<Fight>>,
) {
    if *fought == Some(sim.fight()) {
        return;
    }
    *fought = Some(sim.fight());
    old.iter().for_each(|old| commands.entity(old).despawn());
    gaits.0.clear();
    for (index, troop) in sim.light().iter().enumerate() {
        // Not all in step.
        gaits.0.push(Gait { stride: index as f32 * 2.4, ..default() });
        let kind = &kinds.sides[usize::from(troop.side)];
        let mut piece = |part: Part, mesh: &Handle<Mesh>, paint: &Handle<StandardMaterial>| {
            commands.spawn((Piece(index, part), Mesh3d(mesh.clone()), MeshMaterial3d(paint.clone()), Visibility::Hidden));
        };
        piece(Part::Hull, &kind.hulls[usize::from(troop.kind == TroopKind::Rocketeer)], &kinds.metal);
        piece(Part::Lamps, &kind.lamps, &kind.glow);
        for side in [-1.0, 1.0] {
            piece(Part::Thigh(side), &kind.thigh, &kinds.metal);
            piece(Part::Shin(side), &kind.shin, &kinds.metal);
        }
    }
}

/// Where the pieces of one go in this frame.
#[derive(Clone, Copy)]
struct Stance {
    hull: Transform,
    /// Each leg from the hip and from the knee.
    legs: [[Transform; 2]; 2],
}

impl Gait {
    /// Moves it on to this frame. `going` is its velocity as its hull sees it: x right and z back.
    fn step(&mut self, going: Vec3, top: f32, grounded: bool, winding: bool, seconds: f32) {
        let ease = |rate: f32| 1.0 - (-rate * seconds).exp();
        let speed = going.xz().length();
        let pace = if grounded { (speed / top.max(1.0)).min(1.2) } else { 0.0 };
        self.pace += (pace - self.pace) * ease(8.0);
        // Its legs turn toward where it goes, or away from there and walk backward.
        let back = going.z > speed * 0.35;
        let ahead = if back { -going } else { going };
        let hips = if speed > 3.0 { (-ahead.x).atan2(-ahead.z).clamp(-1.4, 1.4) } else { 0.0 };
        self.hips += (hips - self.hips) * ease(7.0);
        let long = PACE * (0.45 + 0.55 * self.pace.min(1.0));
        self.stride = (self.stride + if back { -1.0 } else { 1.0 } * speed * seconds / long * TAU).rem_euclid(TAU);
        self.kick *= (-7.0 * seconds).exp();
        let squat = if !grounded {
            0.25
        } else if winding {
            0.75
        } else {
            0.0
        };
        self.squat += (squat - self.squat) * ease(9.0);
    }

    /// Tips it the way it flies. `going` is as for [`Self::step`].
    fn fly(&mut self, going: Vec3, top: f32, seconds: f32) {
        let tip = (Vec2::new(-going.z, going.x) / top.max(1.0)).clamp_length_max(1.0) * Vec2::new(0.55, 0.4);
        self.tip += (tip - self.tip) * (1.0 - (-4.0 * seconds).exp());
    }

    fn stance(&self, at: Vec3, facing: f32, grounded: bool) -> Stance {
        let turned = Quat::from_rotation_y(facing) * Quat::from_euler(EulerRot::XZY, -self.tip.x, -self.tip.y, 0.0);
        let x = Quat::from_rotation_x;
        let run = self.pace;
        // Two steps make a stride, so the hull rises and sinks twice in it.
        let bob = (self.stride * 2.0).cos() * 0.28 * run - self.squat * 1.3 - 0.35 * run;
        let sway = Quat::from_rotation_z(self.stride.sin() * 0.05 * run);
        let hull = Transform {
            translation: at + Vec3::Y * (HIPS.y + bob),
            rotation: turned * sway * x(self.nod + 0.22 * self.kick - 0.14 * run),
            scale: Vec3::ONE,
        };
        let legs = [-1.0_f32, 1.0].map(|side| {
            let phase = self.stride + if side > 0.0 { std::f32::consts::PI } else { 0.0 };
            // The foot goes back along the ground and forward above it.
            let (reach, lift) = (phase.sin() * 2.5 * run, (phase.cos().max(0.0)) * 1.5 * run);
            let hip = HIPS.y + bob;
            let foot = if grounded { Vec2::new(reach, hip - lift) } else { Vec2::new(0.5 * side - 3.4 * self.tip.x, 4.4) };
            let (swing, bend) = bent(foot);
            let hips = turned * Quat::from_rotation_y(self.hips);
            let spread = Quat::from_rotation_z(0.06 * side);
            let joint = Transform {
                translation: hull.translation + hull.rotation * Vec3::X * HIPS.x * side,
                rotation: hips * spread * x(swing),
                scale: Vec3::ONE,
            };
            let knee = joint.translation - joint.rotation * Vec3::Y * THIGH;
            [joint, Transform { translation: knee, rotation: hips * spread * x(swing + bend), scale: Vec3::ONE }]
        });
        Stance { hull, legs }
    }
}

/// The swing at the hip and the bend at the knee that put a foot this far forward of and below the hip.
fn bent(foot: Vec2) -> (f32, f32) {
    let length = foot.length().clamp(1.2, THIGH + SHIN - 0.03);
    let corner =
        |near: f32, far: f32| ((near * near + length * length - far * far) / (2.0 * near * length)).clamp(-1.0, 1.0).acos();
    let (hip, ankle) = (corner(THIGH, SHIN), corner(SHIN, THIGH));
    (foot.x.atan2(foot.y) + hip, -(hip + ankle))
}

/// How far a light mech tips its hull back, or forward for a negative one, for its gun to point at whom it is after. In radians.
fn nod(sim: &Sim, troop: &mech_sim::Troop) -> f32 {
    const MOST: f32 = 0.55;
    if troop.kind != TroopKind::Lancer {
        return 0.0;
    }
    let Some(target) = troop.target else { return 0.0 };
    let way = crate::sim::vec3(sim.world.unit(target.into()).middle()) - crate::sim::vec3(troop.muzzle());
    way.y.atan2(way.xz().length().max(8.0)).clamp(-MOST, MOST)
}

/// The end of its lance as it is drawn, for one whose feet are at `at`.
pub fn lance_end(sim: &Sim, troop: &mech_sim::Troop, at: Vec3) -> Vec3 {
    let turn = Quat::from_axis_angle(crate::sim::vec3(mech_sim::mech::look(troop.yaw.wrapping_sub(0x4000), 0)), nod(sim, troop));
    let hips = Vec3::Y * HIPS.y;
    at + hips + turn * (crate::sim::vec3(troop.muzzle()) - crate::sim::vec3(troop.position) - hips)
}

fn pose(
    time: Res<Time>,
    sim: Res<Sim>,
    shown: Res<Shown>,
    staged: Option<Res<menu::Menu>>,
    editor: Option<Res<crate::editor::Editor>>,
    mut happened: MessageReader<Happened>,
    mut gaits: ResMut<Gaits>,
    mut pieces: Query<(&Piece, &mut Transform, &mut Visibility)>,
    mut stances: Local<Vec<Option<Stance>>>,
) {
    let first = sim.world.mechs.len();
    let nods: Vec<f32> = sim.light().iter().map(|troop| nod(&sim, troop)).collect();
    let gaits = &mut gaits.0;
    for Happened(event) in happened.read() {
        let Some(gait) = event.mech.checked_sub(first).and_then(|index| gaits.get_mut(index)) else { continue };
        match event.kind {
            EventKind::Launched { .. } => gait.kick = 1.0,
            EventKind::Hit { .. } | EventKind::Blasted { .. } => gait.kick = gait.kick.max(0.7),
            EventKind::Landed { speed } => gait.squat = (speed.to_num::<f32>() / 22.0).min(1.4),
            _ => {}
        }
    }
    // Behind the menu and in the editor there is one mech and nobody else.
    let alone = staged.zip(editor).is_some_and(|(menu, editor)| menu::on_stage(menu, editor));
    let top: f32 = sim.world.tuning.troop_speed.to_num();
    stances.clear();
    stances.extend(sim.light().iter().zip(gaits).enumerate().map(|(index, (troop, gait))| {
        let shown = shown.0.get(first + index).filter(|_| troop.alive() && !alone)?;
        let going = Quat::from_rotation_y(-shown.body_yaw) * shown.velocity;
        gait.nod += (nods[index] - gait.nod) * (1.0 - (-7.0 * time.delta_secs()).exp());
        gait.step(going, top, troop.grounded, troop.gun.windup > 0, time.delta_secs());
        // One that is parked sits on its heels, and takes its time to get up.
        if troop.rises_in() > 0 {
            (gait.squat, gait.nod) =
                (if troop.sleeps() { 2.3 } else { 2.3 * (f32::from(troop.rises_in()) / 110.0).min(1.0) }, -0.22);
        }
        if sim.in_space() {
            gait.fly(going, sim.world.tuning.space_troop_speed.to_num(), time.delta_secs());
        }
        Some(gait.stance(shown.position, shown.body_yaw, troop.grounded))
    }));
    for (Piece(index, part), mut transform, mut visibility) in &mut pieces {
        let stance = stances.get(*index).copied().flatten();
        // Its lamps are out until it wakes.
        let dark = *part == Part::Lamps && sim.light().get(*index).is_some_and(mech_sim::Troop::sleeps);
        visibility.set_if_neq(if stance.is_some() && !dark { Visibility::Visible } else { Visibility::Hidden });
        let Some(stance) = stance else { continue };
        let leg = |side: f32| stance.legs[usize::from(side > 0.0)];
        *transform = match part {
            Part::Hull | Part::Lamps => stance.hull,
            Part::Thigh(side) => leg(*side)[0],
            Part::Shin(side) => leg(*side)[1],
        };
    }
}

/// Triangles as they are put together: flat plates with their own colors.
#[derive(Default)]
struct Plates {
    at: Vec<Vec3>,
    colors: Vec<Vec3>,
}

/// How much is cut off the edges of a block, in metres.
const CUT: f32 = 0.16;

impl Plates {
    fn face(&mut self, corners: &[Vec3], middle: Vec3, color: Vec3) {
        for index in 1..corners.len() - 1 {
            let [a, mut b, mut c] = [corners[0], corners[index], corners[index + 1]];
            let out = (b - a).cross(c - a);
            if out.length_squared() < 1e-8 {
                continue;
            }
            // Always the outside in front.
            if out.dot((a + b + c) / 3.0 - middle) < 0.0 {
                std::mem::swap(&mut b, &mut c);
            }
            self.at.extend([a, b, c]);
            self.colors.extend([color; 3]);
        }
    }

    /// A block with its edges cut off. Its top is `top` times as large as its foot, and moved back by `back`.
    fn block(&mut self, middle: Vec3, size: Vec3, top: Vec2, back: f32, color: Vec3) {
        let half = size / 2.0;
        let cut = CUT.min(half.min_element() * 0.5);
        // Each corner of the block becomes three, one on each of its faces.
        let place = |corner: Vec3, along: usize| {
            let mut at = corner * (half - cut);
            at[along] = corner[along] * half[along];
            let high = (at.y / half.y + 1.0) / 2.0;
            let shrunk = Vec2::ONE.lerp(top, high);
            middle + Vec3::new(at.x * shrunk.x, at.y, at.z * shrunk.y + back * high)
        };
        let sign = |bit: usize| if bit == 0 { -1.0 } else { 1.0 };
        for axis in 0..3 {
            let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
            let corner = |a: f32, b: f32, c: f32| {
                let mut corner = Vec3::ZERO;
                (corner[axis], corner[u], corner[v]) = (a, b, c);
                corner
            };
            for side in [-1.0, 1.0] {
                let around = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
                self.face(&around.map(|(b, c)| place(corner(side, b, c), axis)), middle, color);
                // The strip between this face and the next, along `v`.
                for other in [-1.0, 1.0] {
                    let (low, high) = (corner(side, other, -1.0), corner(side, other, 1.0));
                    self.face(&[place(low, axis), place(high, axis), place(high, u), place(low, u)], middle, color * 1.12);
                }
            }
        }
        for corner in 0..8 {
            let corner = Vec3::new(sign(corner & 1), sign(corner & 2), sign(corner & 4));
            self.face(&[0, 1, 2].map(|axis| place(corner, axis)), middle, color * 1.12);
        }
    }

    /// A round bar along z, from its back end to its front one.
    fn bar(&mut self, back: Vec3, front: Vec3, thick: [f32; 2], color: Vec3) {
        const SIDES: usize = 10;
        let ring = |at: Vec3, radius: f32| -> [Vec3; SIDES] {
            std::array::from_fn(|side| {
                let angle = side as f32 / SIDES as f32 * TAU;
                at + Vec3::new(angle.cos(), angle.sin(), 0.0) * radius
            })
        };
        let (a, b, middle) = (ring(back, thick[0]), ring(front, thick[1]), (back + front) / 2.0);
        for side in 0..SIDES {
            let next = (side + 1) % SIDES;
            self.face(&[a[side], a[next], b[next], b[side]], middle, color);
        }
        self.face(&a, middle, color * 0.7);
        self.face(&b, middle, color * 0.35);
    }

    fn mesh(self) -> Mesh {
        let normals = self.at.as_chunks::<3>().0.iter().flat_map(|[a, b, c]| [(b - a).cross(c - a).normalize_or(Vec3::Y); 3]);
        let normals: Vec<Vec3> = normals.collect();
        let (low, high) = self.at.iter().fold((f32::MAX, f32::MIN), |(low, high), at| (low.min(at.y), high.max(at.y)));
        // Darker toward the ground, where dust and shade gather.
        let shaded = self.at.iter().zip(&self.colors).map(|(at, color)| {
            let up = (at.y - low) / (high - low).max(0.1);
            (*color * (0.55 + 0.45 * up)).extend(1.0)
        });
        let colors: Vec<Vec4> = shaded.collect();
        // Kept for whoever cuts one in two (sever.rs).
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.at)
    }
}

/// Bare metal between the plates.
const STEEL: Vec3 = Vec3::new(0.075, 0.078, 0.084);
const SAME: Vec2 = Vec2::ONE;

/// The hull and its weapon, seen from the hips. It has no head, which tells it from a full mech from afar.
fn hull(kind: TroopKind, paint: &Livery) -> Plates {
    let v = Vec3::new;
    let mut plates = Plates::default();
    // The turning ring and the engine block.
    plates.block(v(0.0, 0.1, 0.0), v(3.0, 1.0, 2.2), v2(0.8, 0.9), 0.0, STEEL);
    plates.block(v(0.0, 2.0, 1.7), v(2.7, 2.3, 1.7), v2(0.85, 0.8), -0.1, STEEL);
    // A wedge of armor, low and wide, with a brow over the lamps.
    plates.block(v(0.0, 1.5, -0.3), v(3.9, 1.9, 3.9), v2(1.0, 0.86), 0.2, paint.armor * 1.5);
    plates.block(v(0.0, 3.2, 0.1), v(3.9, 1.5, 3.4), v2(0.62, 0.55), 0.5, paint.armor * 1.5);
    plates.block(v(0.0, 2.72, -1.75), v(3.0, 0.36, 0.9), v2(0.92, 0.7), 0.1, paint.accent);
    plates.block(v(0.0, 0.75, -2.1), v(2.2, 1.0, 0.7), v2(1.1, 0.6), 0.15, paint.bone);
    // Fins that let the heat out.
    for fin in [-0.8, 0.0, 0.8] {
        plates.block(v(fin, 3.1, 2.0), v(0.28, 1.5, 1.3), v2(1.0, 0.6), 0.2, STEEL * 1.6);
    }
    // The shoulder on the left carries a plate, for want of an arm.
    plates.block(v(-2.35, 2.0, 0.1), v(1.0, 1.4, 1.6), SAME, 0.0, STEEL);
    plates.block(v(-3.0, 1.5, -0.3), v(0.5, 3.6, 3.0), v2(1.0, 0.7), 0.15, paint.armor * 1.5);
    plates.block(v(-3.16, 2.2, -0.3), v(0.34, 0.7, 2.2), v2(1.0, 0.9), 0.05, paint.accent);
    match kind {
        TroopKind::Lancer => {
            // The simulation has the end of it 6 m ahead of the feet.
            plates.block(v(2.3, 1.9, 0.2), v(1.0, 1.3, 1.6), SAME, 0.0, STEEL);
            plates.block(v(2.5, 1.0, 0.6), v(1.2, 1.5, 3.6), v2(0.8, 0.9), 0.0, paint.armor * 1.5);
            plates.block(v(2.5, 1.85, -0.1), v(0.5, 0.4, 2.2), SAME, 0.0, paint.accent);
            plates.bar(v(2.4, 1.0, -1.0), v(2.4, 1.0, -4.0), [0.5, 0.42], STEEL * 1.4);
            plates.bar(v(2.4, 1.0, -4.0), v(2.4, 1.0, -5.8), [0.34, 0.3], STEEL * 1.9);
            plates.block(v(2.4, 1.0, -5.1), v(1.1, 0.8, 0.8), SAME, 0.0, paint.bone);
        }
        TroopKind::Rocketeer => {
            plates.block(v(2.35, 2.0, 0.1), v(1.0, 1.4, 1.6), SAME, 0.0, STEEL);
            plates.block(v(2.9, 1.6, -0.2), v(0.5, 2.6, 2.4), v2(1.0, 0.7), 0.15, paint.armor * 1.5);
            // A rack over the hull, tilted up by its shape.
            plates.block(v(0.0, 4.4, 1.0), v(2.0, 0.9, 1.6), SAME, 0.0, STEEL);
            plates.block(v(0.0, 5.7, 0.6), v(4.3, 1.8, 2.9), v2(1.0, 0.9), 0.35, paint.armor * 1.5);
            plates.block(v(0.0, 6.75, 0.95), v(4.4, 0.34, 2.4), SAME, 0.0, paint.accent);
            for tube in [-1.5, -0.5, 0.5, 1.5] {
                plates.bar(v(tube, 5.65, 0.0), v(tube, 5.65, -1.12), [0.42, 0.42], paint.bone);
            }
        }
    }
    plates
}

fn lamps() -> Plates {
    let mut plates = Plates::default();
    plates.block(Vec3::new(0.0, 2.35, -1.98), Vec3::new(2.3, 0.26, 0.5), SAME, 0.0, Vec3::ONE);
    plates.block(Vec3::new(0.0, 1.9, 2.55), Vec3::new(1.7, 0.3, 0.2), SAME, 0.0, Vec3::splat(0.6));
    plates
}

fn thigh(paint: &Livery) -> Plates {
    let v = Vec3::new;
    let mut plates = Plates::default();
    plates.block(v(0.0, -0.1, 0.0), v(1.3, 1.3, 1.5), SAME, 0.0, STEEL);
    plates.block(v(0.0, -1.35, -0.1), v(1.3, 2.4, 1.7), v2(1.15, 1.1), 0.0, paint.armor * 1.5);
    plates
}

fn shin(paint: &Livery) -> Plates {
    let v = Vec3::new;
    let mut plates = Plates::default();
    plates.block(v(0.0, 0.0, 0.0), v(1.1, 1.1, 1.2), SAME, 0.0, STEEL);
    plates.block(v(0.0, -1.1, 0.0), v(1.2, 2.2, 1.4), v2(1.25, 1.2), -0.1, paint.armor * 1.5);
    plates.block(v(0.0, -0.1, -0.85), v(1.1, 1.0, 0.5), v2(0.8, 1.0), 0.0, paint.bone);
    plates.block(v(0.0, -2.6, -0.3), v(1.9, 0.6, 3.3), v2(0.7, 0.72), 0.2, STEEL * 1.5);
    plates
}

const fn v2(x: f32, z: f32) -> Vec2 {
    Vec2::new(x, z)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_light_mech_is_a_small_share_of_a_full_one() {
        let triangles = |plates: Plates| plates.at.len() / 3;
        for kind in [TroopKind::Lancer, TroopKind::Rocketeer] {
            let all = triangles(hull(kind, &RIVAL)) + triangles(lamps());
            let all = all + 2 * (triangles(thigh(&RIVAL)) + triangles(shin(&RIVAL)));
            assert!((600..2_000).contains(&all), "{all} triangles");
        }
    }

    #[test]
    fn its_feet_stay_on_the_ground_as_it_walks_and_stands() {
        let sole = |stance: &Stance, leg: usize| stance.legs[leg][1].transform_point(Vec3::NEG_Y * SHIN).y;
        let mut gait = Gait::default();
        for tick in 0..400 {
            let going = if tick < 200 { Vec3::new(8.0, 0.0, -30.0) } else { Vec3::ZERO };
            gait.step(going, 34.0, true, tick > 300, 1.0 / 60.0);
            let stance = gait.stance(Vec3::ZERO, 0.7, true);
            let feet = [sole(&stance, 0), sole(&stance, 1)];
            assert!(feet[0].min(feet[1]).abs() < 0.35, "{feet:?} at {tick}");
            assert!(feet[0].max(feet[1]) < 2.2, "{feet:?} at {tick}");
        }
    }
}
