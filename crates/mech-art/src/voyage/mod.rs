//! The flight to a fight: mechs on their afterburners in open space, with what they fly to growing ahead of them.
//! It is shown while a place is loaded, so it needs nothing of that place, and it lasts as long as that takes.
//!
//! All of it is on a layer of its own and seen by a camera of its own, because the place is already being put up and
//! drawn at the same time. Nobody is really going anywhere: the mechs stay where they are, and the rest goes by.

mod works;

use bevy::{
    camera::visibility::{NoFrustumCulling, RenderLayers},
    light::{CascadeShadowConfigBuilder, NotShadowCaster, NotShadowReceiver},
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};
use std::f32::consts::PI;

pub use works::Thing;

use crate::{
    fx::{self, Burns, Dice, Fx, FxMaterial},
    mech::{Drive, Mech},
    models::Workshop,
    moves::{STEP, Spray},
    places::Place,
    shadows::Caster,
    sky::SkyImages,
};

/// What only the flight's camera sees.
const LAYER: usize = 10;
/// What only the flight's sun sees, as in shadows.rs.
const SHADE: usize = 11;

/// Where the mech ahead flies. Not at zero, because smoke stays above that.
const HERE: Vec3 = Vec3::new(0.0, 1_000.0, 0.0);
/// The middle of a mech, over its feet.
const MIDDLE: Vec3 = Vec3::new(0.0, 9.0, 0.0);
/// How long it takes a mech to come from behind the eye to where it stays.
const COMES: f32 = 1.05;
/// The flight ends no sooner than this after the mechs came, however soon the place is ready.
const LEAST: f32 = 2.9;
/// From the moment the place is ready and the flight has been seen, until it is there.
pub const DIVE: f32 = 1.7;
/// Where the other two fly.
const BESIDE: [Vec3; 3] = [Vec3::ZERO, Vec3::new(-31.0, -7.0, 17.0), Vec3::new(37.0, 8.0, 30.0)];

/// Which kind of world it is, as voyage.wesl numbers them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Kind {
    #[default]
    None = 0,
    Land = 1,
    Sea = 2,
    Green = 3,
    Giant = 4,
    Ice = 5,
    Star = 6,
    Hole = 7,
}

/// A world, and how it looks from the way there.
#[derive(Clone, Copy, Debug, Default)]
struct World {
    kind: Kind,
    /// Toward its middle.
    toward: Vec3,
    /// The sine of half its width: at the start, on the way, and at the end.
    wide: [f32; 3],
    turned: f32,
    air: Vec3,
    rings: bool,
}

/// How the way ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// Right in front of it, in space.
    Near,
    /// Down through the air, which burns.
    Falls,
}

/// Everything on the way to one place.
#[derive(Clone, Copy, Debug)]
pub struct Goal {
    sun: Vec3,
    first: World,
    second: World,
    /// What is flown to if that isn't the world itself, how it is turned, and how far off it is at the start, on the
    /// way and at the end, in meters.
    thing: Option<(Thing, Quat, [f32; 3])>,
    toward: Vec3,
    pub end: End,
}

const BLUE: Vec3 = Vec3::new(0.2, 0.46, 0.98);

impl Goal {
    pub fn of(place: Place) -> Self {
        let ahead = Vec3::new(0.1, 0.13, -1.0).normalize();
        let sun = Vec3::new(0.78, 0.42, 0.3).normalize();
        // Low on the left, and large. It hardly grows, because what is flown to is much nearer.
        let below = |kind, turned, air, wide: f32| World {
            kind,
            toward: Vec3::new(-0.62, -0.5, -1.0).normalize(),
            wide: [wide * 0.96, wide, wide * 1.05],
            turned,
            air,
            rings: false,
        };
        let down = |kind, turned, air| World { kind, toward: ahead, wide: [0.17, 0.4, 0.985], turned, air, rings: false };
        let none = World::default();
        let near = |first, thing, turn, far| Self {
            sun,
            first,
            second: none,
            thing: Some((thing, turn, far)),
            toward: ahead,
            end: End::Near,
        };
        // The half that is seen has to lie in the light.
        let high = Vec3::new(0.52, 0.5, 0.72).normalize();
        let falls = |first, second| Self { sun: high, first, second, thing: None, toward: ahead, end: End::Falls };
        let turn = |x: f32, y: f32, z: f32| Quat::from_euler(EulerRot::YXZ, y, x, z);
        let icy = Vec3::new(0.42, 0.62, 0.85);
        match place {
            Place::Colony => {
                near(below(Kind::Land, 0.62, BLUE, 0.5), Thing::Wheel, turn(0.42, 0.55, 0.0), [38_000.0, 13_500.0, 2_600.0])
            }
            Place::Drum => {
                near(below(Kind::Land, 0.2, BLUE, 0.5), Thing::Drum, turn(0.22, 0.62, 0.0), [36_000.0, 12_500.0, 3_900.0])
            }
            Place::Bulkhead => {
                near(below(Kind::Land, 0.86, BLUE, 0.42), Thing::Drum, turn(-0.2, -0.5, 0.0), [34_000.0, 11_500.0, 3_900.0])
            }
            Place::Refinery => {
                let giant = World {
                    toward: Vec3::new(0.12, -0.66, -1.0).normalize(),
                    wide: [0.6, 0.68, 0.8],
                    ..below(Kind::Giant, 0.1, Vec3::new(0.75, 0.6, 0.5), 0.6)
                };
                near(giant, Thing::Rig, turn(0.12, 0.5, 0.0), [19_000.0, 6_200.0, 900.0])
            }
            Place::Forge => {
                let star = World {
                    toward: Vec3::new(-0.35, 0.1, -1.0).normalize(),
                    wide: [0.4, 0.5, 0.62],
                    ..below(Kind::Star, 0.3, Vec3::ONE, 0.5)
                };
                let goal = near(star, Thing::Foundry, turn(0.25, 0.45, 0.2), [24_000.0, 7_600.0, 1_300.0]);
                Self { sun: Vec3::new(-0.5, 0.35, 0.45).normalize(), ..goal }
            }
            Place::Tether | Place::Moorings => {
                let sea = World {
                    toward: Vec3::new(-0.2, -0.85, -1.0).normalize(),
                    wide: [0.66, 0.72, 0.8],
                    ..below(Kind::Sea, 0.4, Vec3::new(0.2, 0.55, 0.85), 0.6)
                };
                near(sea, Thing::Anchor, turn(0.14, 0.3, 0.06), [22_000.0, 7_000.0, 1_100.0])
            }
            Place::Drift => near(
                below(Kind::Green, 0.35, Vec3::new(0.16, 0.62, 0.55), 0.6),
                Thing::Wrecks,
                turn(0.0, 0.3, 0.0),
                [21_000.0, 8_000.0, 1_500.0],
            ),
            Place::Umbra => near(
                below(Kind::Green, 0.05, Vec3::new(0.16, 0.62, 0.55), 0.6),
                Thing::Wrecks,
                turn(0.0, -0.4, 0.0),
                [21_000.0, 8_000.0, 1_500.0],
            ),
            Place::Headlong => near(none, Thing::Liner, turn(0.2, -0.34, 0.0), [26_000.0, 7_600.0, 2_700.0]),
            Place::Candlemas => near(
                below(Kind::Giant, 0.6, Vec3::new(0.75, 0.6, 0.5), 0.36),
                Thing::Pyre,
                turn(0.26, 0.5, 0.0),
                [24_000.0, 7_200.0, 2_600.0],
            ),
            Place::Gravamen => {
                near(below(Kind::Land, 0.45, BLUE, 0.62), Thing::Fortress, turn(0.2, -0.45, 0.0), [26_000.0, 8_400.0, 2_300.0])
            }
            Place::Halyard => {
                near(below(Kind::Land, 0.72, BLUE, 0.56), Thing::Halyard, turn(0.24, 0.5, 0.0), [30_000.0, 10_500.0, 3_300.0])
            }
            // Somebody is in front of the last of it, too small to see from there.
            Place::Karman => {
                near(below(Kind::Land, 0.88, BLUE, 0.7), Thing::Wrecks, turn(0.12, -0.5, 0.2), [24_000.0, 8_200.0, 1_600.0])
            }
            Place::Glacier => {
                let giant = World {
                    toward: Vec3::new(-0.62, 0.2, -1.0).normalize(),
                    wide: [0.1, 0.1, 0.1],
                    rings: true,
                    ..below(Kind::Giant, 0.2, Vec3::new(0.6, 0.6, 0.62), 0.2)
                };
                falls(down(Kind::Ice, 0.15, icy), giant)
            }
            Place::Shipfall => falls(down(Kind::Ice, 0.55, icy), none),
            Place::FrozenSea => {
                let hole = World {
                    toward: Vec3::new(-0.5, 0.2, -1.0).normalize(),
                    wide: [0.06, 0.062, 0.066],
                    ..below(Kind::Hole, 0.0, Vec3::ONE, 0.1)
                };
                let world = World { toward: Vec3::new(0.2, -0.14, -1.0).normalize(), ..down(Kind::Ice, 0.8, icy) };
                Self { toward: world.toward, sun: Vec3::new(-0.6, 0.62, 0.3).normalize(), ..falls(world, hole) }
            }
            Place::Cape => falls(down(Kind::Land, 0.3, BLUE), none),
            Place::Spaceport => falls(down(Kind::Land, 0.78, BLUE), none),
            Place::Cantonment => {
                Self { end: End::Near, ..falls(World { wide: [0.5, 0.62, 0.8], ..down(Kind::Land, 0.4, BLUE) }, none) }
            }
            Place::Outskirts => falls(down(Kind::Land, 0.0, BLUE), none),
        }
    }

    /// What there is to see at the very end, for whatever covers the picture then.
    pub fn bright(&self) -> Color {
        match (self.end, self.first.kind) {
            (End::Falls, Kind::Ice) => Color::linear_rgb(0.78, 0.88, 0.96),
            (End::Falls, _) => Color::linear_rgb(0.93, 0.92, 0.9),
            (End::Near, Kind::Star) => Color::linear_rgb(1.0, 0.7, 0.42),
            (End::Near, _) => Color::linear_rgb(0.9, 0.95, 1.0),
        }
    }
}

/// Matches `World` in voyage.wesl.
#[derive(ShaderType, Debug, Clone, Default)]
struct Drawn {
    toward: Vec4,
    kind: Vec4,
    air: Vec4,
}

/// Matches `Voyage` in voyage.wesl.
#[derive(ShaderType, Debug, Clone, Default)]
pub struct Skies {
    sun: Vec4,
    first: Drawn,
    second: Drawn,
}

/// The sky, with the worlds in it.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct VoyageMaterial {
    #[uniform(0)]
    pub skies: Skies,
    #[texture(1, dimension = "cube")]
    #[sampler(2)]
    stars: Handle<Image>,
    #[texture(3)]
    land: Handle<Image>,
    #[texture(5)]
    clouds: Handle<Image>,
    #[texture(6)]
    #[sampler(4)]
    bands: Handle<Image>,
    #[texture(7)]
    cracks: Handle<Image>,
    #[texture(8)]
    rings: Handle<Image>,
}

impl Material for VoyageMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://mech_art/shaders/voyage.wesl".into()
    }
    /// Drawn after everything solid, so that what is hidden is never worked out.
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
    /// And before all else that can be seen through.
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

fn smooth(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// One of the mechs on the way.
struct Rider {
    /// Seconds since it was there to be seen.
    seen: f32,
    spray: Spray,
    off: Vec3,
    owed: f32,
}

/// The flight itself. Whoever shows it says how much time goes by and whether the place is ready, and asks where
/// everything is.
#[derive(Resource)]
pub struct Voyage {
    pub goal: Goal,
    time: f32,
    /// Since the first of the mechs came.
    flown: Option<f32>,
    dive: Option<f32>,
    /// Where the eye is round the mech, 0 behind it, and how fast it goes round.
    yaw: Vec2,
    fx: Fx,
    riders: Vec<Rider>,
    dice: Dice,
}

impl Voyage {
    pub fn new(goal: Goal) -> Self {
        let mut fx = Fx::default();
        (fx.weightless, fx.bottomless) = (true, true);
        Self { goal, time: 0.0, flown: None, dive: None, yaw: Vec2::new(0.34, 0.0), fx, riders: Vec::new(), dice: Dice(5) }
    }

    /// Another mech comes along. The first one is the one looked at.
    pub fn joins(&mut self, burns: Burns) {
        let index = self.riders.len();
        let mut spray = Spray::new(77 + index as u32);
        (spray.burns, spray.floor) = (burns, -1.0e6);
        self.riders.push(Rider { seen: index as f32 * -0.16, spray, off: BESIDE[index % 3], owed: 0.0 });
        self.flown.get_or_insert(0.0);
    }

    /// Time goes by. Once the place is ready it goes down there, as soon as the flight was long enough to be seen.
    pub fn go_on(&mut self, seconds: f32, ready: bool) {
        self.time += seconds;
        self.fx.now = self.time;
        if let Some(flown) = &mut self.flown {
            *flown += seconds;
        }
        match &mut self.dive {
            Some(dive) => *dive += seconds,
            None if ready && self.flown.is_some_and(|flown| flown > LEAST) => self.dive = Some(0.0),
            None => {}
        }
        // The eye is drawn to where it should be, so that it never jumps, whenever the end comes.
        let wanted = self.wanted_yaw();
        let steps = (seconds / STEP).ceil().max(1.0);
        for _ in 0..steps as u32 {
            let quick = if self.dive.is_some() { 3.2 } else { 2.4 };
            let push = (wanted - self.yaw.x) * quick * quick - self.yaw.y * 2.0 * quick;
            self.yaw.y += push * seconds / steps;
            self.yaw.x += self.yaw.y * seconds / steps;
        }
    }

    fn wanted_yaw(&self) -> f32 {
        let flown = self.flown.unwrap_or_default();
        if self.dive.is_some() || flown < COMES * 0.7 {
            return if self.dive.is_some() { 0.12 } else { 0.34 };
        }
        // Forward along its side, a look at its face, and back. If it takes longer, again and again, but slower.
        let first = flown - COMES * 0.7;
        if first < 1.35 { 2.0 } else { 1.2 + (0.45 * (first - 1.35) + PI).cos() * 0.8 }
    }

    /// From 0 to 1, once it goes down.
    fn down(&self) -> f32 {
        self.dive.map_or(0.0, |dive| (dive / DIVE).min(1.0))
    }

    /// Seconds until it is there, once that is known.
    pub fn left(&self) -> Option<f32> {
        self.dive.map(|dive| DIVE - dive)
    }

    /// Whether it is there.
    pub fn is_over(&self) -> bool {
        self.dive.is_some_and(|dive| dive >= DIVE)
    }

    /// How much of the picture the brightness at the end covers.
    pub fn covered(&self) -> f32 {
        smooth(0.78, 1.0, self.down()).powf(1.6)
    }

    /// Between what it is at the start, on the way and at the end. The way there may last, so it never quite stops
    /// coming closer.
    fn between(&self, [start, way, end]: [f32; 3], grows: bool) -> f32 {
        let near = 1.0 - (-self.time / 1.5).exp();
        let creep = 1.0 - 1.0 / (1.0 + self.time * 0.018);
        let now = start + (way - start) * near;
        let now = now + (end - now) * creep * 0.35;
        let down = self.down();
        // What comes closer at the same pace grows faster and faster.
        if grows {
            now + (end - now) * down.powf(3.0)
        } else {
            now + (end - now) * (1.0 - (1.0 - down).powf(1.7)) * down.powf(0.7)
        }
    }

    /// One frame of a mech: where it is, what its engines do, and what comes out of them.
    pub fn ride(&mut self, index: usize, mech: &mut Mech, seconds: f32) {
        let (time, down) = (self.time, self.down());
        let Some(rider) = self.riders.get_mut(index) else { return };
        let before = rider.seen;
        rider.seen += seconds;
        let (seen, phase) = (rider.seen, index as f32 * 2.1);
        // In from behind the eye, fast, and then hardly moving.
        let comes = (1.0 - seen.max(0.0) / COMES).max(0.0);
        let mut at = rider.off + Vec3::new(5.0, 5.0, 330.0) * comes * comes * comes;
        if seen < 0.0 {
            at.z += 400.0;
        }
        let sway =
            Vec3::new((time * 0.9 + phase).sin() * 1.1, (time * 1.3 + phase * 1.7).sin() * 0.8, (time * 0.7 + phase).cos() * 1.4);
        at += sway;
        // At the end all of them draw away from the eye, one after another.
        at.z -= 46.0 * down.powf(2.2);
        // Never more than the engines can hold, or loose fire would hide it from behind.
        let burn = 0.86 + 0.14 * comes.max(smooth(0.0, 0.25, down));
        let bank = (time * 0.9 + phase).cos() * 0.07 + comes * 0.5 * if index == 2 { -1.0 } else { 1.0 };
        mech.turn = Quat::from_rotation_y(-self.goal.toward.x * 0.6) * Quat::from_rotation_x(-0.2) * Quat::from_rotation_z(bank);
        mech.at = HERE + at + MIDDLE - mech.turn * MIDDLE;
        mech.grounded = false;
        mech.weightless = true;
        mech.going = Vec3::NEG_Z * 85.0;
        mech.drive = Drive {
            launch: 1.0,
            boost: 0.25,
            thrust: burn,
            petals: 0.75,
            vanes: 0.8,
            heat: 0.75 + 0.25 * down,
            white: 0.15,
            shake: 0.1 + 0.25 * comes + 0.35 * down,
            exhaust: Some(Vec3::Z),
            ..default()
        };
        let parts = (seconds / STEP).ceil().max(1.0);
        for _ in 0..parts as u32 {
            mech.step(seconds / parts);
        }
        rider.spray.now = time;
        if before < 0.12 && seen >= 0.12 {
            rider.spray.blast(mech, &mut self.fx, Vec3::Z, 0.8);
        }
        rider.owed = (rider.owed + seconds).min(0.1);
        while rider.owed >= STEP {
            rider.owed -= STEP;
            rider.spray.wake(mech, &mut self.fx);
            let fire = if self.goal.end == End::Falls { 0.07 * smooth(0.55, 0.95, down) } else { 0.0 };
            if fire > 0.0 {
                rider.spray.singe(mech, &mut self.fx, Vec3::Z, fire);
            }
        }
        rider.spray.engines(mech, &mut self.fx);
    }

    /// Where the eye is, and how wide it sees, in radians.
    pub fn view(&self) -> (Transform, f32) {
        let (down, yaw) = (self.down(), self.yaw.x);
        let flown = self.flown.unwrap_or_default();
        // Closest as it looks the mech in the face.
        let front = smooth(0.9, 2.2, yaw);
        let far = 37.0 - 9.0 * front;
        let high = 10.0 - 13.0 * front;
        let middle = HERE + MIDDLE;
        let eye = middle + Vec3::new(yaw.sin() * far, high, yaw.cos() * far);
        // Behind it, look past it to where it goes. In front of it, look at it.
        let past = middle + self.goal.toward * 45.0;
        let at = past.lerp(middle + Vec3::new(0.0, 0.5, 2.0), smooth(-0.2, 1.4, yaw));
        let mut place = Transform::from_translation(eye).looking_at(at, Vec3::Y);
        let shake = 0.0016 + 0.006 * down * down + 0.012 * (1.0 - (flown / 0.7 - 1.0).abs()).max(0.0);
        let t = self.time;
        let jolt = Vec3::new((t * 31.0).sin() + (t * 47.0).sin(), (t * 37.0).sin() + (t * 53.0).cos(), (t * 23.0).sin()) * shake;
        place.rotation *= Quat::from_euler(EulerRot::YXZ, jolt.x, jolt.y, jolt.z + 0.05 * (yaw - 0.34) - 0.1 * down);
        (place, (50.0 + 24.0 * down * down).to_radians())
    }

    /// Where what it flies to is, as seen from there, and how it is turned.
    pub fn thing(&self) -> Option<Transform> {
        let (thing, turn, far) = self.goal.thing?;
        let far = self.between(far, false);
        let round = if thing == Thing::Wheel { Quat::from_rotation_z(self.time * 0.05) } else { Quat::IDENTITY };
        Some(Transform::from_translation(self.view().0.translation + self.goal.toward * far).with_rotation(turn * round))
    }

    /// The worlds as they look now.
    pub fn skies(&self) -> Skies {
        let drawn = |world: &World| Drawn {
            toward: world.toward.extend(if world.kind == Kind::None { 0.0 } else { self.between(world.wide, true) }),
            kind: Vec4::new(
                world.kind as u32 as f32,
                world.turned + self.time * 0.0006,
                if matches!(world.kind, Kind::Ice | Kind::Giant) { 0.55 } else { 1.0 },
                if world.rings { 1.0 } else { 0.0 },
            ),
            air: world.air.extend(1.0),
        };
        // Where a star or a hole gives the light there is no sun besides.
        let own = [self.goal.first.kind, self.goal.second.kind].iter().any(|kind| matches!(kind, Kind::Star | Kind::Hole));
        Skies {
            sun: self.goal.sun.extend(if own { 0.0 } else { 0.011 }),
            first: drawn(&self.goal.first),
            second: drawn(&self.goal.second),
        }
    }

    /// All flames and sparks of this frame, as one mesh, with the dust that flies by.
    pub fn flames(&mut self, camera: &Transform, lens: &Projection, seconds: f32) -> Mesh {
        const MOTES: u32 = 120;
        const LONG: f32 = 900.0;
        let down = self.down();
        let gone = self.time * 620.0 + down * down * 900.0;
        let mut dice = Dice(self.dice.0);
        for _ in 0..MOTES {
            let (turn, off) = (dice.range(0.0, PI * 2.0), 16.0 + 190.0 * dice.unit().sqrt());
            let z = (dice.unit() * LONG + gone * dice.range(0.8, 1.3)) % LONG - LONG * 0.72;
            let at = HERE + MIDDLE + Vec3::new(turn.cos() * off, turn.sin() * off, z);
            let long = 9.0 + 34.0 * down;
            // They come out of the dark and go by, and none of them is so near that it would blind.
            let shows = smooth(0.0, 260.0, z + LONG * 0.72) * smooth(8.0, 30.0, at.distance(camera.translation));
            let light = Vec3::new(0.62, 0.74, 1.0) * dice.range(0.25, 1.0) * shows * (0.8 + 1.6 * down);
            self.fx.streak(at - Vec3::Z * long, at, 0.045 + off * 0.0004, light);
        }
        self.fx.seen_from(camera, lens, seconds)
    }

    /// Where the light of the engines comes from, and how strong it is.
    pub fn shine(&self, mech: &Mech) -> (Vec3, f32) {
        let [(a, way, _), (b, ..)] = mech.exhausts();
        ((a + b) / 2.0 + way * 2.5, 2.6e7 * mech.drive.thrust.powi(2) * (0.96 + 0.04 * (self.time * 70.0).sin()))
    }
}

/// Everything of the flight is under this.
#[derive(Component)]
pub struct Aboard;

/// What the flight moves.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Piece {
    Sky,
    Thing,
    Flames,
    EngineLight,
}

/// Puts up everything but the mechs and the camera. It takes nothing but pictures that every place needs.
pub fn raise(
    commands: &mut Commands,
    goal: &Goal,
    workshop: &mut Workshop,
    sky: &SkyImages,
    skies: &mut Assets<VoyageMaterial>,
    (effects, images): (&mut Assets<FxMaterial>, &mut Assets<Image>),
) -> Entity {
    let root = commands.spawn((Aboard, Transform::default(), Visibility::default())).id();
    let textures = &workshop.models.textures;
    let paint = skies.add(VoyageMaterial {
        skies: default(),
        stars: sky.stars(),
        land: sky.globe(),
        clouds: sky.clouds(),
        bands: textures.giant.clone(),
        cracks: textures.ice[0].clone(),
        rings: textures.rings.clone(),
    });
    // Within the camera's reach. It is seen from inside.
    let ball = workshop.meshes.add(Sphere::new(1.0).mesh().ico(4).expect("few enough triangles"));
    let far = |mesh: Handle<Mesh>| (Mesh3d(mesh), NoFrustumCulling, NotShadowCaster, NotShadowReceiver, ChildOf(root));
    let inside = Transform::from_scale(Vec3::new(-60_000.0, 60_000.0, 60_000.0));
    commands.spawn((Piece::Sky, far(ball), MeshMaterial3d(paint), inside));
    commands.spawn((Piece::Flames, far(workshop.meshes.add(fx::nothing())), fx::paint(goal.sun, effects, images)));
    if let Some((thing, ..)) = goal.thing {
        let whole = commands.spawn((Piece::Thing, Transform::default(), Visibility::default(), ChildOf(root))).id();
        for (slot, mesh) in thing.build() {
            let paint = MeshMaterial3d(workshop.paint(slot));
            commands.spawn((far(workshop.meshes.add(mesh)), paint)).insert(ChildOf(whole));
        }
    }
    let seen = RenderLayers::layer(LAYER);
    let own = goal.first.kind == Kind::Star;
    let color = if own { Color::srgb(1.0, 0.72, 0.5) } else { Color::srgb(1.0, 0.95, 0.88) };
    commands.spawn((
        DirectionalLight { color, illuminance: 12_500.0, shadow_maps_enabled: true, ..default() },
        // As many as the fights have, because the paints are made for that many.
        CascadeShadowConfigBuilder { num_cascades: 4, first_cascade_far_bound: 40.0, maximum_distance: 160.0, ..default() }
            .build(),
        seen.clone().with(SHADE),
        Transform::default().looking_to(-goal.sun, Vec3::Y),
        ChildOf(root),
    ));
    // What comes back from the world below, on the side the sun leaves dark.
    let back = if goal.first.kind == Kind::None { Vec3::new(0.5, 0.6, 0.9) } else { goal.first.air };
    let back = if own { Vec3::new(1.0, 0.28, 0.08) } else { back };
    let from = if goal.first.kind == Kind::None { Vec3::new(-0.6, -0.4, -0.5) } else { goal.first.toward };
    let strong = if own { 7_000.0 } else { 2_600.0 };
    commands.spawn((
        DirectionalLight { color: Color::linear_rgb(back.x, back.y, back.z), illuminance: strong, ..default() },
        seen.clone(),
        Transform::default().looking_to(-(from + Vec3::NEG_X * 0.5), Vec3::Y),
        ChildOf(root),
    ));
    let glow = PointLight { intensity: 0.0, range: 160.0, color: Color::srgb(1.0, 0.6, 0.32), radius: 1.0, ..default() };
    commands.spawn((Piece::EngineLight, glow, seen, Transform::default(), ChildOf(root)));
    root
}

/// On the flight's own camera, which sees nothing of the place.
#[derive(Component)]
pub struct Outside;

/// The camera that sees the place.
pub(crate) type Main = (With<Camera3d>, Without<Outside>);

/// What the flight's camera sees.
pub fn layers() -> RenderLayers {
    RenderLayers::layer(LAYER)
}

/// Puts whatever is new aboard on the flight's own layers.
pub(crate) fn come_aboard(
    mut commands: Commands,
    roots: Query<Entity, With<Aboard>>,
    children: Query<&Children>,
    all: Query<(Option<&RenderLayers>, Has<Caster>), With<Mesh3d>>,
) {
    for entity in roots.iter().flat_map(|root| children.iter_descendants(root)) {
        let Ok((has, casts)) = all.get(entity) else { continue };
        let wants = RenderLayers::layer(if casts { SHADE } else { LAYER });
        if has != Some(&wants) {
            commands.entity(entity).insert(wants);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 1.0 / 60.0;

    fn flown(ready_after: f32) -> (Voyage, f32) {
        let mut voyage = Voyage::new(Goal::of(Place::Colony));
        voyage.joins(Burns::default());
        let mut time = 0.0;
        while !voyage.is_over() {
            time += FRAME;
            assert!(time < 100.0, "it never ends");
            voyage.go_on(FRAME, time > ready_after);
        }
        (voyage, time)
    }

    #[test]
    fn it_takes_about_five_seconds() {
        let (_, time) = flown(0.0);
        assert!((4.0..5.5).contains(&time), "{time}");
    }

    #[test]
    fn it_waits_for_the_place() {
        let (_, time) = flown(20.0);
        assert!((21.0..22.5).contains(&time), "{time}");
    }

    /// Whenever the place gets ready, the eye is behind the mech again at the end, and never jumps.
    #[test]
    fn the_eye_never_jumps() {
        for ready in [0.0, 3.3, 4.1, 6.0, 9.7, 14.2] {
            let mut voyage = Voyage::new(Goal::of(Place::Glacier));
            voyage.joins(Burns::default());
            let (mut time, mut last) = (0.0, voyage.view().0);
            while !voyage.is_over() {
                time += FRAME;
                voyage.go_on(FRAME, time > ready);
                let now = voyage.view().0;
                assert!(now.translation.distance(last.translation) < 2.5, "at {time}");
                // Fast is fine, but whipping round makes one sick.
                assert!(now.rotation.angle_between(last.rotation) < 0.08, "at {time}");
                last = now;
            }
            assert!(voyage.yaw.x.abs() < 0.3, "{} if it is ready after {ready}", voyage.yaw.x);
        }
    }

    /// What is flown to only ever gets nearer.
    #[test]
    fn it_grows_all_the_way() {
        for place in [Place::Colony, Place::Tether, Place::Cape, Place::FrozenSea, Place::Forge] {
            let mut voyage = Voyage::new(Goal::of(place));
            voyage.joins(Burns::default());
            let large = |voyage: &Voyage| {
                let thing = voyage.thing().map(|thing| 1_000.0 / thing.translation.distance(voyage.view().0.translation));
                thing.unwrap_or_else(|| voyage.skies().first.toward.w)
            };
            let mut last = large(&voyage);
            while !voyage.is_over() {
                voyage.go_on(FRAME, voyage.time > 6.0);
                let now = large(&voyage);
                assert!(now >= last * 0.9999, "{place:?} shrinks from {last} to {now} at {}", voyage.time);
                last = now;
            }
        }
    }
}
