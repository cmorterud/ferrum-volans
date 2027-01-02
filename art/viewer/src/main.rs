//! Shows the mech and the colony in Bevy.
//!
//!     cargo run --release -p art-viewer                          look round it yourself
//!     cargo run --release -p art-viewer -- shot <name> <file>    draw one still without a window
//!     cargo run --release -p art-viewer -- shot <place> <file>   the same, of somewhere to fight: shipfall, frozen-sea,
//!                                                                or one of the ideas, see ideas.rs
//!     cargo run --release -p art-viewer -- shot ammonite <file>  the same, of a signature mech, see cast.rs
//!     cargo run --release -p art-viewer -- clip <folder>         draw the charged launch, frame by frame
//!     cargo run --release -p art-viewer -- range <folder>        draw every weapon striking a mech, a wall and the deck,
//!                                                                or with `ice` or `ice-wall` after it, ice
//!     cargo run --release -p art-viewer -- flight <folder> <place>  draw the flight to a place, see flight.rs

mod cast;
mod flight;
mod ideas;
mod paints;
mod range;
mod show;
mod sliced;

use bevy::{
    anti_alias::smaa::Smaa,
    app::ScheduleRunnerPlugin,
    camera::{Hdr, RenderTarget},
    camera_controller::pan_orbit_camera::prelude::*,
    core_pipeline::tonemapping::Tonemapping,
    diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin},
    mesh::MeshTag,
    post_process::bloom::Bloom,
    prelude::*,
    render::{
        RenderPlugin,
        render_resource::TextureFormat,
        view::screenshot::{Screenshot, save_to_disk},
    },
    window::ExitCondition,
    winit::WinitPlugin,
};
use std::time::Duration;

use mech_art::{
    ArtPlugin, colony,
    extras::{Cloak, Extras},
    fx::{self, Fx, FxMaterial},
    impacts,
    kit::{Kit, ZONES},
    loose::{self, Loose},
    marks::Marks,
    mech::Mech,
    models::{self, Models},
    moves::STEP,
    places::{
        Arena, Backdrop, Block, Breach, Column, Own, Place, Scenery, Vent,
        candlemas::{Burning, Ship},
        drum,
        gravamen::Section,
        spaceport::Ascent,
    },
    sky,
    surfaces::{LIONFISH, RIVAL},
};
use show::{LENGTH, Scene, Stage};

/// What to draw when there is no window.
#[derive(Resource, Clone)]
struct Job {
    name: String,
    out: String,
    image: Handle<Image>,
    warm: u32,
    frame: u32,
    asked: u32,
}

/// A mech that only stands there, for scenes with two of them.
#[derive(Component)]
struct Extra;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let job = match args.first().map(String::as_str) {
        Some("shot") => Some((args[1].clone(), args[2].clone())),
        Some("clip") => Some(("clip".into(), args[1].clone())),
        Some("range") => Some((args.get(2).map_or("range".into(), |scene| format!("range {scene}")), args[1].clone())),
        Some("flight") => Some(("flight".into(), args[1].clone())),
        Some("sliced") => Some((args.get(2).map_or("sliced".into(), |scene| format!("sliced {scene}")), args[1].clone())),
        _ => None,
    };
    let mut app = App::new();
    let render = RenderPlugin { synchronous_pipeline_compilation: job.is_some(), ..default() };
    if let Some((name, out)) = job {
        app.add_plugins(
            DefaultPlugins
                .set(WindowPlugin { primary_window: None, exit_condition: ExitCondition::DontExit, ..default() })
                .set(render)
                .disable::<WinitPlugin>(),
        )
        .add_plugins(ScheduleRunnerPlugin::run_loop(Duration::ZERO))
        .insert_resource(Job { name, out, image: Handle::default(), warm: 0, frame: 0, asked: 0 });
    } else {
        app.add_plugins(
            DefaultPlugins.set(render).set(WindowPlugin {
                primary_window: Some(Window { title: "Ferrum volans: art".into(), ..default() }),
                ..default()
            }),
        )
        .add_plugins((MeshPickingPlugin, DefaultPanOrbitCameraPlugins, FrameTimeDiagnosticsPlugin::default()));
    }
    if app.world().get_resource::<Job>().is_some_and(|job| job.name.starts_with("range")) {
        range::plugin(&mut app);
    }
    if app.world().get_resource::<Job>().is_some_and(|job| job.name == "flight") {
        let moments = args.iter().skip(3).map(|at| at.parse().expect("a number of seconds")).collect();
        let place = flight::place(args.get(2).map_or("", String::as_str));
        app.insert_resource(flight::Flight { place, moments, time: 0.0 });
        flight::plugin(&mut app);
    }
    if app.world().get_resource::<Job>().is_some_and(|job| job.name.starts_with("sliced")) {
        sliced::plugin(&mut app);
    }
    app.add_plugins((ArtPlugin, MaterialPlugin::<ideas::IdeaMaterial>::default()))
        .insert_resource(ClearColor(Color::BLACK))
        .insert_resource(Stage::new(Scene::Stand, Vec3::ZERO))
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                build,
                (
                    keys,
                    play,
                    record,
                    range::run,
                    sliced::run,
                    place,
                    loose::tumble,
                    impacts::carry_on,
                    sky::follow,
                    fx::draw,
                    readout,
                )
                    .chain(),
            ),
        )
        .run();
}

fn setup(mut commands: Commands, assets: Res<AssetServer>, mut images: ResMut<Assets<Image>>, job: Option<ResMut<Job>>) {
    let name = job.as_ref().map_or("", |j| j.name.as_str());
    let own = if ideas::known(name) {
        Own { models: vec![assets.load("ideas.glb")], ..default() }
    } else {
        place_of(name).own(&assets)
    };
    models::load(&mut commands, &assets, own);
    let camera = commands
        .spawn((
            Camera3d::default(),
            Hdr,
            Projection::Perspective(PerspectiveProjection { fov: 45f32.to_radians(), near: 0.2, far: 90_000.0, ..default() }),
            Tonemapping::AcesFitted,
            Bloom { intensity: 0.2, ..Bloom::NATURAL },
            Msaa::Sample4,
            Transform::from_xyz(-14.0, 6.0, -26.0).looking_at(Vec3::Y * 9.0, Vec3::Y),
        ))
        .id();
    if let Some(mut job) = job {
        let (w, h) = if matches!(job.name.as_str(), "clip" | "flight")
            || job.name.starts_with("range")
            || job.name.starts_with("sliced")
        {
            (1280, 720)
        } else {
            (1920, 1080)
        };
        let image = images.add(Image::new_target_texture(w, h, TextureFormat::Rgba8UnormSrgb, None));
        job.image = image.clone();
        commands.entity(camera).insert(RenderTarget::Image(image.into()));
    } else {
        commands.entity(camera).insert((PanOrbitCamera::default(), Smaa::default()));
        commands.spawn((
            Text::new(""),
            TextFont { font_size: FontSize::Px(14.0), ..default() },
            Node { position_type: PositionType::Absolute, left: Val::Px(12.0), top: Val::Px(10.0), ..default() },
        ));
    }
}

/// Puts the scene together once everything is in.
fn build(
    mut commands: Commands,
    assets: Res<AssetServer>,
    models: Option<ResMut<Models>>,
    built: Option<Res<Built>>,
    mut furnished: Local<bool>,
    mut stage: ResMut<Stage>,
    job: Option<Res<Job>>,
) {
    let Some(mut models) = models.filter(|_| built.is_none()) else { return };
    if job.as_ref().is_some_and(|job| job.name == "flight") {
        return;
    }
    let name = job.as_ref().map_or("", |job| job.name.as_str());
    let looks = paints::row(name).into_iter().chain(cast::look(name));
    // All of them at once, and not one after another.
    let late = looks.filter(|look| !models.fetch(&assets, &look.kit)).count();
    if late > 0 || !models.is_ready() {
        return;
    }
    if *furnished {
        // Some of it is still being worked out.
        if models.is_made() {
            commands.insert_resource(Built);
        }
        return;
    }
    *furnished = true;
    commands.run_system_cached(furnish);
    if name == "clip" || name.starts_with("launch") {
        *stage = Stage::new(Scene::Launch, Vec3::new(0.0, 0.0, 330.0));
    }
}

/// The scene stands, and all of it is there.
#[derive(Resource)]
struct Built;

fn furnish(
    mut commands: Commands,
    mut scenery: Scenery,
    mut effects: ResMut<Assets<FxMaterial>>,
    mut skies: ResMut<Assets<ideas::IdeaMaterial>>,
    mut fx: ResMut<Fx>,
    mut paints: ResMut<Assets<StandardMaterial>>,
    mut debris: ResMut<Loose>,
    job: Option<Res<Job>>,
) {
    let root = commands.spawn((Transform::default(), Visibility::default())).id();
    let name = job.as_ref().map_or("", |j| j.name.as_str());
    let on_range = name.starts_with("range");
    if ideas::known(name) {
        fx.sun = ideas::raise(name, &mut scenery, &mut skies, &mut commands, root);
    } else {
        let place = place_of(name);
        fx.sun = place.sun();
        let arena =
            if on_range { Arena { blocks: vec![range::wall(place == Place::Shipfall)], ..default() } } else { stand(place) };
        debris.set_solids(arena.blocks.iter().map(|block| (block.min, block.max)));
        scenery.raise(&mut commands, root, place, &Arena { half: 1000.0, ..arena });
        if place == Place::Colony && !on_range {
            scenery.workshop.colony(&mut commands, root, colony::landmarks());
        }
    }
    commands.insert_resource(ascent(name));
    commands.insert_resource(burning(name));
    commands.run_system_cached(dress);
    let workshop = &mut scenery.workshop;
    fx::spawn(&mut commands, root, &mut workshop.meshes, &mut effects, &mut scenery.images, fx.sun);
    impacts::spawn(&mut commands, root);
    loose::spawn(&mut commands, root, &mut debris, Vec3::ONE, &mut workshop.meshes, &mut paints);
    // On the range it has the guns that throw out casings.
    let guns = Kit { right_hand: "bellringer", left_hand: "millstone", ..default() };
    let great = Kit { right_hand: "solstice", left_hand: "solstice", ..default() };
    let kit = if on_range { guns } else { great };
    let kit = if on_range || name.starts_with("great") { kit } else { Kit::default() };
    let row = paints::row(name);
    let plain = paints::Look { paint: [LIONFISH; ZONES], kit, marks: Marks::default(), extras: worn_by(name) };
    let cast = cast::look(name);
    let own = row.first().or(cast.as_ref()).unwrap_or(&plain);
    workshop.mech(&mut commands, root, &own.paint, &own.kit, &own.marks, &own.extras);
    for look in row.iter().skip(1) {
        let other = workshop.mech(&mut commands, root, &look.paint, &look.kit, &look.marks, &look.extras);
        commands.entity(other).insert(Extra);
    }
    if matches!(name, "" | "duel" | "wear" | "barrage") || on_range || ideas::known(name) || place_of(name) != Place::Colony {
        let other = workshop.mech(
            &mut commands,
            root,
            &[if name == "wear" { LIONFISH } else { RIVAL }; ZONES],
            &Kit::default(),
            &Marks::default(),
            &Extras::default(),
        );
        commands.entity(other).insert(Extra);
    }
    if name == "sliced hole" || name == "sliced fewhole" {
        workshop.arena(&mut commands, root, [sliced::TOWER].into_iter());
    }
    if name.starts_with("sliced") {
        for paint in [LIONFISH, RIVAL, RIVAL] {
            // A cloak is cut like all the rest.
            let (marks, extras) = (Marks::default(), Extras { cloak: Cloak::Full, ..default() });
            let other = workshop.mech(&mut commands, root, &[paint; ZONES], &Kit::default(), &marks, &extras);
            commands.entity(other).insert(Extra);
        }
    }
    commands.spawn((
        PointLight { intensity: 0.0, range: 160.0, color: Color::srgb(1.0, 0.6, 0.32), radius: 1.0, ..default() },
        EngineLight,
    ));
}

/// Pictures with a cloak in them say so: `boost-cloak`, `hero-half`.
fn worn_by(name: &str) -> Extras {
    let cloak = match name.rsplit_once('-') {
        Some((_, "cloak")) => Cloak::Full,
        Some((_, style)) => Cloak::named(style).unwrap_or_default(),
        None => Cloak::Bare,
    };
    Extras { cloak, ..default() }
}

/// The place a picture is of.
fn place_of(name: &str) -> Place {
    match name {
        _ if name.starts_with("frozen-sea") => Place::FrozenSea,
        _ if name.starts_with("shipfall") || name.starts_with("range ice") => Place::Shipfall,
        _ if name.starts_with("drum") => Place::Drum,
        _ if name.starts_with("refinery") => Place::Refinery,
        _ if name.starts_with("glacier") => Place::Glacier,
        _ if name.starts_with("spaceport") => Place::Spaceport,
        _ if name.starts_with("candlemas") => Place::Candlemas,
        _ if name.starts_with("hearthside") => Place::Hearthside,
        _ if name.starts_with("keelrest") => Place::Keelrest,
        _ => Place::Colony,
    }
}

/// What the simulation has standing there. The colony's own scenes have landmarks instead.
fn stand(place: Place) -> Arena {
    let arena = match place {
        Place::Colony => return default(),
        Place::Shipfall => mech_sim::Place::Shipfall.arena(),
        Place::Drum => mech_sim::Place::Drum.arena(),
        Place::Refinery => mech_sim::Place::Refinery.arena(),
        Place::Glacier => mech_sim::Place::Glacier.arena(),
        Place::Headlong => mech_sim::Place::Headlong.arena(),
        Place::Forge => mech_sim::Place::Forge.arena(),
        Place::Tether => mech_sim::Place::Tether.arena(),
        Place::Moorings => mech_sim::Place::Moorings.arena(),
        Place::FrozenSea => mech_sim::Place::FrozenSea.arena(),
        Place::Drift => mech_sim::Place::Drift.arena(),
        Place::Cape => mech_sim::Place::Cape.arena(),
        // Its sections come from the mission, so here there is only its sky.
        Place::Gravamen => mech_sim::Place::Gravamen.arena(),
        // And here only its halls.
        Place::Candlemas => mech_sim::Place::Candlemas.arena(),
        Place::Bulkhead => mech_sim::Place::Bulkhead.arena(),
        Place::Spaceport => mech_sim::Place::Spaceport.arena(),
        // Without the fortress, which only the game moves.
        Place::Outskirts => mech_sim::Place::Outskirts.arena(),
        Place::Halyard => mech_sim::Place::Halyard.arena(),
        // The wrecks burn away only in the game.
        Place::Umbra => mech_sim::Place::Umbra.arena(),
        // The storm stands still, and nothing falls.
        Place::Hearthside => mech_sim::Place::Hearthside.arena(),
        // And the submarine is only in the game.
        Place::Keelrest => mech_sim::Place::Keelrest.arena(),
        Place::Cantonment => mech_sim::Place::Cantonment.arena(),
        Place::Karman => mech_sim::Place::Karman.arena(),
    };
    let vec3 = |v: mech_sim::Vec3Fp| Vec3::new(v.x.to_num(), v.y.to_num(), v.z.to_num());
    let ice = |index| arena.stuff(index) == mech_sim::Stuff::Ice;
    let blocks = arena.solids.iter().enumerate().map(|(index, solid)| Block {
        min: vec3(solid.min),
        max: vec3(solid.max),
        ice: ice(index),
    });
    let on_ground = |at: mech_sim::Vec2Fp| Vec3::new(at.x.to_num(), 0.0, at.z.to_num());
    let breach = arena.breach.map(|breach| Breach { at: on_ground(breach.at), radius: breach.radius.to_num() });
    let vents = arena.vents.iter().map(|vent| Vent {
        at: on_ground(vent.at),
        radius: vent.radius.to_num(),
        height: vent.height.to_num(),
    });
    Arena {
        blocks: blocks.collect(),
        vents: vents.collect(),
        breach,
        storm: arena.storm.map(|storm| storm.top.to_num()),
        sections: if place == Place::Spaceport { sections() } else { Vec::new() },
        ship: (place == Place::Candlemas).then(ship),
        ..default()
    }
}

/// The ship that burns, without what comes down in it.
fn ship() -> Ship {
    use mech_sim::candlemas::{HALLS, MIDDLE, ROOF, SPINE, WALL, WELL};
    Ship {
        halls: HALLS.iter().map(|hall| (hall.from as f32, hall.to as f32)).collect(),
        wall: WALL as f32,
        roof: ROOF as f32,
        well: WELL as f32,
        spine: SPINE as f32,
        middle: MIDDLE.z.to_num(),
        loose: Vec::new(),
    }
}

/// How it burns in a still.
fn burning(name: &str) -> Burning {
    let torn = match name {
        "candlemas-side" | "candlemas-window" => None,
        "candlemas-tears" => Some(2.6),
        _ => Some(9.0),
    };
    let last = Burning { gone: [1.0, 1.0, 1.0, 0.5], ring: 150.0, closes: 0.85, smoke: 0.2, last: 40.0, ..default() };
    let hall = |hall: usize| {
        let gone = std::array::from_fn(|index| [1.0, 0.4, 0.05][(index + 1).saturating_sub(hall).min(2)]);
        Burning { gone, ring: 900.0, smoke: 0.4, glare: 0.25, ..default() }
    };
    let burning = match name {
        "candlemas-boats" | "candlemas-wall" => hall(0),
        "candlemas-hold" => hall(1),
        "candlemas-drive" => hall(2),
        _ => Burning { torn, ..last },
    };
    Burning { front: 900.0, clock: 31.0, ..burning }
}

/// The rocket and the ship in its way, as far as a still needs them.
fn sections() -> Vec<Section> {
    let vec3 = |v: mech_sim::Vec3Fp| Vec3::new(v.x.to_num(), v.y.to_num(), v.z.to_num());
    let all = mech_sim::Place::Spaceport.sections().iter();
    all.map(|section| Section { name: section.name, at: Transform::from_translation(vec3(section.at)), blocks: Vec::new() })
        .collect()
}

/// How far up a still of the launch is.
fn ascent(name: &str) -> Ascent {
    let count = mech_sim::Place::Spaceport.sections().len();
    let rising = |height, engines| Ascent { height, engines, gone: vec![None; count], ..default() };
    // Its arms are the first three.
    let free = |ascent: Ascent| Ascent { gone: (0..count).map(|index| (index < 3).then_some(9.0)).collect(), ..ascent };
    let alone = |ascent: Ascent| Ascent { gone: (0..count).map(|index| (index < 9).then_some(60.0)).collect(), ..ascent };
    match name {
        "spaceport-lift" => free(Ascent { lit: Some(14.7), lifted: Some(6.7), ..rising(0.12, 1.0) }),
        "spaceport-side" => free(Ascent { lit: Some(10.0), lifted: Some(3.5), ..rising(0.017, 1.0) }),
        "spaceport-cloud" => free(rising(2.9, 1.0)),
        "spaceport-climb" => free(rising(9.0, 1.0)),
        "spaceport-high" => free(rising(45.0, 1.0)),
        "spaceport-orbit" => Ascent { ship: Some(0.0), ..alone(rising(200.0, 0.0)) },
        _ => rising(0.0, 0.0),
    }
}

fn dress(
    mut commands: Commands,
    backdrop: Res<Backdrop>,
    camera: Single<Entity, With<Camera3d>>,
    mut columns: Query<&mut Column>,
    hole: Option<Single<&mut drum::Hole>>,
) {
    backdrop.dress(&mut commands.entity(*camera));
    // A few of them are blowing.
    for mut column in &mut columns {
        column.force = [0.0, 1.0, 0.85, 0.0, 0.6, 1.0, 0.3][column.vent % 7];
    }
    if let Some(mut hole) = hole {
        (hole.open, hole.force) = (1.0, 1.0);
    }
}

#[derive(Component)]
struct EngineLight;

fn keys(input: Option<Res<ButtonInput<KeyCode>>>, mut stage: ResMut<Stage>, job: Option<Res<Job>>) {
    let Some(input) = input else { return };
    if job.is_some() {
        return;
    }
    for (key, scene, home) in [
        (KeyCode::Digit1, Scene::Stand, Vec3::ZERO),
        (KeyCode::Digit2, Scene::Hover, Vec3::ZERO),
        (KeyCode::Digit3, Scene::Boost, Vec3::ZERO),
        (KeyCode::Digit4, Scene::Charge, Vec3::ZERO),
        (KeyCode::Digit5, Scene::Barrage, Vec3::ZERO),
        (KeyCode::Space, Scene::Launch, Vec3::new(0.0, 0.0, 330.0)),
    ] {
        if input.just_pressed(key) {
            let damage = stage.damage;
            *stage = Stage::new(scene, home).damaged(damage);
        }
    }
    if input.pressed(KeyCode::BracketRight) {
        stage.damage = (stage.damage + 0.006).min(1.0);
    }
    if input.pressed(KeyCode::BracketLeft) {
        stage.damage = (stage.damage - 0.006).max(0.0);
    }
}

/// With a window, time runs on its own. The launch flies the camera; everything else leaves it to you.
fn play(
    time: Res<Time>,
    job: Option<Res<Job>>,
    mut stage: ResMut<Stage>,
    mut fx: ResMut<Fx>,
    mut mech: Query<&mut Mech, Without<Extra>>,
    mut extra: Query<&mut Mech, With<Extra>>,
    mut camera: Single<(&mut Transform, &mut Projection), With<Camera3d>>,
    mut spare: Local<f32>,
) {
    let (Ok(mut m), None) = (mech.single_mut(), job) else { return };
    *spare = (*spare + time.delta_secs()).min(0.1);
    while *spare >= STEP {
        *spare -= STEP;
        stage.step(&mut m, &mut fx);
        if let Ok(mut e) = extra.single_mut() {
            e.at = Vec3::new(38.0, 0.0, -60.0);
            e.turn = Quat::from_rotation_y(2.6);
            e.step(STEP);
        }
    }
    stage.draw(&m, &mut fx);
    if stage.scene == Scene::Launch {
        let (eye, at, lens) = stage.camera(&m);
        *camera.0 = Transform::from_translation(eye).looking_at(at, Vec3::Y);
        if let Projection::Perspective(p) = &mut *camera.1 {
            p.fov = lens.to_radians();
        }
        if stage.t > LENGTH {
            let home = Vec3::new(0.0, 0.0, 330.0);
            let damage = stage.damage;
            *stage = Stage::new(Scene::Launch, home).damaged(damage);
            m.at = home;
        }
    }
}

/// Without a window: wait until everything is loaded, run to the moment wanted, draw, save, leave.
fn record(
    mut commands: Commands,
    job: Option<ResMut<Job>>,
    built: Option<Res<Built>>,
    mut stage: ResMut<Stage>,
    mut fx: ResMut<Fx>,
    mut mech: Query<&mut Mech, Without<Extra>>,
    mut extra: Query<&mut Mech, With<Extra>>,
    mut camera: Single<(&mut Transform, &mut Projection), With<Camera3d>>,
    mut exit: MessageWriter<AppExit>,
) {
    let (Some(mut job), Some(_)) = (job, built) else { return };
    if job.name.starts_with("range") || job.name.starts_with("sliced") {
        return;
    }
    let Ok(mut m) = mech.single_mut() else { return };
    let mut look = |eye: Vec3, at: Vec3, lens: f32| {
        *camera.0 = Transform::from_translation(eye).looking_at(at, Vec3::Y);
        if let Projection::Perspective(p) = &mut *camera.1 {
            p.fov = lens.to_radians();
        }
    };
    if job.name == "clip" {
        let total = (LENGTH * 30.0) as u32;
        // A few frames first, so textures and pipelines are in place before anything is kept.
        if job.warm < 4 {
            job.warm += 1;
        } else if job.frame < total {
            stage.step(&mut m, &mut fx);
            stage.step(&mut m, &mut fx);
            job.frame += 1;
        }
        stage.draw(&m, &mut fx);
        let (eye, at, lens) = stage.camera(&m);
        look(eye, at, lens);
        if job.warm >= 4 && job.asked < job.frame {
            job.asked = job.frame;
            commands
                .spawn(Screenshot::image(job.image.clone()))
                .observe(save_to_disk(format!("{}/{:04}.jpg", job.out, job.frame)));
        } else if job.asked == total {
            job.warm += 1;
            if job.warm > 12 {
                exit.write(AppExit::Success);
            }
        }
        return;
    }

    if job.warm == 0 {
        pose(scene(&job.name), &mut stage, &mut m, &mut fx, extra.single_mut().ok());
        if !paints::row(&job.name).is_empty() {
            paints::line_up(&job.name, std::iter::once(m.reborrow()).chain(extra.iter_mut()));
        }
    }
    job.warm += 1;
    stage.draw(&m, &mut fx);
    let (eye, at, lens) = view(scene(&job.name), &stage, &m);
    look(eye, at, lens);
    if job.warm == 5 {
        commands.spawn(Screenshot::image(job.image.clone())).observe(save_to_disk(job.out.clone()));
    }
    if job.warm > 9 {
        exit.write(AppExit::Success);
    }
}

fn run(stage: &mut Stage, m: &mut Mech, fx: &mut Fx, until: f32) {
    while stage.t < until {
        stage.step(m, fx);
        if stage.scene == Scene::Barrage {
            // Missiles are drawn as they fly, and what they hit goes off as they are drawn.
            stage.draw(m, fx);
            fx.forget();
        }
    }
}

/// The name of a picture without what is worn in it.
fn scene(name: &str) -> &str {
    if worn_by(name) == Extras::default() { name } else { name.rsplit_once('-').map_or(name, |(scene, _)| scene) }
}

fn pose(name: &str, stage: &mut Stage, m: &mut Mech, fx: &mut Fx, extra: Option<Mut<Mech>>) {
    let home = Vec3::ZERO;
    match name {
        "hero" => {
            *stage = Stage::new(Scene::Stand, home);
            m.turn = Quat::from_rotation_y(2.55);
        }
        "back" => {
            *stage = Stage::new(Scene::Hover, home);
        }
        "boost" => {
            *stage = Stage::new(Scene::Boost, home);
        }
        "charge" => *stage = Stage::new(Scene::Charge, home),
        "barrage" => *stage = Stage::new(Scene::Barrage, home + Vec3::Z * 40.0),
        _ if ideas::known(name) || place_of(name) != Place::Colony => {
            let (scene, home, target) = ideas::act(name);
            *stage = Stage::new(scene, home);
            stage.target = target;
            m.at = home;
        }
        "wear" => {
            *stage = Stage::new(Scene::Stand, home);
            stage.damage = 0.62;
            m.turn = Quat::from_rotation_y(2.75);
        }
        _ => {}
    }
    let until = match name {
        "launch1" => 3.4,
        "launch2" => 3.68,
        "launch3" => 4.6,
        "land" => 7.95,
        "barrage" => 3.2,
        "vista" | "hero" | "duel" => 0.6,
        _ if stage.scene == Scene::Barrage => 3.2,
        _ => 2.4,
    };
    run(stage, m, fx, until);
    if name.starts_with("great") {
        (m.drive.aim, m.drive.open) = if name == "great-carried" { (0.0, 0.0) } else { (1.0, 1.0) };
        m.drive.great = Some(Vec3::NEG_Z);
        (0..240).for_each(|_| m.step(STEP));
    }
    if cast::look(name).is_some() {
        cast::pose(name, m);
    }
    if let Some(mut e) = extra {
        match name {
            "wear" => {
                e.at = Vec3::new(15.0, 0.0, 0.0);
                e.turn = m.turn;
            }
            "barrage" => {
                e.at = stage.target - Vec3::Y * 9.0;
                e.turn = Quat::from_rotation_y(2.9);
                e.grounded = false;
                e.drive.hover = 1.0;
                e.drive.damage = 0.5;
            }
            _ if ideas::known(name) || place_of(name) != Place::Colony => {
                e.at = stage.target - Vec3::Y * 9.0;
                e.turn = Quat::from_rotation_y(2.9);
                e.grounded = false;
                e.drive.boost = 1.0;
                e.drive.thrust = 0.8;
            }
            _ => {
                e.at = Vec3::new(-16.0, 0.0, -46.0);
                e.turn = Quat::from_rotation_y(-2.9);
            }
        }
        for _ in 0..200 {
            e.step(STEP);
        }
    }
}

fn view(name: &str, stage: &Stage, m: &Mech) -> (Vec3, Vec3, f32) {
    match name {
        "hero" => (Vec3::new(-9.0, 3.2, 27.0), Vec3::new(1.6, 10.2, 0.0), 44.0),
        "back" => (m.at + Vec3::new(9.0, 11.0, 25.0), m.at + Vec3::new(0.5, 9.0, 0.0), 44.0),
        "boost" => (m.at + Vec3::new(-17.0, 7.0, 25.0), m.at + Vec3::new(0.0, 7.0, 3.0), 50.0),
        "charge" => (Vec3::new(17.0, 4.0, 23.0), Vec3::new(0.0, 7.0, 0.0), 46.0),
        "barrage" => (m.at + Vec3::new(15.0, 10.0, 34.0), m.at + Vec3::new(4.0, 16.0, -60.0), 58.0),
        "vista" => (Vec3::new(-40.0, 34.0, 78.0), Vec3::new(60.0, 74.0, -200.0), 66.0),
        "wear" => (Vec3::new(4.5, 6.5, 31.0), Vec3::new(7.4, 9.2, 0.0), 40.0),
        "great" => (m.at + Vec3::new(17.0, 7.0, -24.0), m.at + Vec3::new(1.0, 9.0, -5.0), 46.0),
        "great-left" => (m.at + Vec3::new(-20.0, 13.0, -16.0), m.at + Vec3::new(0.0, 9.0, -4.0), 46.0),
        "great-above" => (m.at + Vec3::new(3.0, 34.0, -9.0), m.at + Vec3::new(1.0, 9.0, -5.0), 46.0),
        "great-behind" => (m.at + Vec3::new(9.0, 15.0, 24.0), m.at + Vec3::new(1.5, 10.0, -8.0), 46.0),
        "great-carried" => (m.at + Vec3::new(-13.0, 6.0, -26.0), m.at + Vec3::new(0.5, 8.5, -3.0), 46.0),
        "duel" => (Vec3::new(-13.0, 9.0, 27.0), Vec3::new(1.0, 10.0, -40.0), 44.0),
        _ if ideas::known(name) || place_of(name) != Place::Colony => ideas::view(name, m.at),
        _ if cast::look(name).is_some() => cast::view(name, m.at),
        _ if !paints::row(name).is_empty() => paints::view(paints::row(name).len()),
        _ => stage.camera(m),
    }
}

/// Moves the drawn parts to their joints and tells their shaders how they are doing.
fn place(
    mechs: Query<(&Mech, Has<Extra>)>,
    mut parts: Query<&mut Transform, (Without<Camera3d>, Without<EngineLight>)>,
    children: Query<&Children>,
    mut tags: Query<&mut MeshTag>,
    mut light: Query<(&mut PointLight, &mut Transform), (With<EngineLight>, Without<Camera3d>)>,
) {
    for (m, extra) in &mechs {
        for (name, e, t) in m.placed() {
            if let Ok(mut at) = parts.get_mut(e) {
                *at = t;
            }
            let tag = m.tag(name);
            for c in children.get(e).into_iter().flatten() {
                if let Ok(mut g) = tags.get_mut(*c)
                    && g.value != tag
                {
                    g.value = tag;
                }
            }
        }
        if !extra && let Ok((mut l, mut t)) = light.single_mut() {
            let [(a, w, _), (b, ..)] = m.exhausts();
            t.translation = (a + b) / 2.0 + w * 2.5;
            l.intensity = 2.6e7 * m.drive.thrust.max(m.drive.charge * 0.6).powi(2);
            // Charging burns blue white; the flame itself is orange.
            let c = m.drive.charge * (1.0 - m.drive.thrust).max(0.0);
            l.color = Color::srgb(1.0 - 0.35 * c, 0.6 + 0.2 * c, 0.32 + 0.68 * c);
        }
    }
}

fn readout(
    text: Query<&mut Text>,
    stats: Option<Res<DiagnosticsStore>>,
    stage: Res<Stage>,
    mut worst: Local<Vec<f32>>,
    time: Res<Time>,
) {
    let (Some(stats), mut text) = (stats, text) else { return };
    let Ok(mut text) = text.single_mut() else { return };
    worst.push(time.delta_secs() * 1000.0);
    if worst.len() > 600 {
        worst.remove(0);
    }
    let mut sorted = worst.clone();
    sorted.sort_by(f32::total_cmp);
    let p99 = sorted[(sorted.len() * 99 / 100).min(sorted.len() - 1)];
    let fps = stats.get(&FrameTimeDiagnosticsPlugin::FPS).and_then(|d| d.smoothed()).unwrap_or(0.0);
    text.0 = format!(
        "{fps:.0} fps, p99 frame {p99:.1} ms\n1 stand  2 hover  3 boost  4 charge  5 barrage  Space charged launch\n[ ] damage {:.0}%\ndrag to move, right-drag to turn, wheel to zoom",
        stage.damage * 100.0
    );
}
