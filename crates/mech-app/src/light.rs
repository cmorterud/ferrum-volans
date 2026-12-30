//! The light mechs of a battle: two legs, one weapon and no more detail than shows from far off. There are many of them,
//! so all of a kind share the meshes of their few pieces, and the graphics card draws each piece of a side in one go.
//!
//! The simulation only says where each is and where it aims. How it walks, reels from a hit and goes down is worked
//! out here, and nothing of that changes a fight. The plain look has the same mechs in blocks (blocks.rs), without
//! the falls.

mod blocks;
mod falls;
mod flyers;
mod land;

use crate::Draw;
use crate::art;
use crate::combat::Combat;
use crate::look::{Look, Style, art_shows};
use crate::menu;
use crate::rehearse::once;
use crate::sever::Severed;
use crate::sim::{Happened, Shown, Sim, Team, vec3};
use bevy::ecs::system::SystemParam;
use bevy::light::NotShadowCaster;
use bevy::mesh::MeshTag;
use bevy::prelude::*;
use falls::{Around, Blow, Cue, Fall, Hold};
use land::Bones;
use mech_art::fx::{Burns, Dice, Fx, Kind, Puff, draw};
use mech_art::light_mechs::{Models, tag};
use mech_art::loose::{Loose, Thing};
use mech_art::models::Workshop;
use mech_art::surfaces::{LIONFISH, RABBLE};
use mech_sim::{EventKind, TICKS_PER_SECOND, Troop, TroopKind};
use std::f32::consts::{PI, TAU};

/// The joint of a Rocketeer's fan as it stands straight, with its feet at the origin. It is that of light_mechs.py.
const FAN: Vec3 = Vec3::new(0.0, 7.9, 1.5);
/// Meters that a pair of steps covers at full speed, on legs of the usual length.
const PACE: f32 = 15.0;
/// Seconds that one takes to get up.
const WAKES: f32 = 1.6;

/// Where each piece is in a list of them. A leg's two are left and right.
mod slot {
    pub const HULL: usize = 0;
    pub const GUN: usize = 1;
    /// What it has on its back, or whatever else hangs from its hull.
    pub const EXTRA: usize = 2;
    pub const THIGHS: usize = 3;
    pub const SHINS: usize = 5;
    pub const FEET: usize = 7;
    /// Those that fly have no feet, and a head of its own. Some have fans.
    pub const HEAD: usize = EXTRA;
    pub const FANS: usize = 9;
    pub const ROTORS: usize = 11;
}
const PIECES: usize = 13;

/// A piece of a light mech, and which of them it belongs to. Whatever casts its shadow is one more.
#[derive(Component)]
pub struct Piece {
    of: usize,
    slot: usize,
    /// What glows on the hull.
    pub lit: bool,
}

impl Piece {
    pub fn of(&self) -> usize {
        self.of
    }

    /// Whether it is this piece's shadow, or the other way round.
    pub fn is_like(&self, other: &Self) -> bool {
        (self.of, self.slot, self.lit) == (other.of, other.slot, other.lit)
    }

    /// Whether it hangs from that one.
    pub fn hangs_from(&self, other: &Self) -> bool {
        let from = match self.slot {
            on if self.lit => on,
            slot::HULL => return false,
            slot::GUN | slot::EXTRA => slot::HULL,
            leg if leg < slot::SHINS => slot::HULL,
            slot::FANS..slot::ROTORS => slot::HULL,
            leg => leg - 2,
        };
        self.of == other.of && !other.lit && other.slot == from
    }
}

/// What all of a kind have in common.
struct Build {
    kind: TroopKind,
    /// How it flies, if it has a model for that.
    shape: Option<&'static flyers::Shape>,
    /// Its legs, if it walks.
    bones: Bones,
    /// Whether it is taller than it is long, with a head on top, and holds its gun in its hands.
    upright: bool,
    /// The joint of its gun, and how far ahead of that and to each side the shots leave it.
    joint: Vec3,
    reach: f32,
    apart: f32,
    /// The joint of what else hangs from its hull.
    extra: Vec3,
    /// The box round each piece, by its least and its greatest corner. Hardly any has all of them.
    boxes: [Option<(Vec3, Vec3)>; PIECES],
    /// What of each piece sticks out farthest.
    corners: [Vec<Vec3>; PIECES],
}

/// One thing to draw for each mech of a kind.
#[derive(Clone)]
struct Drawn {
    slot: usize,
    lit: bool,
    mesh: Handle<Mesh>,
    shadow: Option<Handle<Mesh>>,
}

/// What a look draws them with.
struct Kit {
    builds: [Build; KINDS.len()],
    /// By their sides, and then by their kinds.
    drawn: [[Vec<Drawn>; KINDS.len()]; 2],
}

#[derive(Resource)]
pub struct Kits {
    blocks: Kit,
    metal: Handle<StandardMaterial>,
    /// What each side's eyes glow with.
    glow: [Handle<StandardMaterial>; 2],
}

/// The detailed look's, once its models are loaded.
#[derive(Resource)]
pub struct Detailed {
    kit: Kit,
    models: Models,
}

fn index(kind: TroopKind) -> usize {
    kind as usize
}

const KINDS: [TroopKind; TroopKind::ALL.len()] = TroopKind::ALL;

/// How each is held, carried from frame to frame.
#[derive(Resource, Default)]
pub struct Gaits {
    all: Vec<Gait>,
    /// What falls did in this frame.
    cues: Vec<Cue>,
    /// How many of the first of those are from the moment itself, for which the simulation's event has its own sound.
    known: usize,
    /// What there is to hear of that, for `sound.rs`: where, how loud, and whether it is a blast.
    pub heard: Vec<(Vec3, f32, bool)>,
}

impl Gaits {
    /// The engines of one that flies: the mouth of each, which way it blows, and how hard.
    pub fn engines(&self, troop: usize) -> &[(Vec3, Vec3, f32)] {
        self.all.get(troop).map_or(&[], |gait| &gait.engines)
    }

    /// Where the shots of one leave it as it is drawn: the end of its gun, or of both.
    pub fn gun_ends(&self, troop: usize) -> Option<Vec<Vec3>> {
        let gait = self.all.get(troop)?;
        if let Some(end) = gait.end {
            return Some(vec![end]);
        }
        let (gun, [reach, apart]) = (gait.stance?.0[slot::GUN], gait.gun);
        let end = |side: f32| gun.transform_point(Vec3::new(apart * side, 0.0, -reach));
        Some(if apart > 0.0 { vec![end(1.0), end(-1.0)] } else { vec![end(0.0)] })
    }
}

#[derive(Default)]
struct Gait {
    /// How far it is through a pair of steps, in radians.
    stride: f32,
    /// The way its legs go, from the way its hull faces.
    hips: f32,
    /// 0 stands and 1 runs.
    pace: f32,
    /// How far its last shot still throws its weapon back.
    kick: f32,
    /// How far it is down on its knees: it lands hard, and braces to fire.
    squat: f32,
    /// How far its rockets are turned at whom they are for.
    trained: f32,
    /// 1 has nothing under its feet.
    air: f32,
    /// How far it tips forward and to its right as it flies through open space, in radians.
    tip: Vec2,
    /// How far its lance points up, in radians.
    nod: f32,
    /// How far a hit makes it lean, in radians, as its hull sees it: x right and y back. And how fast that grows.
    lean: Vec2,
    reel: Vec2,
    /// How far its feet have followed, in meters.
    catch: Vec2,
    /// How far they still have to go.
    late: f32,
    /// How far each foot is turned from the hull, to the left and in radians: standing, it stays where it is until it takes a step.
    turned: [f32; 2],
    /// Which one does, from where, and how far it is with that.
    step: Option<(usize, f32, f32)>,
    /// Seconds for which it hasn't stood quite right.
    uneasy: f32,
    /// How far it leans into a start and against a stop, and how fast that grows. And its velocity a moment ago.
    tilts: Vec2,
    tilting: Vec2,
    went: Vec3,
    /// Which way its hull faced in the last frame.
    yaw: Option<f32>,
    clock: f32,
    flash: f32,
    /// 1 is parked.
    asleep: f32,
    /// What it was hit by last in this frame.
    blow: Option<Blow>,
    fall: Option<Fall>,
    stance: Option<Stance>,
    /// The reach of its gun, and how far apart its two are.
    gun: [f32; 2],
    /// How it flies, if it does, and where the end of its gun is and its engines then: where each is, which way it blows
    /// and how hard.
    flight: flyers::Flight,
    end: Option<Vec3>,
    engines: Vec<(Vec3, Vec3, f32)>,
}

/// How a mech is held, seen from between its feet: x right, y up, and it faces -z.
#[derive(Clone, Copy)]
struct Pose {
    /// Its joint is at the hips.
    hull: Transform,
    /// Left and right.
    ankles: [Vec3; 2],
    toes: [Quat; 2],
    /// The way its knees bend.
    knees: Vec3,
    /// Which way its weapon points, and how far it has slid back.
    gun: Quat,
    slide: f32,
}

/// Where the pieces of one are in the world.
#[derive(Clone, Copy)]
struct Stance([Transform; PIECES]);

impl Pose {
    fn toward(&self, other: &Self, share: f32) -> Self {
        Self {
            hull: Transform {
                translation: self.hull.translation.lerp(other.hull.translation, share),
                rotation: self.hull.rotation.slerp(other.hull.rotation, share),
                scale: Vec3::ONE,
            },
            ankles: [0, 1].map(|leg| self.ankles[leg].lerp(other.ankles[leg], share)),
            toes: [0, 1].map(|leg| self.toes[leg].slerp(other.toes[leg], share)),
            knees: self.knees.lerp(other.knees, share).normalize_or(Vec3::NEG_Z),
            gun: self.gun.slerp(other.gun, share),
            slide: self.slide.lerp(other.slide, share),
        }
    }

    /// The same, that much larger.
    fn times(mut self, more: f32) -> Self {
        self.hull.translation *= more;
        self.ankles = self.ankles.map(|ankle| ankle * more);
        self.slide *= more;
        self
    }

    fn at(&self, frame: Transform, build: &Build) -> Stance {
        let bones = &build.bones;
        let hull = frame * self.hull;
        let on_hull = |joint: Vec3| hull.transform_point(joint - Vec3::Y * bones.hips);
        let gun = frame.rotation * self.gun;
        let mut places = [hull; PIECES];
        places[slot::GUN] =
            Transform { translation: on_hull(build.joint) + gun * Vec3::Z * self.slide, rotation: gun, scale: Vec3::ONE };
        places[slot::EXTRA].translation = on_hull(build.extra);
        for (leg, side) in [-1.0, 1.0].into_iter().enumerate() {
            let hip = hull.transform_point(Vec3::X * bones.hip * side);
            let (thigh, shin, foot) = limb(bones, hip, frame.transform_point(self.ankles[leg]), frame.rotation * self.knees);
            places[slot::THIGHS + leg] = thigh;
            places[slot::SHINS + leg] = shin;
            places[slot::FEET + leg] =
                Transform { translation: foot, rotation: frame.rotation * self.toes[leg], scale: Vec3::ONE };
        }
        Stance(places)
    }
}

/// The thigh and the shin that reach from a hip to an ankle, and where the ankle is then: it may be too far away.
fn limb(&Bones { thigh, shin, .. }: &Bones, hip: Vec3, ankle: Vec3, knees: Vec3) -> (Transform, Transform, Vec3) {
    let way = (ankle - hip).normalize_or(Vec3::NEG_Y);
    let long = hip.distance(ankle).clamp((thigh - shin).abs() + 0.75, thigh + shin - 0.02);
    let ahead = (knees - way * knees.dot(way)).normalize_or(way.any_orthonormal_vector());
    let along = (thigh * thigh + long * long - shin * shin) / (2.0 * long);
    let out = (thigh * thigh - along * along).max(0.0).sqrt();
    let (knee, end) = (hip + way * along + ahead * out, hip + way * long);
    let bone = |from: Vec3, to: Vec3| {
        let up = (from - to).normalize_or(Vec3::Y);
        let back = (-ahead - up * up.dot(-ahead)).normalize_or(Vec3::Z);
        Transform::from_translation(from).with_rotation(Quat::from_mat3(&Mat3::from_cols(up.cross(back), up, back)))
    };
    (bone(hip, knee), bone(knee, end), end)
}

/// What a mech does in a frame, as far as that shows.
struct Doing {
    /// Its velocity as its hull sees it: x right and z back.
    going: Vec3,
    top: f32,
    grounded: bool,
    winding: bool,
    /// How far its target is up, in radians.
    nod: f32,
    in_space: bool,
    parked: bool,
    /// How far it has turned to its left in this frame, in radians.
    turned: f32,
    /// How much longer its legs are than usual.
    longer: f32,
}

impl Gait {
    /// Moves it on to this frame.
    fn step(&mut self, doing: &Doing, seconds: f32) {
        let ease = |rate: f32| 1.0 - (-rate * seconds).exp();
        let going = doing.going;
        let speed = going.xz().length();
        let pace = if doing.grounded { (speed / doing.top.max(1.0)).min(1.2) } else { 0.0 };
        self.pace += (pace - self.pace) * ease(8.0);
        // Its legs turn toward where it goes, or away from there and walk backward.
        let back = going.z > speed * 0.35;
        let ahead = if back { -going } else { going };
        let hips = if speed > 3.0 { (-ahead.x).atan2(-ahead.z).clamp(-1.4, 1.4) } else { 0.0 };
        self.hips += (hips - self.hips) * ease(7.0);
        let long = PACE * (0.45 + 0.55 * self.pace.min(1.0)) * doing.longer;
        self.stride = (self.stride + if back { -1.0 } else { 1.0 } * speed * seconds / long * TAU).rem_euclid(TAU);
        self.kick *= (-6.0 * seconds).exp();
        self.flash *= (-11.0 * seconds).exp();
        let squat = if doing.winding { 0.75 } else { 0.0 };
        self.squat += (squat - self.squat) * ease(9.0);
        self.air += (if doing.grounded { 0.0 } else { 1.0 } - self.air) * ease(10.0);
        self.nod += (doing.nod - self.nod) * ease(7.0);
        self.trained += (if doing.winding || self.kick > 0.25 { 1.0 } else { 0.0 } - self.trained) * ease(6.0);
        let tip = if doing.in_space {
            (Vec2::new(-going.z, going.x) / doing.top.max(1.0)).clamp_length_max(1.0) * Vec2::new(0.55, 0.4)
        } else {
            Vec2::ZERO
        };
        self.tip += (tip - self.tip) * ease(4.0);
        // It swings back over its feet, and a step that catches it comes a moment late.
        const STIFF: f32 = 62.0;
        const SOFT: f32 = 6.5;
        let seconds = seconds.min(0.05);
        self.turn_its_feet(doing, seconds);
        let drawn = going - self.went;
        self.went += drawn * (1.0 - (-5.0 * seconds).exp());
        let tilt = if doing.grounded { (drawn.xz() * 0.013).clamp_length_max(0.3) } else { Vec2::ZERO };
        self.tilting += ((tilt - self.tilts) * 75.0 - self.tilting * 7.5) * seconds;
        self.tilts += self.tilting * seconds;
        self.clock = (self.clock + seconds).rem_euclid(60.0);
        self.reel -= (self.lean * STIFF + self.reel * SOFT) * seconds;
        self.lean = (self.lean + self.reel * seconds).clamp_length_max(0.62);
        let behind = self.lean * 3.4 - self.catch;
        self.late = behind.length();
        self.catch += behind * (1.0 - (-8.0 * seconds).exp());
        let wakes = seconds / WAKES;
        self.asleep = if doing.parked { (self.asleep + wakes).min(1.0) } else { (self.asleep - wakes).max(0.0) };
    }

    /// Standing, its feet stay where they are as its hull turns, and it takes steps after that, one foot at a time.
    fn turn_its_feet(&mut self, doing: &Doing, seconds: f32) {
        /// How far a foot is turned at once, how far after a while, and how long that is and a step takes, in seconds.
        const FAR: f32 = 0.42;
        const NEAR: f32 = 0.12;
        const PATIENCE: f32 = 0.35;
        const STEP: f32 = 0.24;
        self.turned = self.turned.map(|foot| (foot - doing.turned).clamp(-1.1, 1.1));
        if self.pace > 0.2 || !doing.grounded {
            self.turned = self.turned.map(|foot| foot * (-11.0 * seconds).exp());
            (self.step, self.uneasy) = (None, 0.0);
            return;
        }
        if let Some((leg, from, done)) = &mut self.step {
            *from -= doing.turned;
            *done += seconds / STEP;
            let share = done.min(1.0);
            self.turned[*leg] = *from * (1.0 - share * share * (3.0 - 2.0 * share));
            if share >= 1.0 {
                self.step = None;
            }
            return;
        }
        let first = usize::from(self.turned[1].abs() > self.turned[0].abs());
        let most = self.turned[first].abs();
        self.uneasy = if most > NEAR { self.uneasy + seconds } else { 0.0 };
        if most > FAR || self.uneasy > PATIENCE {
            self.step = Some((first, self.turned[first], 0.0));
        }
    }

    /// A blow throws it off its balance. `way` is as its hull sees it.
    fn hit(&mut self, way: Vec3, power: f32) {
        self.reel = (self.reel + way.xz().normalize_or_zero() * (1.7 + 4.6 * power.min(1.0))).clamp_length_max(6.6);
        self.flash = self.flash.max(0.3 + 0.5 * power.min(1.0));
    }

    fn pose(&self, build: &Build) -> Pose {
        let x = Quat::from_rotation_x;
        // All of it is as if its legs were as long as usual, and grows with them in the end.
        let (bones, upright) = (build.bones.times(1.0 / build.bones.longer()), build.upright);
        let (run, low) = (self.pace, self.asleep * self.asleep * (3.0 - 2.0 * self.asleep));
        // Two steps make a stride, so the hull rises and sinks twice in it.
        let bob = (self.stride * 2.0).cos() * 0.28 * run;
        let bent = if upright { 0.22 + 0.25 * run + 0.9 * self.squat } else { 0.42 + 0.35 * run + 1.3 * self.squat };
        let down = bent + 1.0 * self.lean.length() + 1.75 * low;
        let high = (bones.hips - down + bob).max(2.2);
        let lean = Vec3::new(self.lean.x + self.tilts.x, 0.0, self.lean.y + self.tilts.y);
        let hips = Quat::from_rotation_y(self.hips);
        // Its weight goes over to the foot that is down. Standing there, it shifts from one to the other now and then.
        let stands = (1.0 - run).max(0.0) * (1.0 - low) * (1.0 - self.air);
        let over = hips * Vec3::X * 0.32 * self.stride.cos() * run + Vec3::X * 0.13 * (self.clock * 0.8).sin() * stands;
        let tipped = Quat::from_scaled_axis(Vec3::Y.cross(lean)) * Quat::from_euler(EulerRot::XZY, -self.tip.x, -self.tip.y, 0.0);
        let sway = Quat::from_rotation_z(self.stride.sin() * 0.06 * run) * Quat::from_rotation_y(self.stride.sin() * 0.07 * run);
        let back = if upright { 0.1 } else { 0.2 } * self.kick;
        // Who holds a gun bends with it, so that it stays in both hands.
        let bows = if upright { 0.65 } else { 0.3 };
        let hull = Transform {
            translation: Vec3::Y * high + lean * 1.9 + over,
            rotation: tipped * sway * x(bows * self.nod + back - 0.15 * run - 0.2 * low),
            scale: Vec3::ONE,
        };
        let mut feet = [(Vec3::ZERO, Quat::IDENTITY); 2];
        for (leg, (foot, side)) in feet.iter_mut().zip([-1.0_f32, 1.0]).enumerate() {
            let hips = hips * Quat::from_rotation_y(self.turned[leg]);
            let goes = self.step.filter(|step| step.0 == leg).map_or(0.0, |step| (step.2.min(1.0) * PI).sin() * 0.8);
            let phase = self.stride + if side > 0.0 { PI } else { 0.0 };
            // It goes back along the ground and forward above it. Standing, one is a little ahead.
            let ahead = -phase.sin() * 2.5 * run - side * 0.55 * (1.0 - run).max(0.0);
            let lift = phase.cos().max(0.0) * 1.6 * run;
            // The foot on the side that it falls to steps out to catch it.
            let step = if self.lean.x * side >= 0.0 { 1.0 } else { 0.55 };
            let caught = Vec3::new(self.catch.x, 0.0, self.catch.y) * step;
            let hop = (self.late * 0.55 * (1.6 * step - 0.6)).min(1.1);
            let wide = bones.hip + 0.3 - 0.2 * run + 0.35 * low;
            let ground = hips * Vec3::new(side * wide, 0.0, -ahead) + caught + Vec3::Y * (bones.ankle + lift.max(hop).max(goes));
            // What always flies trails its legs.
            let trail = if build.kind.flies() { 1.6 } else { 0.0 };
            let hangs = Vec3::new(side * 1.7, -3.7 + 0.25 * side + 0.3 * trail, 0.9 + 0.5 * side + trail);
            let hangs = hull.translation + tipped * hangs;
            let toes = hips * x(-0.3 * lift);
            *foot = (ground.lerp(hangs, self.air), toes.slerp(tipped * x(-0.5), self.air));
        }
        let gun = if upright {
            tipped * x(self.nod + 0.05 * self.kick - 0.42 * low)
        } else {
            // Folded back it is out of the way, and it comes forward to fire.
            hull.rotation * x(0.32 - 0.62 * self.trained + 0.3 * self.kick + 0.5 * low)
        };
        let slide = if upright { 0.6 } else { 0.35 } * self.kick;
        let knees = hips * Quat::from_rotation_y(0.5 * (self.turned[0] + self.turned[1]));
        Pose { hull, ankles: feet.map(|(at, _)| at), toes: feet.map(|(_, toes)| toes), knees: knees * Vec3::NEG_Z, gun, slide }
            .times(build.bones.longer())
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Gaits>()
        .add_systems(Startup, build)
        .add_systems(Update, (muster, pose).chain().in_set(Draw::Mech))
        .add_systems(
            Update,
            burn.in_set(Draw::Effects).after(art::flames).before(draw).before(mech_art::loose::tumble).run_if(art_shows),
        );
}

fn build(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    // Friends are in the colors of the full mechs they follow.
    let drawn = [&LIONFISH, &RABBLE].map(|paint| {
        KINDS.map(|kind| {
            let pieces = blocks::pieces(kind, paint).into_iter().map(|(slot, lit, plates)| {
                let mesh = meshes.add(plates.mesh());
                Drawn { slot, lit, shadow: None, mesh }
            });
            pieces.collect()
        })
    });
    let glow = [Team::Friend, Team::Foe].map(|team| {
        let lamp = crate::combat::side(team).hot * 1.4;
        let base_color = LinearRgba::rgb(lamp.x, lamp.y, lamp.z).into();
        materials.add(StandardMaterial { base_color, unlit: true, ..default() })
    });
    let metal = materials.add(StandardMaterial { perceptual_roughness: 0.52, metallic: 0.35, ..default() });
    commands.insert_resource(Kits { blocks: Kit { builds: KINDS.map(blocks::build), drawn }, metal, glow });
}

/// Takes the models over once they are loaded, and has them made ready to be drawn while an arena loads: for a battle
/// there later, or for a mission in which they come late.
pub fn dress(
    mut commands: Commands,
    mut workshop: Workshop,
    mut materials: ResMut<Assets<StandardMaterial>>,
    kits: Res<Kits>,
    known: Option<Res<Detailed>>,
) {
    if let Some(known) = known {
        rehearse(&mut commands, &known, &kits);
        return;
    }
    let models = workshop.light_mechs(&mut materials);
    let mut builds = KINDS.map(blocks::build);
    let all = KINDS.map(|kind| {
        let build = &mut builds[index(kind)];
        if let Some(shape) = flyers::shape(kind) {
            build.shape = Some(shape);
            return shape.pieces(&models, build);
        }
        if let Some(walker) = land::walker(kind) {
            return walker.pieces(&models, build);
        }
        let own = [(slot::HULL, false, "hull"), (slot::HULL, true, "eyes"), (slot::GUN, false, "fan")];
        let own = own.map(|(slot, lit, piece)| (slot, lit, format!("rocketeer_{piece}")));
        let legs = [(slot::THIGHS, "thigh"), (slot::SHINS, "shin"), (slot::FEET, "foot")];
        let legs = legs
            .into_iter()
            .flat_map(|(slot, piece)| [(slot, false, format!("{piece}_L")), (slot + 1, false, format!("{piece}_R"))]);
        drawn(&models, build, own.into_iter().chain(legs))
    });
    let drawn = [all.clone(), all];
    let detailed = Detailed { kit: Kit { builds, drawn }, models };
    rehearse(&mut commands, &detailed, &kits);
    commands.insert_resource(detailed);
}

/// What to draw for pieces of these names, as far as there are any, and has the build know what they are like.
fn drawn(models: &Models, build: &mut Build, named: impl IntoIterator<Item = (usize, bool, String)>) -> Vec<Drawn> {
    let pieces = named.into_iter().filter_map(|(slot, lit, name)| {
        let model = models.piece(&name)?;
        if !lit {
            build.boxes[slot] = Some(model.bounds);
            build.corners[slot].clone_from(&model.corners);
        }
        Some(Drawn { slot, lit, mesh: model.mesh.clone(), shadow: model.shadow.clone() })
    });
    pieces.collect()
}

/// Their armor is drawn like that of full mechs, so only what glows needs anything of its own.
fn rehearse(commands: &mut Commands, detailed: &Detailed, kits: &Kits) {
    if let Some(eyes) = detailed.kit.drawn[0][0].iter().find(|drawn| drawn.lit) {
        once(commands, eyes.mesh.clone(), kits.glow[0].clone());
    }
}

/// What there is to put together: how many, and which.
type Muster = (Style, Vec<(u8, TroopKind)>);

/// Puts as many together as the match has, and takes away those of the last one.
fn muster(
    mut commands: Commands,
    (sim, look): (Res<Sim>, Res<Look>),
    (kits, detailed): (Res<Kits>, Option<Res<Detailed>>),
    mut gaits: ResMut<Gaits>,
    old: Query<Entity, With<Piece>>,
    mut there: Local<Option<(crate::sim::Fight, Muster)>>,
) {
    // Not only once the art shows, for they have to be there while it is made ready.
    let detailed = detailed.filter(|_| look.wanted == Style::Art);
    let style = if detailed.is_some() { Style::Art } else { Style::Plain };
    let troops = sim.light().iter().map(|troop| (troop.side, troop.kind));
    let same = there
        .as_ref()
        .is_some_and(|(fight, (shown, all))| *fight == sim.fight() && *shown == style && all.iter().copied().eq(troops.clone()));
    if same {
        return;
    }
    *there = Some((sim.fight(), (style, troops.collect())));
    old.iter().for_each(|old| commands.entity(old).despawn());
    gaits.all.clear();
    let kit = detailed.as_ref().map_or(&kits.blocks, |detailed| &detailed.kit);
    for (of, troop) in sim.light().iter().enumerate() {
        // Not all in step.
        gaits.all.push(Gait { stride: of as f32 * 2.4, asleep: f32::from(u8::from(troop.sleeps())), ..default() });
        let side = usize::from(troop.side).min(1);
        for Drawn { slot, lit, mesh, shadow } in &kit.drawn[side][index(troop.kind)] {
            let piece = || (Piece { of, slot: *slot, lit: *lit }, Visibility::Hidden);
            let mesh = Mesh3d(mesh.clone());
            match &detailed {
                _ if *lit => _ = commands.spawn((piece(), mesh, MeshMaterial3d(kits.glow[side].clone()), NotShadowCaster)),
                None => _ = commands.spawn((piece(), mesh, MeshMaterial3d(kits.metal.clone()))),
                Some(detailed) => {
                    let paint = MeshMaterial3d(detailed.models.paints[side].clone());
                    commands.spawn((piece(), mesh, paint, MeshTag::new(0), NotShadowCaster));
                    if let Some(shadow) = shadow {
                        commands.spawn((piece(), detailed.models.cast(shadow.clone())));
                    }
                }
            }
        }
    }
}

/// The height of what lies right below a wreck or a piece of one. What only stands next to it doesn't count.
fn floor_below(sim: &Sim, at: Vec3) -> f32 {
    const REACH: f32 = 0.4;
    let boxes = sim.world.solids().map(|solid| (vec3(solid.min), vec3(solid.max)));
    let under = boxes.filter(|(min, max)| {
        let along = at.x > min.x - REACH && at.x < max.x + REACH;
        let across = at.z > min.z - REACH && at.z < max.z + REACH;
        max.y <= at.y + 1.0 && along && across
    });
    under.map(|(_, max)| max.y).fold(sim.world.arena.floor.to_num(), f32::max)
}

/// How far up the target of one is from its gun, in radians.
fn nod(sim: &Sim, troop: &Troop) -> f32 {
    const MOST: f32 = 0.55;
    if troop.kind == TroopKind::Rocketeer {
        return 0.0;
    }
    let Some(target) = troop.target else { return 0.0 };
    let way = vec3(sim.world.unit(target.into()).middle()) - vec3(troop.muzzle());
    way.y.atan2(way.xz().length().max(8.0)).clamp(-MOST, MOST)
}

/// Whose turn it is with everything that a fall touches.
#[derive(SystemParam)]
struct Ground<'w> {
    sim: Res<'w, Sim>,
    loose: Res<'w, Loose>,
    severed: Res<'w, Severed>,
}

fn pose(
    (time, look): (Res<Time>, Res<Look>),
    ground: Ground,
    shown: Res<Shown>,
    staged: Option<Res<menu::Menu>>,
    editor: Option<Res<crate::editor::Editor>>,
    (kits, detailed): (Res<Kits>, Option<Res<Detailed>>),
    mut happened: MessageReader<Happened>,
    mut gaits: ResMut<Gaits>,
    mut pieces: Query<(&Piece, &mut Transform, &mut Visibility, Option<&mut MeshTag>)>,
) {
    let (sim, seconds) = (&ground.sim, time.delta_secs());
    let first = sim.world.mechs.len();
    let Gaits { all: gaits, cues, known, .. } = &mut *gaits;
    cues.clear();
    let art = look.shown == Style::Art;
    let builds = detailed.filter(|_| look.wanted == Style::Art);
    let modelled = builds.is_some();
    let builds = builds.as_ref().map_or(&kits.blocks.builds, |detailed| &detailed.kit.builds);
    let whole = |of: usize| sim.light()[of].kind.armor(&sim.world.tuning).to_num::<f32>().max(1.0);
    let (mut dead, mut gone) = (Vec::new(), Vec::new());
    for Happened(event) in happened.read() {
        let Some(of) = event.mech.checked_sub(first).filter(|of| *of < gaits.len()) else { continue };
        let at = shown.0.get(event.mech).copied().unwrap_or_default();
        let from = |by: usize| {
            let way = at.position - shown.0.get(by).map_or(at.position, |by| by.position);
            // Whatever it does to itself comes from ahead.
            way.with_y(0.0).try_normalize().unwrap_or(Quat::from_rotation_y(at.body_yaw) * Vec3::Z)
        };
        let gait = &mut gaits[of];
        match event.kind {
            EventKind::Launched { .. } => {
                gait.kick = 1.0;
                // The larger the gun, the harder it throws whoever holds it.
                gait.reel.y += match sim.light()[of].kind {
                    TroopKind::Stoker => 2.0,
                    TroopKind::Lancer => 1.1,
                    TroopKind::Rocketeer => 0.6,
                    _ => 0.12,
                };
            }
            EventKind::Hit { damage, by, .. } | EventKind::Blasted { damage, by } => {
                let (way, power) = (from(by), damage.to_num::<f32>() / whole(of));
                gait.hit(Quat::from_rotation_y(-at.body_yaw) * way, power);
                if gait.blow.is_none_or(|blow| blow.power < power) {
                    gait.blow = Some(Blow { way, power });
                }
            }
            EventKind::Landed { speed } => gait.squat = (speed.to_num::<f32>() / 22.0).min(1.4),
            EventKind::Destroyed { by } => dead.push((of, by, from(by))),
            EventKind::WreckBurst { at, reach } if art => {
                gone.push(of);
                match &mut gait.fall {
                    Some(Fall::Wreck(wreck)) => wreck.bursts = true,
                    Some(Fall::Topple(topple)) => topple.goes_up(),
                    _ => {}
                }
                let (at, reach) = (vec3(at), reach.to_num::<f32>());
                cues.extend([Cue::Blast { at, size: reach / 3.4 }, Cue::Shards { at, velocity: Vec3::ZERO, count: 7 }]);
            }
            _ => {}
        }
    }
    let floor = |at: Vec3| floor_below(sim, at);
    let way_out = |at: Vec3| ground.loose.way_out(at);
    let around = Around { floor: &floor, way_out: &way_out, weightless: sim.in_space() };
    for (of, by, way) in dead {
        let (troop, gait, unit) = (&sim.light()[of], &mut gaits[of], first + of);
        // The plain look has them gone at once, and what a blade went through comes apart elsewhere (sever.rs).
        if !art || ground.severed.just_now(unit) || troop.alive() {
            continue;
        }
        let build = &builds[index(troop.kind)];
        // Nothing hit it, so somebody ran right through it.
        let ran = shown.0.get(by).map_or(Vec3::ZERO, |by| by.velocity) * 0.012;
        let blow = gait.blow.unwrap_or(Blow { way: way + ran, power: 3.0 });
        let at = shown.0[unit];
        let frame = Transform::from_translation(at.position).with_rotation(Quat::from_rotation_y(at.body_yaw));
        let mut dice = Dice(sim.world.tick.wrapping_mul(2_654_435_761) ^ (of as u32 * 7_919 + 1));
        if let Some(shape) = build.shape {
            let told = troop.is_falling();
            gait.fall = Some(if !told && blow.power > 1.6 && dice.unit() < 0.4 {
                Fall::Burst(Box::new(falls::Burst::whole(
                    &gait.stance_of(shape, frame),
                    build,
                    at.velocity + blow.way * 9.0,
                    &mut dice,
                    cues,
                )))
            } else {
                Fall::Wreck(Box::new(flyers::Wreck::new((shape, gait.flight), blow, frame, at.velocity, told, &mut dice, cues)))
            });
            continue;
        }
        // What it carries may be about to go up, or just has.
        let fuse = if troop.is_falling() { Some(f32::MAX) } else { gone.contains(&of).then_some(0.0) };
        let how = Hold { stands: troop.grounded, rockets: troop.kind == TroopKind::Rocketeer, fuse };
        let held = (frame, gait.pose(build), build);
        gait.fall = Some(Fall::new(blow, held, at.velocity, &how, &around, &mut dice, cues));
    }
    *known = cues.len();
    // Behind the menu and in the editor there is one mech and nobody else.
    let alone = staged.zip(editor).is_some_and(|(menu, editor)| menu::on_stage(menu, editor));
    let tuning = &sim.world.tuning;
    for (of, (troop, gait)) in sim.light().iter().zip(gaits.iter_mut()).enumerate() {
        gait.blow = None;
        let Some(at) = shown.0.get(first + of).filter(|_| !alone) else {
            gait.stance = None;
            continue;
        };
        let build = &builds[index(troop.kind)];
        gait.gun = [build.reach, build.apart];
        gait.engines.clear();
        gait.end = None;
        if !modelled && troop.is_falling() {
            // In the plain look it goes on as it is, over and over if it falls, until it bursts.
            let age = time.elapsed_secs();
            let turn = Quat::from_euler(EulerRot::YXZ, age * 5.0, age * 3.0, 0.4);
            let turn = if troop.kind == TroopKind::Skate { turn } else { Quat::IDENTITY };
            let frame = Transform::from_translation(at.position).with_rotation(Quat::from_rotation_y(at.body_yaw) * turn);
            gait.stance = Some(gait.pose(build).at(frame, build));
            continue;
        }
        if !troop.alive() {
            // After a fight is won nobody comes back, and what lies about stays.
            let left = sim.world.battle.as_ref().is_none_or(|battle| battle.winner.is_none());
            let left = left.then(|| f32::from(troop.down_ticks) / TICKS_PER_SECOND as f32);
            if left.is_some_and(|left| left < 0.05) {
                // Too small to see by now. Whoever isn't coming back doesn't have to be drawn.
                gait.fall = None;
            }
            let mut dice = Dice(sim.world.tick.wrapping_mul(7_919) ^ (of as u32 * 104_729 + 1));
            if let Some(Fall::Wreck(wreck)) = &mut gait.fall
                && troop.is_falling()
            {
                (wreck.at, wreck.velocity) = (at.position, at.velocity);
            }
            gait.stance = gait.fall.as_mut().map(|fall| fall.step(seconds, left, build, &around, &mut dice, cues));
            continue;
        }
        if gait.fall.take().is_some() || gait.stance.is_none() {
            // It comes back as good as new.
            *gait = Gait { stride: gait.stride, asleep: gait.asleep, gun: gait.gun, ..default() };
        }
        let doing = Doing {
            going: Quat::from_rotation_y(-at.body_yaw) * at.velocity,
            top: troop.top_speed(tuning, sim.world.is_flier(troop)).to_num(),
            grounded: troop.grounded,
            winding: troop.gun.windup > 0,
            nod: nod(sim, troop),
            in_space: sim.world.is_flier(troop),
            parked: troop.sleeps(),
            turned: gait.yaw.replace(at.body_yaw).map_or(0.0, |yaw| {
                let turned = (at.body_yaw - yaw + PI).rem_euclid(TAU) - PI;
                // It was put somewhere else.
                if turned.abs() > 0.5 { 0.0 } else { turned }
            }),
            longer: build.bones.longer(),
        };
        gait.step(&doing, seconds);
        let frame = Transform::from_translation(at.position).with_rotation(Quat::from_rotation_y(at.body_yaw));
        if let Some(shape) = build.shape {
            let doing = Doing { nod: aims_up(sim, troop, shape.gun_height()), ..doing };
            let air = gait.airborne(troop.dives());
            gait.flight.step(shape, &doing, &air, seconds);
            let stance = gait.flight.at(shape, frame, &air);
            gait.end = Some(shape.gun_end(&stance));
            gait.engines.extend(shape.engines(&stance).map(|(at, way)| (at, way, gait.flight.push)));
            gait.stance = Some(stance);
            continue;
        }
        gait.stance = Some(gait.pose(build).at(frame, build));
    }
    for (piece, mut transform, mut visibility, look) in &mut pieces {
        let Some((gait, troop)) = gaits.get(piece.of).zip(sim.light().get(piece.of)) else { continue };
        // A gun only glows as a warning.
        let glows =
            if piece.slot == slot::GUN { troop.gun.windup > 0 || gait.kick > 0.4 } else { gait.sees(time.elapsed_secs()) };
        let stance = gait.stance.filter(|_| !piece.lit || troop.alive() && glows);
        visibility.set_if_neq(if stance.is_some() { Visibility::Visible } else { Visibility::Hidden });
        let Some(stance) = stance else { continue };
        *transform = stance.0[piece.slot];
        if let Some(mut look) = look {
            let harm = 1.0 - troop.armor.to_num::<f32>() / whole(piece.of);
            let now = if troop.alive() { tag(harm * 0.8, gait.flash) } else { tag(falls::CHARRED, 0.0) };
            look.set_if_neq(now);
        }
    }
}

/// The same for one that flies, which may be anywhere over it and turns its arms. Its gun is this high.
fn aims_up(sim: &Sim, troop: &Troop, high: f32) -> f32 {
    let Some(target) = troop.target else { return 0.0 };
    let way = vec3(sim.world.unit(target.into()).middle()) - vec3(troop.position) - Vec3::Y * high;
    way.y.atan2(way.xz().length().max(4.0))
}

impl Gait {
    fn airborne(&self, dives: bool) -> flyers::Airborne {
        flyers::Airborne { dives, kick: self.kick, hit: self.lean }
    }

    fn stance_of(&self, shape: &flyers::Shape, frame: Transform) -> Stance {
        self.flight.at(shape, frame, &self.airborne(false))
    }

    /// Whether its eyes are lit. They flicker as they come on.
    fn sees(&self, now: f32) -> bool {
        self.asleep < 0.25 || self.asleep < 0.6 && (now * 27.0).sin() > 0.35
    }
}

/// Fire, smoke and scrap of those that go down.
fn burn(
    time: Res<Time>,
    mut gaits: ResMut<Gaits>,
    mut fx: ResMut<Fx>,
    mut loose: ResMut<Loose>,
    mut combat: ResMut<Combat>,
    mut dice: Local<Option<Dice>>,
) {
    let dice = dice.get_or_insert(Dice(77));
    let Gaits { cues, heard, known, .. } = &mut *gaits;
    heard.clear();
    for (index, cue) in cues.drain(..).enumerate() {
        let known = index < *known;
        let now = fx.now;
        let puff = Puff {
            kind: Kind::Smoke,
            born: now,
            life: 1.0,
            at: Vec3::ZERO,
            velocity: Vec3::ZERO,
            drag: 1.2,
            size: Vec2::ONE,
            color: Vec3::splat(0.07),
            hide: 0.6,
            seed: dice.unit(),
            weight: 0.0,
        };
        match cue {
            Cue::Blast { at, size } => {
                fx.explosion(at, size, dice);
                if size > 5.0 {
                    combat.flash(at, Vec3::new(1.0, 0.62, 0.32), 1.6e7 * size, 0.35);
                }
                if !known {
                    heard.push((at, size / 9.0, true));
                }
            }
            Cue::Shards { at, velocity, count } => {
                for _ in 0..count {
                    let away = (dice.ball() + Vec3::Y * 0.5) * dice.range(12.0, 34.0) + velocity;
                    loose.throw(Thing::Shard, at + dice.ball() * 2.5, away, dice.range(0.6, 1.5), true, now);
                }
            }
            Cue::Smoke { at, velocity, size } => fx.puff(Puff {
                at: at + dice.ball() * 0.4,
                velocity: velocity + dice.ball() * 1.5,
                life: dice.range(0.9, 1.7),
                size: Vec2::new(size * 0.5, size * dice.range(1.3, 1.9)),
                ..puff
            }),
            Cue::Fire { at, size } => fx.puff(Puff {
                kind: Kind::Fire,
                at: at + dice.ball() * 0.9,
                velocity: Vec3::Y * dice.range(3.0, 7.0),
                life: dice.range(0.3, 0.55),
                size: Vec2::new(size * 0.6, size * 1.2),
                color: Vec3::ONE,
                hide: 0.9,
                ..puff
            }),
            Cue::Jet { at, along } => {
                fx.flame(at, along, 1.15, 1.5, 0.4, time.elapsed_secs(), Burns::default());
                fx.glow(at, 7.0, Vec3::new(3.2, 1.5, 0.5));
            }
            Cue::Thud { at, hard } => {
                for step in 0..7 {
                    let round = Quat::from_rotation_y(step as f32 / 7.0 * TAU + dice.unit()) * Vec3::X;
                    fx.puff(Puff {
                        at: at + round * 1.5 + Vec3::Y * 0.6,
                        velocity: round * dice.range(9.0, 20.0) * (0.5 + hard) + Vec3::Y * 1.5,
                        drag: 2.6,
                        life: dice.range(0.7, 1.2),
                        size: Vec2::new(1.2, dice.range(3.0, 4.6)),
                        color: Vec3::splat(0.3),
                        hide: 0.3 * (0.6 + hard),
                        seed: dice.unit(),
                        ..puff
                    });
                }
                heard.push((at, hard, false));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mech_sim::{Arena, Loadout, Tuning, World};

    /// Where the simulation has the end of the gun of one that faces -z, from between its feet.
    pub fn fires(kind: TroopKind) -> Vec3 {
        let mut world = World::for_battle(Arena::flat(500), Tuning::default(), [&[Loadout::default()], &[]], 1);
        world.enlist(0, kind);
        let troop = &world.battle.as_ref().expect("a battle").troops[0];
        let from = vec3(troop.muzzle()) - vec3(troop.position);
        Quat::from_rotation_y(-f32::from(troop.yaw) / 65_536.0 * TAU) * from
    }

    fn walking(going: Vec3) -> Doing {
        let (winding, in_space, parked) = (false, false, false);
        Doing { going, top: 34.0, grounded: true, winding, nod: 0.0, in_space, parked, turned: 0.0, longer: 1.0 }
    }

    fn soles(stance: &Stance, build: &Build) -> [f32; 2] {
        [0, 1].map(|leg| stance.0[slot::FEET + leg].transform_point(Vec3::NEG_Y * build.bones.ankle).y)
    }

    #[test]
    fn its_feet_stay_on_the_ground_as_it_walks_stands_and_fires() {
        for kind in KINDS {
            let (mut gait, build) = (Gait::default(), blocks::build(kind));
            for tick in 0..400 {
                let going = if tick < 200 { Vec3::new(8.0, 0.0, -30.0) } else { Vec3::ZERO };
                gait.step(&Doing { winding: tick > 300, ..walking(going) }, 1.0 / 60.0);
                let feet = soles(&gait.pose(&build).at(Transform::from_rotation(Quat::from_rotation_y(0.7)), &build), &build);
                assert!(feet[0].min(feet[1]).abs() < 0.35, "{feet:?} at {tick}");
                assert!(feet[0].max(feet[1]) < 2.2, "{feet:?} at {tick}");
            }
        }
    }

    #[test]
    fn a_hit_throws_it_back_and_it_catches_itself() {
        let build = blocks::build(TroopKind::Lancer);
        let farthest = |power: f32| {
            let mut gait = Gait::default();
            gait.hit(Vec3::Z, power);
            let mut most = 0.0_f32;
            for tick in 0..120 {
                gait.step(&walking(Vec3::ZERO), 1.0 / 60.0);
                let stance = gait.pose(&build).at(Transform::default(), &build);
                let feet = soles(&stance, &build);
                assert!(feet[0].min(feet[1]).abs() < 0.6 && feet[0].max(feet[1]) < 2.0, "{feet:?} at {tick}");
                most = most.max(stance.0[slot::HULL].translation.z);
            }
            assert!(gait.lean.length() < 0.03, "it still leans by {} two seconds later", gait.lean);
            most
        };
        let (light, heavy) = (farthest(0.3), farthest(0.95));
        assert!(light > 0.35 && heavy > light * 1.4 && heavy < 2.3, "{light} and {heavy} m");
    }

    #[test]
    fn standing_it_takes_steps_to_turn_and_no_foot_slides() {
        let build = blocks::build(TroopKind::Lancer);
        let (mut gait, mut was, mut steps, mut yaw) = (Gait::default(), None::<[Vec3; 2]>, 0, 0.0_f32);
        for tick in 0..240 {
            let turned = if tick < 90 { 1.6 / 60.0 } else { 0.0 };
            yaw += turned;
            gait.step(&Doing { turned, ..walking(Vec3::ZERO) }, 1.0 / 60.0);
            let stance = gait.pose(&build).at(Transform::from_rotation(Quat::from_rotation_y(yaw)), &build);
            let feet = [0, 1].map(|leg| stance.0[slot::FEET + leg].translation);
            let goes = gait.step.map(|step| step.0);
            steps += usize::from(gait.step.is_some_and(|step| step.2 == 0.0));
            for leg in [0, 1] {
                let slid = was.map_or(0.0, |was| was[leg].distance(feet[leg]));
                assert!(goes == Some(leg) || slid < 0.02 || gait.turned[leg].abs() < 0.01, "{leg} slid {slid} m at {tick}");
            }
            was = Some(feet);
        }
        assert!(steps >= 4 && gait.turned.iter().all(|foot| foot.abs() < 0.13), "{steps} steps, {:?}", gait.turned);
    }

    #[test]
    fn whoever_is_parked_gets_up_in_time() {
        let (mut gait, build) = (Gait { asleep: 1.0, ..default() }, blocks::build(TroopKind::Lancer));
        let height = |gait: &Gait| gait.pose(&build).hull.translation.y;
        let low = height(&gait);
        (0..100).for_each(|_| gait.step(&walking(Vec3::ZERO), 1.0 / 60.0));
        assert!(height(&gait) > low + 1.4, "{low} and {} m", height(&gait));
        assert!(gait.sees(0.0));
    }
}
