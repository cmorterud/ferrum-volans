//! What a big battle is fought over, as it is drawn: the relays with the ring round each, and the siege guns. How one of
//! those comes down, takes aim, fires and leaves, or breaks. What all of it does is in mech-sim's contest.rs, and what the
//! screen says about it in goals.rs.

use crate::Draw;
use crate::art::Root;
use crate::camera::ChaseCamera;
use crate::cinema::smooth;
use crate::combat::{Combat, Particle, Quads, spark};
use crate::dust::Dust;
use crate::look::{Look, Plain, Style, art_shows};
use crate::rehearse;
use crate::sim::{Happened, Sim, vec3};
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use mech_art::{
    fx::{Burns, Dice, Fx, Kind, Puff},
    loose::{Loose, Thing},
    models::Workshop,
    surfaces::ColonyMaterial,
};
use mech_sim::{
    CELLS, EventKind, GUN_BURNS, GUN_COOLS, GUN_FALLS_FROM, GUN_STRIKES, GunPhase, News, Relay, SiegeGun, TICKS_PER_SECOND, World,
};
use std::f32::consts::{PI, TAU};

/// The light of each side, brightest at one.
pub const LIGHTS: [Vec3; 2] = [Vec3::new(0.16, 0.6, 1.0), Vec3::new(1.0, 0.2, 0.07)];
/// And of what nobody holds.
const NOBODYS: Vec3 = Vec3::new(0.75, 0.68, 0.55);
/// How high over its foot a relay hangs, which is over the head of whoever looks past it, and over the ground what a barrel
/// turns in. art/blender/stakes.py has the same.
const HANGS: f32 = 34.0;
const YOKE: f32 = 24.0;
/// How far from there the barrel ends, and where its hoops are: the first, and from one to the next.
const MUZZLE: f32 = 47.5;
const HOOPS: (f32, f32, usize) = (14.5, 4.6, 6);
/// How high it aims, and how it is stowed for the way down.
const AIMS: f32 = 0.72;
const STOWED: f32 = 1.45;
/// Seconds that it takes to bring the barrel down.
const UNFOLDS: f32 = 2.6;
/// How far behind the other side's start its shot comes down, in metres, and from how high.
const BEYOND: f32 = 420.0;
const HIGH: f32 = 2_600.0;

/// One of the pieces that move as one.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
enum Piece {
    Foot(usize),
    Head(usize),
    Mount(usize),
    Barrel(usize),
    Cell(usize, usize),
    /// What is left of it.
    Stub(usize, usize),
}

/// Whatever shines in the color of whoever has it.
#[derive(Component)]
struct Lamp(Piece);

/// Nobody's light, and that of each side.
#[derive(Resource)]
struct Paints([Handle<ColonyMaterial>; 3]);

#[derive(Resource)]
struct Show {
    dust: Dust,
    dice: Dice,
    /// Seconds until a broken gun goes off once more, and until a jet throws up dust again.
    next: [f32; 2],
    blows: f32,
    /// How bright each ring still is from being taken, 1 at first, and in whose color.
    flares: [(f32, Option<u8>); 3],
    /// A shot on its way: whose, and how many seconds ago.
    shot: Option<(u8, f32)>,
}

pub fn plugin(app: &mut App) {
    let dust = Dust { tint: Vec3::splat(0.6), dice: Dice(77) };
    let flares = [(0.0, None); 3];
    app.insert_resource(Show { dust, dice: Dice(78), next: [0.0; 2], blows: 0.0, flares, shot: None })
        .add_systems(Startup, put_up)
        .add_systems(Update, (stand, shine.run_if(resource_exists::<Paints>).run_if(art_shows)).in_set(Draw::Art))
        .add_systems(Update, (strike, burn).chain().in_set(Draw::Effects).before(crate::combat::draw));
}

/// For one timing only: the same fight without any of this drawn.
pub fn bare() -> bool {
    static BARE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *BARE.get_or_init(|| std::env::var_os("FV_BARE").is_some())
}

fn seconds(ticks: f32) -> f32 {
    ticks / TICKS_PER_SECOND as f32
}

fn all() -> impl Iterator<Item = Piece> {
    let relays = (0..3).flat_map(|relay| [Piece::Foot(relay), Piece::Head(relay)]);
    let cells = |side| (0..CELLS).flat_map(move |cell| [Piece::Cell(side, cell), Piece::Stub(side, cell)]);
    relays.chain((0..2).flat_map(move |side| [Piece::Mount(side), Piece::Barrel(side)].into_iter().chain(cells(side))))
}

/// The plain look of them, which is there from the start and waits for a battle.
fn put_up(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let root = commands.spawn((Plain, Transform::default(), Visibility::default())).id();
    let mut paint = |color| materials.add(StandardMaterial { base_color: color, perceptual_roughness: 0.8, ..default() });
    let (steel, pale) = (paint(Color::srgb(0.4, 0.42, 0.46)), paint(Color::srgb(0.8, 0.76, 0.66)));
    let sides = [Color::srgb(0.3, 0.62, 0.9), Color::srgb(0.9, 0.3, 0.2)].map(paint);
    let drum = |radius, height| Cylinder::new(radius, height).mesh().build().translated_by(Vec3::Y * height / 2.0);
    let foot = meshes.add(drum(11.0, 0.5));
    let head = meshes.add(Capsule3d::new(3.0, 8.0));
    let mount = meshes.add(drum(7.0, YOKE));
    let barrel = meshes.add(Cuboid::new(4.5, 4.5, MUZZLE + 8.0).mesh().build().translated_by(Vec3::NEG_Z * (MUZZLE - 8.0) / 2.0));
    let (cell, stub) = (meshes.add(drum(4.0, 11.0)), meshes.add(drum(5.0, 1.8)));
    for piece in all() {
        let (mesh, paint) = match piece {
            Piece::Foot(_) => (&foot, &steel),
            Piece::Head(_) => (&head, &pale),
            Piece::Mount(_) => (&mount, &steel),
            Piece::Barrel(_) => (&barrel, &pale),
            Piece::Cell(side, _) => (&cell, &sides[side]),
            Piece::Stub(..) => (&stub, &steel),
        };
        let drawn = (Mesh3d(mesh.clone()), MeshMaterial3d(paint.clone()));
        commands.spawn((piece, drawn, Transform::default(), Visibility::Hidden, ChildOf(root)));
    }
}

/// The detailed look. Runs when the place is built, with a battle or without one, since the next fight here may be one.
pub fn dress(mut commands: Commands, root: Res<Root>, mut workshop: Workshop) {
    let paints = ["stake_light", "stake_ours", "stake_theirs"].map(|slot| workshop.paint(slot));
    for piece in all() {
        let name = match piece {
            Piece::Foot(_) => "relay_foot",
            Piece::Head(_) => "relay_head",
            Piece::Mount(_) => "siege_mount",
            Piece::Barrel(_) => "siege_barrel",
            Piece::Cell(..) => "siege_cell",
            Piece::Stub(..) => "siege_cell_foot",
        };
        let whole = commands.spawn((piece, Transform::default(), Visibility::Hidden, ChildOf(root.0))).id();
        for (mesh, slot) in workshop.stake(name) {
            let paint = workshop.paint(&slot);
            let drawn = (Mesh3d(mesh.clone()), MeshMaterial3d(paint), Transform::default(), ChildOf(whole));
            let mut part = commands.spawn(drawn);
            if slot == "stake_light" {
                part.insert((Lamp(piece), NotShadowCaster));
                paints[1..].iter().for_each(|paint| rehearse::once(&mut commands, mesh.clone(), paint.clone()));
            }
        }
    }
    commands.insert_resource(Paints(paints));
}

/// How a gun stands between two ticks.
#[derive(Clone, Copy, Debug)]
struct Stands {
    /// How far over its place it is.
    up: f32,
    /// How high its barrel points, in radians, and how far that is pushed back, in metres.
    points: f32,
    back: f32,
    /// How far it leans over, in radians.
    leans: f32,
    /// How much of the time it takes to aim is over, from 0 to 1.
    aimed: f32,
}

/// `part` of a tick has gone by since the last.
fn stands(gun: &SiegeGun, world: &World, part: f32) -> Option<Stands> {
    let tuning = &world.tuning;
    let still = Stands { up: 0.0, points: AIMS, back: 0.0, leans: 0.0, aimed: 1.0 };
    Some(match gun.phase {
        GunPhase::Away => return None,
        GunPhase::Comes(left) => {
            // Fast at first, and the last of it on its engines.
            let whole = tuning.goal_comes.to_num::<f32>().max(0.1);
            let share = (seconds(f32::from(left) - part) / whole).clamp(0.0, 1.0);
            let high = GUN_FALLS_FROM.to_num::<f32>();
            Stands { up: high * share * share, points: STOWED, aimed: 0.0, ..still }
        }
        GunPhase::Aims(left) => {
            let whole = tuning.goal_aims.to_num::<f32>().max(0.1);
            let left = seconds(f32::from(left) - part);
            let unfolds = smooth((whole - left - 0.5) / UNFOLDS);
            Stands { points: STOWED.lerp(AIMS, unfolds), aimed: (1.0 - left / whole).clamp(0.0, 1.0), ..still }
        }
        GunPhase::Fires(left) => {
            let since = seconds(f32::from(GUN_STRIKES + GUN_COOLS - left) + part);
            let kick = if since < 0.06 { since / 0.06 } else { (-(since - 0.06) * 2.2).exp() };
            // Once that has struck it goes back up to where it came from.
            let goes = seconds(f32::from(GUN_COOLS) - f32::from(left) + part).max(0.0);
            let climbs = 70.0 * goes * goes;
            Stands { back: 7.5 * kick, up: climbs, points: AIMS.lerp(STOWED, smooth(goes / 1.2)), ..still }
        }
        GunPhase::Broken(left) => {
            let since = seconds(f32::from(GUN_BURNS - left) + part);
            let sags = smooth(since / 2.4);
            Stands { points: AIMS.lerp(-0.28, sags * sags), leans: 0.2 * smooth((since - 0.5) / 2.5), ..still }
        }
    })
}

/// Which way a gun points, and which way its model is turned.
fn turned(gun: &SiegeGun) -> Quat {
    Quat::from_rotation_y(f32::from(gun.yaw) / 65_536.0 * TAU)
}

/// Where its barrel turns, and which way that looks.
fn barrel(gun: &SiegeGun, stands: &Stands) -> Transform {
    let whole = turned(gun) * Quat::from_rotation_z(stands.leans);
    let rotation = whole * Quat::from_rotation_x(stands.points);
    let at = vec3(gun.at) + Vec3::Y * stands.up + whole * Vec3::Y * YOKE;
    Transform { translation: at + rotation * Vec3::Z * stands.back, rotation, ..default() }
}

/// Where a relay hangs. It sways a little, and sinks as it is taken.
fn hangs(relay: &Relay, now: f32, grounded: bool) -> Vec3 {
    let high = if grounded { HANGS } else { 0.0 };
    vec3(relay.at) + Vec3::Y * (high + 0.8 * (now * 1.1 + relay.at.x.to_num::<f32>()).sin())
}

/// Puts every piece where it is in this frame, or away.
fn stand(
    sim: Res<Sim>,
    fixed: Res<Time<Fixed>>,
    mut pieces: Query<(&Piece, &mut Transform, &mut Visibility)>,
    mut away: Local<bool>,
) {
    let world = &sim.world;
    let Some(contest) = world.contest.as_ref().filter(|_| !bare()) else {
        if !std::mem::replace(&mut *away, true) {
            pieces.iter_mut().for_each(|(.., mut visibility)| *visibility = Visibility::Hidden);
        }
        return;
    };
    *away = false;
    let part = fixed.overstep_fraction();
    let now = seconds(world.tick as f32 + part);
    let grounded = !sim.in_space();
    let guns = [0, 1].map(|side| stands(&contest.guns[side], world, part));
    for (piece, mut place, mut visibility) in &mut pieces {
        let at = match *piece {
            Piece::Foot(relay) => grounded.then(|| Transform::from_translation(vec3(contest.relays[relay].at))),
            Piece::Head(relay) => {
                let relay = &contest.relays[relay];
                // It turns toward whoever takes it, and the faster the more of them are there.
                let turn = now * 0.35 + relay.pull.to_num::<f32>() * PI;
                Some(Transform::from_translation(hangs(relay, now, grounded)).with_rotation(Quat::from_rotation_y(turn)))
            }
            Piece::Mount(side) => guns[side].map(|stands| {
                let gun = &contest.guns[side];
                let turn = turned(gun) * Quat::from_rotation_z(stands.leans);
                Transform::from_translation(vec3(gun.at) + Vec3::Y * stands.up).with_rotation(turn)
            }),
            Piece::Barrel(side) => guns[side].map(|stands| barrel(&contest.guns[side], &stands)),
            Piece::Cell(side, cell) | Piece::Stub(side, cell) => {
                let whole =
                    contest.cells(side as u8)[cell].standing() && !matches!(contest.guns[side].phase, GunPhase::Broken(_));
                let whole = whole || matches!(contest.guns[side].phase, GunPhase::Comes(_));
                guns[side].filter(|_| whole || matches!(piece, Piece::Stub(..))).map(|stands| {
                    let gun = &contest.guns[side];
                    Transform::from_translation(vec3(gun.cell(cell)) + Vec3::Y * stands.up).with_rotation(turned(gun))
                })
            }
        };
        visibility.set_if_neq(if at.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        if let Some(at) = at {
            place.set_if_neq(at);
        }
    }
}

/// Gives every lamp the light of whoever has it.
fn shine(sim: Res<Sim>, paints: Res<Paints>, mut lamps: Query<(&Lamp, &mut MeshMaterial3d<ColonyMaterial>)>) {
    let Some(contest) = &sim.world.contest else { return };
    for (Lamp(piece), mut paint) in &mut lamps {
        let side = match *piece {
            Piece::Foot(relay) | Piece::Head(relay) => contest.relays[relay].owner.map(usize::from),
            Piece::Mount(side) | Piece::Barrel(side) | Piece::Cell(side, _) | Piece::Stub(side, _) => Some(side),
        };
        let wanted = &paints.0[side.map_or(0, |side| side + 1)];
        if paint.0 != *wanted {
            paint.0 = wanted.clone();
        }
    }
}

/// Where a side's shot comes down: a good way behind where the other side starts, out of reach of everybody.
fn target(world: &World, side: u8) -> Vec3 {
    let spawns = [0, 1].map(|index: usize| vec3(world.arena.spawns[index].0));
    let way = (spawns[usize::from(1 - side)] - spawns[usize::from(side)]).with_y(0.0).normalize_or(Vec3::NEG_Z);
    spawns[usize::from(1 - side)] + way * BEYOND
}

/// What a moment of it throws about.
fn strike(
    (time, sim, look): (Res<Time>, Res<Sim>, Res<Look>),
    mut happened: MessageReader<Happened>,
    mut show: ResMut<Show>,
    mut combat: ResMut<Combat>,
    (mut fx, mut loose): (ResMut<Fx>, ResMut<Loose>),
) {
    let show = &mut *show;
    for flare in &mut show.flares {
        flare.0 = (flare.0 - time.delta_secs() * 1.4).max(0.0);
    }
    show.shot = show.shot.map(|(side, since)| (side, since + time.delta_secs())).filter(|(_, since)| *since < 4.0);
    let Some(contest) = &sim.world.contest else {
        show.shot = None;
        happened.clear();
        return;
    };
    let art = look.shown == Style::Art;
    let fx = &mut *fx;
    show.dust.tint = fx.dust();
    for Happened(event) in happened.read() {
        let EventKind::Goals(news) = event.kind else { continue };
        match news {
            News::Taken { relay, side } => {
                show.flares[relay] = (1.0, Some(side));
                let light = LIGHTS[usize::from(side)];
                let at = vec3(contest.relays[relay].at) + Vec3::Y * if sim.in_space() { 0.0 } else { HANGS };
                combat.surge(at, Vec3::ZERO, 60.0, light * 3.0, 3.0e8);
            }
            News::Lost { relay } => {
                show.flares[relay] = (0.6, None);
                let at = vec3(contest.relays[relay].at) + Vec3::Y * if sim.in_space() { 0.0 } else { HANGS };
                for _ in 0..14 {
                    let away = combat.scatter().normalize_or(Vec3::Y) * 30.0;
                    combat.add(Particle { fall: 30.0, ..spark(at, away, 0.8, 0.35, NOBODYS * 4.0) });
                }
            }
            News::GunComes { .. } => {}
            News::GunLands { side } => {
                let at = vec3(contest.guns[usize::from(side)].at);
                combat.flash(at + Vec3::Y * 6.0, Vec3::new(1.0, 0.7, 0.45), 9.0e8, 0.4);
                if !art || sim.in_space() {
                    continue;
                }
                // It goes out over the ground in a ring.
                for index in 0..30 {
                    let turn = (index as f32 + show.dice.unit()) / 30.0 * TAU;
                    let out = Vec3::new(turn.cos(), 0.0, turn.sin());
                    let velocity = out * show.dice.range(38.0, 72.0) + Vec3::Y * show.dice.range(2.0, 12.0);
                    show.dust.puff(fx, at + out * 12.0 + Vec3::Y * 2.0, velocity, Vec2::new(6.0, 20.0), 2.0, 1.7);
                }
                show.dust.debris(fx, &mut loose, at, 18, 34.0, 1.6);
            }
            News::GunFires { side } => {
                let gun = &contest.guns[usize::from(side)];
                let Some(stands) = stands(gun, &sim.world, 0.0) else { continue };
                let barrel = barrel(gun, &stands);
                let (way, mouth) = (*barrel.forward(), barrel.transform_point(Vec3::NEG_Z * MUZZLE));
                let light = LIGHTS[usize::from(side)];
                show.shot = Some((side, 0.0));
                combat.flash(mouth, light * 0.5 + 0.6, 2.4e9, 0.6);
                combat.surge(mouth, Vec3::ZERO, 95.0, light * 4.0, 1.5e9);
                for _ in 0..50 {
                    let away = (way * 1.4 + combat.scatter()).normalize_or(way) * (90.0 + 70.0 * combat.dice());
                    combat.add(Particle { drag: 1.1, fall: 20.0, ..spark(mouth, away, 1.0, 0.7, light * 5.0 + 1.0) });
                }
                if !art {
                    continue;
                }
                for _ in 0..14 {
                    let velocity = way * show.dice.range(30.0, 120.0) + show.dice.ball() * 24.0;
                    show.dust.puff(fx, mouth, velocity, Vec2::new(5.0, 24.0), 2.6, 1.6);
                }
                let foot = vec3(gun.at);
                for index in (0..26).filter(|_| !sim.in_space()) {
                    let turn = (index as f32 + show.dice.unit()) / 26.0 * TAU;
                    let out = Vec3::new(turn.cos(), 0.0, turn.sin());
                    show.dust.puff(
                        fx,
                        foot + out * 16.0 + Vec3::Y * 2.0,
                        out * 60.0 + Vec3::Y * 6.0,
                        Vec2::new(5.0, 17.0),
                        1.8,
                        1.8,
                    );
                }
            }
            News::GunStrikes { side } => {
                let at = target(&sim.world, side);
                combat.flash(at + Vec3::Y * 60.0, Vec3::new(1.0, 0.8, 0.6), 2.0e10, 1.4);
                combat.explode(at + Vec3::Y * 20.0, 9.0, Vec3::new(4.0, 2.2, 0.9));
                if art {
                    fx.explosion(at + Vec3::Y * 40.0, 130.0, &mut show.dice);
                    for _ in 0..5 {
                        let off = show.dice.ball() * Vec3::new(130.0, 30.0, 130.0);
                        fx.explosion(at + off + Vec3::Y * 30.0, show.dice.range(45.0, 80.0), &mut show.dice);
                    }
                }
            }
            News::GunBreaks { side } => {
                show.next[usize::from(side)] = 0.0;
                let gun = &contest.guns[usize::from(side)];
                let at = vec3(gun.at) + Vec3::Y * 15.0;
                let light = LIGHTS[usize::from(side)];
                combat.surge(at, Vec3::ZERO, 120.0, light * 4.0, 2.0e9);
                combat.explode(at, 4.5, light * 3.0);
                if art {
                    fx.explosion(at, 30.0, &mut show.dice);
                    for _ in 0..22 {
                        let fast = (show.dice.ball() + Vec3::Y * 0.8) * show.dice.range(25.0, 70.0);
                        loose.throw(Thing::Shard, at + show.dice.ball() * 7.0, fast, show.dice.range(1.0, 3.2), true, fx.now);
                    }
                }
            }
        }
    }
}

/// What goes on for as long as a gun comes, goes or burns.
fn burn(
    (time, sim, look, fixed): (Res<Time>, Res<Sim>, Res<Look>, Res<Time<Fixed>>),
    view: Single<&Transform, With<ChaseCamera>>,
    mut show: ResMut<Show>,
    mut combat: ResMut<Combat>,
    (mut fx, mut loose): (ResMut<Fx>, ResMut<Loose>),
) {
    let Some(contest) = &sim.world.contest else { return };
    let step = time.delta_secs();
    if step == 0.0 || look.shown != Style::Art {
        return;
    }
    let (show, fx) = (&mut *show, &mut *fx);
    let part = fixed.overstep_fraction();
    show.blows -= step;
    let blows = show.blows <= 0.0;
    if blows {
        show.blows = 0.05;
    }
    for (side, gun) in contest.guns.iter().enumerate() {
        let Some(stands) = stands(gun, &sim.world, part) else { continue };
        let at = vec3(gun.at);
        let burns = match gun.phase {
            GunPhase::Comes(_) => 1.0,
            GunPhase::Fires(left) if left < GUN_COOLS => 0.9,
            _ => 0.0,
        };
        if burns > 0.0 {
            // On four engines, between its claws.
            for turn in 0..3 {
                let out = turned(gun) * Quat::from_rotation_y((turn as f32 * 120.0 + 60.0_f32).to_radians()) * Vec3::NEG_Z;
                let nozzle = at + Vec3::Y * (stands.up + 2.0) + out * 5.0;
                fx.flame(nozzle, Vec3::NEG_Y, 1.9, burns, 0.3, time.elapsed_secs(), Burns::default());
            }
            let ground = !sim.in_space() && stands.up < 90.0;
            if blows && ground {
                let hard = 1.0 - stands.up / 90.0;
                for _ in 0..3 {
                    let turn = show.dice.range(0.0, TAU);
                    let out = Vec3::new(turn.cos(), 0.0, turn.sin());
                    let velocity = out * 60.0 * hard + Vec3::Y * 5.0;
                    show.dust.puff(fx, at + out * 9.0 + Vec3::Y * 1.5, velocity, Vec2::new(4.0, 14.0), 1.5, 1.6);
                }
            }
        }
        let GunPhase::Broken(left) = gun.phase else { continue };
        show.next[side] -= step;
        if show.next[side] <= 0.0 {
            show.next[side] = show.dice.range(0.25, 0.6);
            let from = at + Vec3::Y * show.dice.range(4.0, 26.0) + show.dice.ball() * 7.0;
            fx.explosion(from, show.dice.range(5.0, 11.0), &mut show.dice);
            combat.flash(from, Vec3::new(1.0, 0.55, 0.25), 3.0e8, 0.25);
        }
        if left == 1 && show.next[side] < 9.0 {
            // The last of it. After this there is nothing left to see, so this has to hide that.
            show.next[side] = 10.0;
            fx.explosion(at + Vec3::Y * 12.0, 42.0, &mut show.dice);
            combat.explode(at + Vec3::Y * 12.0, 5.0, Vec3::new(4.0, 2.2, 0.9));
            show.dust.debris(fx, &mut loose, at, 20, 40.0, 2.0);
        }
        if blows && view.translation.distance(at) > 30.0 {
            fx.puff(Puff {
                kind: Kind::Smoke,
                born: fx.now,
                life: show.dice.range(1.6, 2.8),
                at: at + Vec3::Y * 16.0 + show.dice.ball() * 5.0,
                velocity: Vec3::Y * show.dice.range(12.0, 24.0) + show.dice.ball() * 4.0,
                drag: 0.5,
                size: Vec2::new(5.0, 16.0),
                color: Vec3::splat(0.1),
                hide: 0.8,
                seed: show.dice.unit(),
                weight: 0.0,
            });
        }
    }
}

/// The light of all of it: the ring round each relay, the field round a gun, its hoops as it takes aim, and its shot.
pub fn draw(sim: &Sim, show: &Lights, part: f32, view: &Transform, glow: &mut Quads) {
    if bare() {
        return;
    }
    let world = &sim.world;
    let Some(contest) = &world.contest else { return };
    let now = seconds(world.tick as f32 + part);
    let ring = world.tuning.relay_ring.to_num::<f32>();
    for (relay, (flare, by)) in contest.relays.iter().zip(show.flares) {
        draw_relay(relay, ring, now, (flare, by), !sim.in_space(), view, glow);
    }
    for (side, gun) in contest.guns.iter().enumerate() {
        let Some(stands) = stands(gun, world, part) else { continue };
        let light = LIGHTS[side];
        if gun.stands() {
            let whole = world.tuning.goal_aims.to_num::<f32>();
            let up = smooth(stands.aimed * whole / 1.2);
            draw_field(vec3(gun.at), contest.field.to_num::<f32>() * up, light, now, !sim.in_space(), view, glow);
        }
        if matches!(gun.phase, GunPhase::Broken(_) | GunPhase::Comes(_)) {
            continue;
        }
        // The hoops fill up one after another, so that it can be read from afar how long there is left.
        let barrel = barrel(gun, &stands);
        let (right, up, way) = (*barrel.right(), *barrel.up(), *barrel.forward());
        let fading = if gun.stands() { 1.0 } else { (-stands.up * 0.02).exp() * 0.7 };
        for hoop in 0..HOOPS.2 {
            let full = (stands.aimed * HOOPS.2 as f32 - hoop as f32).clamp(0.0, 1.0);
            if full <= 0.0 {
                continue;
            }
            let at = barrel.translation + way * (HOOPS.0 + HOOPS.1 * hoop as f32);
            let bright = full * full * (1.6 + 0.5 * (now * 9.0 - hoop as f32).sin()) * fading;
            glow.ring(at, (right, up), 3.1, 1.3, (light * bright).extend(1.0));
            glow.spot(at, 6.0 * full, view, (light * 0.35 * bright).extend(1.0));
        }
        // And the last moment before it fires is seen from everywhere.
        let soon = smooth((stands.aimed - 0.9) / 0.1) * fading;
        let mouth = barrel.translation + way * MUZZLE;
        if soon > 0.0 {
            glow.spot(mouth, 5.0 + 13.0 * soon, view, ((light * 1.5 + 0.5) * soon).extend(1.0));
        }
    }
    if let Some((side, since)) = show.shot {
        draw_shot(contest.guns.get(usize::from(side)), target(world, side), side, since, view, glow);
    }
}

/// What [`draw`] has to know besides the fight.
pub struct Lights {
    flares: [(f32, Option<u8>); 3],
    shot: Option<(u8, f32)>,
}

/// The same for whoever draws it.
#[derive(bevy::ecs::system::SystemParam)]
pub struct Shines<'w>(Res<'w, Show>);

impl Shines<'_> {
    pub fn lights(&self) -> Lights {
        Lights { flares: self.0.flares, shot: self.0.shot }
    }
}

fn light_of(side: Option<u8>) -> Vec3 {
    side.map_or(NOBODYS, |side| LIGHTS[usize::from(side)])
}

fn draw_relay(
    relay: &Relay,
    ring: f32,
    now: f32,
    (flare, by): (f32, Option<u8>),
    grounded: bool,
    view: &Transform,
    glow: &mut Quads,
) {
    /// Pieces of the ring, and how far over the ground it is.
    const PIECES: usize = 64;
    const OVER: f32 = 0.45;
    let middle = vec3(relay.at);
    let away = view.translation.distance(middle);
    // Thin lines on the ground, wider from afar so that they don't flicker.
    let half = 0.55 + away * 0.0013;
    let owner = light_of(relay.owner);
    let pull = relay.pull.to_num::<f32>();
    let whose = light_of((pull != 0.0).then_some(u8::from(pull < 0.0)));
    let filled = pull.abs() * PIECES as f32;
    let fights = relay.there[0] > 0 && relay.there[1] > 0;
    let beats = if fights { 0.6 + 0.4 * (now * 14.0).sin() } else { 1.0 };
    let edge = |step: usize, radius: f32| {
        let (sin, cos) = (step as f32 / PIECES as f32 * TAU).sin_cos();
        middle + Vec3::new(sin * radius, if grounded { OVER } else { 0.0 }, cos * radius)
    };
    for step in 0..PIECES {
        let full = (filled - step as f32).clamp(0.0, 1.0);
        let color = (owner * 0.55).lerp(whose * 1.5 * beats, full) + light_of(by) * 2.0 * flare;
        let half = half * (1.0 + 1.4 * full + 2.0 * flare);
        let corners =
            [edge(step, ring - half), edge(step, ring + half), edge(step + 1, ring + half), edge(step + 1, ring - half)];
        glow.quad(corners, (0.5, 0.5), (color.extend(1.0), color.extend(1.0)));
    }
    // From the plate up to what hangs over it, and a thread above that finds it behind a house.
    let head = hangs(relay, now, grounded);
    let bright = 0.5 + 0.35 * pull.abs() + 1.5 * flare;
    if grounded {
        let low = (owner * 0.5 * bright).extend(1.0);
        glow.stripe(middle + Vec3::Y * 0.5, head - Vec3::Y * 6.0, (2.0, 0.5), (0.5, 0.5), view, (low, low));
    }
    let thread = 0.35 + away * 0.0011;
    let (from, to) = (head + Vec3::Y * 7.0, head + Vec3::Y * 190.0);
    let ends = ((owner * 0.9 * bright).extend(1.0), Vec4::ZERO);
    glow.stripe(from, to, (thread, thread), (0.5, 0.5), view, ends);
    glow.spot(head + Vec3::Y * 0.4, 7.5, view, (owner * 0.35 * bright).extend(1.0));
}

/// A lattice of light in the shape of a dome, or of a whole ball in open space. Lines cost next to nothing, where a skin that is seen
/// through would cover half of the screen for whoever goes in there.
fn draw_field(middle: Vec3, radius: f32, light: Vec3, now: f32, grounded: bool, view: &Transform, glow: &mut Quads) {
    if radius < 1.0 {
        return;
    }
    const RIBS: usize = 14;
    const STEPS: usize = 10;
    let low = if grounded { 0.0 } else { -PI / 2.0 };
    let away = view.translation.distance(middle);
    let half = 0.22 + (away - radius).max(0.0) * 0.0011;
    let at = |turn: f32, up: f32| middle + Vec3::new(turn.sin() * up.cos(), up.sin(), turn.cos() * up.cos()) * radius;
    // A wave of light runs up it again and again.
    let bright = |up: f32| {
        let wave = ((up - low) / (PI / 2.0 - low) * 2.0 - now * 0.45).rem_euclid(1.0);
        0.42 + 0.7 * (1.0 - wave).powi(5)
    };
    for rib in 0..RIBS {
        // Each leans, so that they cross, and that looks woven.
        for lean in [-0.5_f32, 0.5] {
            let turn = rib as f32 / RIBS as f32 * TAU;
            let line: Vec<_> = (0..=STEPS)
                .map(|step| {
                    let share = step as f32 / STEPS as f32;
                    let up = low + (1.42 - low) * share;
                    (at(turn + lean * share * 1.6, up), half, (light * bright(up)).extend(1.0))
                })
                .collect();
            glow.band(&line, 0.0, view);
        }
    }
    let foot = if grounded { 0.02 } else { 0.0 };
    for up in [foot, 1.42] {
        let line: Vec<_> =
            (0..=48).map(|step| (at(step as f32 / 48.0 * TAU, up), half * 1.8, (light * 1.3).extend(1.0))).collect();
        glow.band(&line, 0.0, view);
    }
}

/// It goes up out of sight, and comes down on the other side a moment later.
fn draw_shot(gun: Option<&SiegeGun>, target: Vec3, side: u8, since: f32, view: &Transform, glow: &mut Quads) {
    let Some(gun) = gun else { return };
    let light = LIGHTS[usize::from(side)];
    let aims = turned(gun) * Quat::from_rotation_x(AIMS);
    let from = vec3(gun.at) + Vec3::Y * YOKE + aims * Vec3::NEG_Z * MUZZLE;
    let strikes = seconds(f32::from(GUN_STRIKES));
    let mut pillar = |a: Vec3, b: Vec3, wide: f32, bright: f32| {
        for (wide, color) in [(wide * 3.2, light * 0.5), (wide, light * 2.0 + 0.5), (wide * 0.35, Vec3::splat(4.0))] {
            let (near, far) = ((color * bright).extend(1.0), (color * bright * 0.3).extend(1.0));
            glow.stripe(a, b, (wide, wide * 1.6), (0.5, 0.5), view, (near, far));
        }
    };
    let up = (1.0 - since / 1.0).clamp(0.0, 1.0);
    if up > 0.0 {
        pillar(from, from + aims * Vec3::NEG_Z * HIGH, 6.0 * up.sqrt(), up * up * 1.4);
    }
    // It is seen to come.
    let down = since - strikes + 0.35;
    if down > 0.0 {
        let falls = (down / 0.35).min(1.0);
        let left = (1.0 - (down - 0.35).max(0.0) / 1.1).clamp(0.0, 1.0);
        let high = target + Vec3::Y * HIGH;
        pillar(high.lerp(target, falls), high, 16.0 * left.sqrt(), left * left * 1.6);
    }
}

/// How hard it shakes whoever is there.
pub fn shakes(world: &World, kind: &EventKind, from: Vec3) -> f32 {
    let (EventKind::Goals(news), Some(contest)) = (kind, &world.contest) else { return 0.0 };
    let near = |side: u8, reach: f32| {
        let at = vec3(contest.guns[usize::from(side)].at);
        (1.0 - at.distance(from) / reach).max(0.0).sqrt()
    };
    match *news {
        News::GunLands { side } => 0.7 * near(side, 260.0),
        News::GunFires { side } => 0.15 + 0.7 * near(side, 500.0),
        News::GunStrikes { .. } => 0.45,
        News::GunBreaks { side } => 0.15 + 0.8 * near(side, 350.0),
        _ => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Fight;

    /// A battle with goals in the simulation's own colony.
    fn battle() -> Sim {
        Sim::new(default(), Fight::BATTLE, default(), &[default(); 2]).with_goals(true)
    }

    #[test]
    fn a_gun_comes_down_aims_and_leaves_without_a_jump() {
        let sim = battle();
        let world = &sim.world;
        let mut gun = world.contest.as_ref().unwrap().guns[0].clone();
        let (comes, aims) = [world.tuning.goal_comes, world.tuning.goal_aims].map(|time| time.to_num::<f32>() * 60.0).into();
        let comes = (1..=comes as u16).rev().map(GunPhase::Comes);
        let aims = (1..=aims as u16).rev().map(GunPhase::Aims);
        let fires = (1..=GUN_STRIKES + GUN_COOLS).rev().map(GunPhase::Fires);
        let mut last: Option<Stands> = None;
        for phase in comes.chain(aims).chain(fires) {
            gun.phase = phase;
            for part in [0.0, 0.5, 1.0] {
                let now = stands(&gun, world, part).unwrap();
                if let Some(last) = last {
                    assert!((now.up - last.up).abs() < 6.0, "{phase:?} from {} to {}", last.up, now.up);
                    assert!((now.points - last.points).abs() < 0.05, "{phase:?}");
                }
                last = Some(now);
            }
        }
        gun.phase = GunPhase::Away;
        assert!(stands(&gun, world, 0.0).is_none());
    }

    #[test]
    fn everything_that_shines_is_a_place_with_a_color() {
        let mut sim = battle();
        let lights = Lights { flares: [(1.0, Some(0)), (0.5, None), (0.0, Some(1))], shot: Some((1, 1.0)) };
        for phase in [GunPhase::Comes(50), GunPhase::Aims(40), GunPhase::Fires(200), GunPhase::Broken(90)] {
            sim.world.contest.as_mut().unwrap().guns.iter_mut().for_each(|gun| gun.phase = phase);
            let mut glow = Quads::default();
            draw(&sim, &lights, 0.5, &Transform::from_xyz(0.0, 20.0, 300.0), &mut glow);
            assert!(glow.sound() && glow.len() > 200 && glow.len() < 3_000, "{phase:?}: {}", glow.len());
        }
    }
}
