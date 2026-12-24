//! The flight to a fight, which hides that the place is being put up meanwhile: the player's mech on its afterburner,
//! with whoever is on their side in a battle, and the place growing ahead. When it is ready they dive for it, and out
//! of the brightness at the end the same mechs come down into the fight. Any button cuts it short from then on.
//!
//! What the flight looks like is in mech_art's `voyage`. This decides when there is one, and lets it be seen: through a
//! camera of its own that draws a picture of its own, while the usual camera draws the place, too small to cost
//! anything, so that all it needs is prepared by the time it is seen.

use crate::Draw;
use crate::Options;
use crate::art::{self, Made, Parts, Root};
use crate::camera::{self, ChaseCamera};
use crate::design::Designs;
use crate::hands::Hands;
use crate::interface::Cover;
use crate::loading::Loading;
use crate::look::{Look, Style};
use crate::menu::Menu;
use crate::resolution::Resolution;
use crate::sim::{Fight, PLAYER, Sim};
use bevy::asset::RenderAssetUsages;
use bevy::camera::RenderTarget;
use bevy::core_pipeline::prepass::DepthPrepass;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::light::{EnvironmentMapLight, GeneratedEnvironmentMapLight};
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureFormat};
use bevy::render::renderer::RenderAdapterInfo;
use mech_art::fx::{Burns, FxMaterial};
use mech_art::mech::Mech as Body;
use mech_art::models::{Models, Workshop};
use mech_art::places::Place;
use mech_art::sky::SkyImages;
use mech_art::voyage::{self, Goal, Outside, Piece, Voyage, VoyageMaterial};
use mech_sound::{EngineLevel, Sound};
use std::collections::VecDeque;
use std::time::Instant;

/// Seconds until the brightness covers everything if somebody cuts it short, and until it is gone again in the fight.
const CUT: f32 = 0.16;
const FADES: f32 = 0.5;
/// The most that one frame moves it on. A frame that takes longer is a hiccup, and it goes on from where it was.
const MOST: f32 = 0.04;
/// How many frames a place is drawn for behind the flight once it is ready. Then it rests until it is about to be seen.
const RESTS_AFTER: u32 = 12;
const SOON: f32 = 0.35;
/// The most who fly together.
const WING: usize = 3;
/// The size of its picture while nobody sees it: for the rehearsal, and otherwise.
const REHEARSED: UVec2 = UVec2::new(96, 54);
const UNUSED: UVec2 = UVec2::new(16, 9);

/// The flight's camera.
#[derive(Component)]
struct Eye;

/// Its picture, as it lies on the screen over that of the fight.
#[derive(Component)]
struct Seen;

/// The brightness at the end, over everything.
#[derive(Component)]
struct Glare;

/// Which of the mechs on the way this is.
#[derive(Component)]
struct Rides(usize);

#[derive(Resource)]
struct Picture(Handle<Image>);

#[derive(Resource, Default)]
pub struct Flight {
    now: Option<Now>,
    /// It has been drawn once where nobody saw it, so everything that it needs is prepared.
    rehearsed: bool,
    /// How much of the screen the brightness covers, from 0 to 1, and what color it has.
    glare: f32,
    bright: Color,
    /// When this frame began.
    began: Option<Instant>,
}

struct Now {
    root: Entity,
    voyage: Voyage,
    /// Who is still to come aboard. One a frame is enough work.
    crew: VecDeque<(Made, Burns)>,
    aboard: usize,
    rehearsal: bool,
    /// For how many frames the place has been ready.
    ready: u32,
    /// Seconds since somebody cut it short.
    cut: Option<f32>,
    seen: Seconds,
}

/// How many frames it was seen for and how long they took, in seconds. It is for the log, which is where a flight that
/// stutters is noticed.
#[derive(Default)]
struct Seconds {
    last: Option<Instant>,
    frames: u32,
    all: f32,
    slow: u32,
    slowest: f32,
    /// How much of the slowest was the game's own work, as the rest is spent waiting for the picture before it, and how
    /// many pipelines were still being prepared then.
    own: f32,
    waiting: usize,
}

impl Seconds {
    /// Longer than two frames of a usual screen.
    const SLOW: f32 = 0.034;

    /// Counts the frame that ends now.
    fn count(&mut self, began: Option<Instant>, waiting: usize) {
        // By a clock of its own, as a tour has the game's go by frames.
        let now = Instant::now();
        let Some(last) = self.last.replace(now) else { return };
        let frame = (now - last).as_secs_f32();
        self.frames += 1;
        self.all += frame;
        // The first ones still take what putting the mechs together did.
        if self.frames < 4 {
            return;
        }
        if frame > 0.25 {
            let own = began.map_or(0.0, |began| (now - began).as_secs_f32());
            info!(
                "TEMP frame {} took {:.0} ms, own {:.0}, waiting {waiting}, at {:.1} s",
                self.frames,
                frame * 1000.0,
                own * 1000.0,
                self.all
            );
        }
        if frame > self.slowest {
            let own = began.map_or(0.0, |began| (now - began).as_secs_f32());
            (self.slowest, self.own, self.waiting) = (frame, own, waiting);
        }
        self.slow += u32::from(frame > Self::SLOW);
    }
}

impl Now {
    /// Whether the place will be seen in a moment.
    fn ends(&self) -> bool {
        self.cut.is_some() || self.voyage.left().is_some_and(|left| left < SOON)
    }
}

impl Flight {
    /// Whether there is one to be seen.
    pub fn is_up(&self) -> bool {
        self.now.as_ref().is_some_and(|now| !now.rehearsal)
    }

    /// Whether it hides the place, and will for a while.
    pub fn covers(&self) -> bool {
        self.now.as_ref().is_some_and(|now| !now.rehearsal && !now.ends())
    }

    /// Whether the place is ready and hidden, so that nothing of it has to be drawn.
    fn rests(&self) -> bool {
        self.covers() && self.now.as_ref().is_some_and(|now| now.ready > RESTS_AFTER)
    }

    /// What the engines of the player's mech sound like on the way.
    pub fn engine(&self) -> Option<EngineLevel> {
        let now = self.now.as_ref().filter(|now| !now.rehearsal && now.aboard > 0)?;
        let near = now.voyage.left().map_or(0.0, |left| 1.0 - left / voyage::DIVE).clamp(0.0, 1.0);
        Some(EngineLevel { idle: 1.0, burn: 0.7, after: 0.62 + 0.38 * near, air: 0.25 + 0.6 * near * near, ..default() })
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Flight>();
    // A scripted run goes straight to its fight.
    if app.world().resource::<Options>().scripted() {
        return;
    }
    app.add_systems(Startup, build)
        .add_systems(
            Update,
            (light, board, fly).chain().run_if(resource_exists::<Models>).run_if(resource_exists::<SkyImages>).before(Draw::Mech),
        )
        .add_systems(Update, (fit, cover).chain().after(fly))
        .add_systems(First, |mut flight: ResMut<Flight>| {
            flight.began = Some(Instant::now());
            STEPS.lock().unwrap().clear();
        })
        .add_systems(PreUpdate, || step("pre"))
        .add_systems(RunFixedMainLoop, || step("fixed"))
        .add_systems(
            Update,
            (
                (|| step("before build")).before(Draw::Mech),
                (|| step("after mech")).after(Draw::Mech),
                (|| step("after hud")).after(Draw::Hud),
            ),
        )
        .add_systems(PostUpdate, (|| step("post")).before(mech_art::shadows::TakeOver))
        .add_systems(PostUpdate, (|| step("post, shaped")).after(mech_art::shadows::TakeOver))
        .add_systems(Last, (|| step("last")).before(count))
        .add_systems(Last, count);
}

static STEPS: std::sync::Mutex<Vec<(&str, Instant)>> = std::sync::Mutex::new(Vec::new());

fn step(what: &'static str) {
    STEPS.lock().unwrap().push((what, Instant::now()));
}

fn count(menu: Res<Menu>, loading: Res<Loading>, mut flight: ResMut<Flight>) {
    let began = flight.began;
    if let Some(now) = flight.now.as_mut().filter(|now| menu.flying && !now.rehearsal) {
        now.seen.count(began, loading.waiting());
    }
}

fn build(mut commands: Commands, mut images: ResMut<Assets<Image>>, card: Res<RenderAdapterInfo>) {
    let mut picture = Image::new_target_texture(UNUSED.x, UNUSED.y, TextureFormat::Rgba8UnormSrgb, None);
    // Only the graphics card ever holds it.
    (picture.data, picture.copy_on_resize, picture.asset_usage) = (None, false, RenderAssetUsages::default());
    let picture = images.add(picture);
    // As the usual one in the detailed look, or everything would have to be prepared twice.
    let mut eye = commands.spawn((
        Eye,
        Outside,
        Camera3d::default(),
        Camera { is_active: false, ..default() },
        Projection::Perspective(PerspectiveProjection { near: 0.5, far: 90_000.0, ..default() }),
        Tonemapping::AcesFitted,
        Bloom { intensity: 0.2, ..Bloom::NATURAL },
        RenderTarget::Image(picture.clone().into()),
        voyage::layers(),
    ));
    if camera::draws_depth_first(&card) {
        eye.insert(DepthPrepass);
    }
    let whole = Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() };
    let image = ImageNode { image: picture.clone(), image_mode: NodeImageMode::Stretch, ..default() };
    commands.spawn((Seen, Cover, image, whole.clone(), GlobalZIndex(i32::MIN + 1), Pickable::IGNORE, Visibility::Hidden));
    let glare = (BackgroundColor(Color::NONE), GlobalZIndex(90), Pickable::IGNORE, Visibility::Hidden);
    commands.spawn((Glare, Cover, whole, glare));
    commands.insert_resource(Picture(picture));
}

/// The light of the stars is worked out from their picture once, and kept.
fn light(
    mut commands: Commands,
    models: Res<Models>,
    loading: Res<Loading>,
    sky: Res<SkyImages>,
    eye: Single<(Entity, Has<GeneratedEnvironmentMapLight>, Has<EnvironmentMapLight>), With<Eye>>,
    mut frames: Local<u32>,
) {
    let (eye, works, has) = *eye;
    if !works && !has && models.is_ready() {
        commands.entity(eye).insert(sky.camera().1);
    }
    *frames = if works && loading.ready { *frames + 1 } else { 0 };
    if *frames > 5 {
        commands.entity(eye).remove::<GeneratedEnvironmentMapLight>();
    }
}

/// Who flies there: the player, and in a battle the first of whoever fights beside them.
fn wing(designs: &Designs, fight: Fight) -> VecDeque<(Made, Burns)> {
    let all = if let Fight::Battle { full, .. } = fight { usize::from(full).clamp(1, WING) } else { 1 };
    (PLAYER..all).map(|mech| (Made::of(designs, fight, mech), art::burns(designs, fight, mech))).collect()
}

/// Puts the flight up when there is to be one, and once while the game loads for the first time, where nobody sees it.
fn board(
    mut commands: Commands,
    look: Res<Look>,
    loading: Res<Loading>,
    (sim, designs, sky): (Res<Sim>, Res<Designs>, Res<SkyImages>),
    place: Option<Res<Root>>,
    mut menu: ResMut<Menu>,
    mut flight: ResMut<Flight>,
    mut workshop: Workshop,
    mut skies: ResMut<Assets<VoyageMaterial>>,
    mut effects: ResMut<Assets<FxMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let menu = menu.bypass_change_detection();
    let bound = menu.is_bound() && look.wanted == Style::Art;
    if workshop.models.gently != menu.flying {
        workshop.models.gently = menu.flying;
    }
    let gone = flight.now.as_ref().is_some_and(|now| if now.rehearsal { bound || loading.ready } else { !bound });
    if gone && let Some(last) = flight.now.take() {
        commands.entity(last.root).despawn();
        flight.rehearsed |= last.rehearsal && loading.ready;
        menu.flying = false;
    }
    let rehearses = !flight.rehearsed && place.is_some() && !loading.ready && look.wanted == Style::Art;
    if flight.now.is_none() && (bound || rehearses) {
        let mut crew = wing(&designs, sim.fight());
        // Counted, so that all of them are asked for and load at once.
        if crew.iter().filter(|(made, _)| !workshop.fetch(&made.kit)).count() > 0 {
            return;
        }
        // What is on the way to the colony has all the kinds of paint that there are on the way to anywhere.
        let to = if bound { art::art_of(sim.place()) } else { Place::Colony };
        if !bound {
            crew.truncate(1);
        }
        let goal = Goal::of(to);
        let root = voyage::raise(&mut commands, &goal, &mut workshop, &sky, &mut skies, (&mut effects, &mut images));
        flight.bright = goal.bright();
        let voyage = Voyage::new(goal);
        flight.now = Some(Now { root, voyage, crew, aboard: 0, rehearsal: !bound, ready: 0, cut: None, seen: default() });
        return;
    }
    let Some(now) = &mut flight.now else { return };
    if let Some((made, burns)) = now.crew.pop_front() {
        let mech = made.put_up(&mut commands, now.root, &mut workshop);
        commands.entity(mech).insert(Rides(now.aboard));
        now.voyage.joins(burns);
        now.aboard += 1;
        // It can be seen once all of them are there.
        if now.crew.is_empty() && !now.rehearsal {
            menu.flying = true;
            menu.cues.push(Sound::Launch);
        }
    }
}

/// Moves everything on by a frame, and ends it.
fn fly(
    mut commands: Commands,
    time: Res<Time<Real>>,
    options: Res<Options>,
    hands: Hands,
    mut menu: ResMut<Menu>,
    mut flight: ResMut<Flight>,
    mut parts: Parts,
    mut mechs: Query<(&mut Body, &Rides)>,
    eye: Single<(&mut Transform, &mut Projection), (With<Eye>, With<Camera3d>, Without<Piece>)>,
    mut pieces: Query<
        (&Piece, &mut Transform, Option<&Mesh3d>, Option<&MeshMaterial3d<VoyageMaterial>>, Option<&mut PointLight>),
        Without<Eye>,
    >,
    mut meshes: ResMut<Assets<Mesh>>,
    mut skies: ResMut<Assets<VoyageMaterial>>,
) {
    let flight = &mut *flight;
    let menu = menu.bypass_change_detection();
    let seconds = time.delta_secs().min(MOST);
    let Some(now) = &mut flight.now else {
        // The first frame of the fight is still on its way.
        if !menu.landed {
            flight.glare = (flight.glare - seconds / FADES).max(0.0);
        }
        return;
    };
    let ready = !now.rehearsal && menu.is_live() && now.crew.is_empty();
    now.ready = if ready { now.ready + 1 } else { 0 };
    // Going from fight to fight there is nothing to see on the way.
    if ready && (hands.any() || options.fights) {
        now.cut.get_or_insert(0.0);
    }
    now.voyage.go_on(seconds, ready);
    for (mut mech, rides) in &mut mechs {
        now.voyage.ride(rides.0, &mut mech, seconds);
        parts.place(&mech, true);
    }
    let (mut at, mut lens) = eye.into_inner();
    let (view, wide) = now.voyage.view();
    *at = view;
    if let Projection::Perspective(lens) = &mut *lens {
        lens.fov = wide;
    }
    for (piece, mut place, mesh, paint, light) in &mut pieces {
        match piece {
            Piece::Sky => {
                place.translation = view.translation;
                if let Some(mut paint) = paint.and_then(|paint| skies.get_mut(paint)) {
                    paint.skies = now.voyage.skies();
                }
            }
            Piece::Thing => *place = now.voyage.thing().unwrap_or_default(),
            Piece::Flames => {
                if let Some(mesh) = mesh {
                    let _ = meshes.insert(mesh.id(), now.voyage.flames(&view, &lens, seconds));
                }
            }
            Piece::EngineLight => {
                let first = mechs.iter().find(|(_, rides)| rides.0 == 0);
                if let (Some((first, _)), Some(mut light)) = (first, light) {
                    (place.translation, light.intensity) = now.voyage.shine(first);
                }
            }
        }
    }
    if now.rehearsal {
        return;
    }
    let cut = now.cut.as_mut().map_or(0.0, |cut| {
        *cut += seconds;
        (*cut / CUT).min(1.0)
    });
    flight.glare = now.voyage.covered().max(cut);
    if now.voyage.is_over() || cut >= 1.0 {
        flight.glare = 1.0;
        let Seconds { frames, all, slow, slowest, own, waiting, .. } = now.seen;
        info!(
            "a flight of {all:.1} s in {frames} frames, {slow} of them slow, the slowest {:.0} ms, {:.0} of them the \
             game's own and with {waiting} pipelines to prepare",
            slowest * 1000.0,
            own * 1000.0
        );
        commands.entity(now.root).despawn();
        flight.now = None;
        menu.landed = true;
    }
}

/// Its picture is as large as that of the fight while it is seen. Neither camera draws what nobody sees.
fn fit(
    flight: Res<Flight>,
    resolution: Res<Resolution>,
    picture: Res<Picture>,
    mut images: ResMut<Assets<Image>>,
    mut eye: Single<&mut Camera, (With<Eye>, Without<ChaseCamera>)>,
    mut other: Single<&mut Camera, With<ChaseCamera>>,
    mut rested: Local<bool>,
    mut turn: Local<u32>,
) {
    let size = match &flight.now {
        None => UNUSED,
        Some(now) if now.rehearsal => REHEARSED,
        Some(_) => resolution.whole().max(UVec2::ONE),
    };
    if images.get(&picture.0).is_some_and(|image| image.size() != size)
        && let Some(mut image) = images.get_mut(&picture.0)
    {
        image.resize(Extent3d { width: size.x, height: size.y, ..default() });
    }
    if eye.is_active != flight.now.is_some() {
        eye.is_active = flight.now.is_some();
    }
    // Others may switch it off, too, so it is only switched back on if it was off for this.
    let rests = flight.rests();
    if rests != *rested {
        (*rested, other.is_active) = (rests, !rests);
    }
    if std::env::var("FV_SELDOM").is_ok() && flight.covers() && !rests {
        *turn += 1;
        other.is_active = turn.is_multiple_of(6) || flight.now.as_ref().is_some_and(|now| now.ready > 0);
    }
}

fn cover(
    flight: Res<Flight>,
    menu: Res<Menu>,
    mut seen: Single<&mut Visibility, (With<Seen>, Without<Glare>)>,
    glare: Single<(&mut Visibility, &mut BackgroundColor), With<Glare>>,
) {
    let shows = |yes: bool| if yes { Visibility::Inherited } else { Visibility::Hidden };
    seen.set_if_neq(shows(menu.flying && flight.is_up()));
    let (mut visible, mut color) = glare.into_inner();
    visible.set_if_neq(shows(flight.glare > 0.0));
    color.set_if_neq(BackgroundColor(flight.bright.with_alpha(flight.glare * flight.glare * (3.0 - 2.0 * flight.glare))));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two of its queries that could change the same thing would end the game as it starts.
    #[test]
    fn nothing_is_changed_from_two_sides() {
        let mut world = World::new();
        IntoSystem::into_system(light).initialize(&mut world);
        IntoSystem::into_system(board).initialize(&mut world);
        IntoSystem::into_system(fly).initialize(&mut world);
        IntoSystem::into_system(fit).initialize(&mut world);
        IntoSystem::into_system(cover).initialize(&mut world);
    }

    #[test]
    fn allies_come_along_in_a_battle_and_nowhere_else() {
        let designs = Designs::named(&[None, None]);
        assert_eq!(wing(&designs, Fight::BATTLE).len(), 3);
        assert_eq!(wing(&designs, Fight::Battle { full: 1, light: 4 }).len(), 1);
        assert_eq!(wing(&designs, Fight::Battle { full: 6, light: 0 }).len(), WING);
        for fight in [Fight::Duel, Fight::Roam, Fight::Mission(mech_sim::MissionKind::Perigee)] {
            assert_eq!(wing(&designs, fight).len(), 1);
        }
    }
}
