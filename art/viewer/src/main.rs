//! Shows the mech and the colony in Bevy.
//!
//!     cargo run --release                          look round it yourself
//!     cargo run --release -- shot <name> <file>    draw one still without a window
//!     cargo run --release -- clip <folder>         draw the charged launch, frame by frame

mod colony;
mod fx;
mod mech;
mod show;
mod sky;
mod surfaces;

use bevy::{
    anti_alias::smaa::Smaa,
    app::ScheduleRunnerPlugin,
    camera::{Hdr, RenderTarget},
    camera_controller::pan_orbit_camera::prelude::*,
    core_pipeline::tonemapping::Tonemapping,
    diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin},
    gltf::{Gltf, GltfMesh, GltfNode},
    light::{NotShadowCaster, NotShadowReceiver},
    mesh::MeshTag,
    platform::collections::HashMap,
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

use fx::{Fx, FxMaterial};
use mech::{Mech, Piece};
use show::{LENGTH, STEP, Scene, Stage};
use surfaces::{BattleMaterial, LIONFISH, Livery, RIVAL, Textures};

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

#[derive(Resource)]
struct Models {
    mech: Handle<Gltf>,
    colony: Handle<Gltf>,
    textures: Textures,
    built: bool,
}

/// A mech that only stands there, for scenes with two of them.
#[derive(Component)]
struct Extra;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let job = match args.first().map(String::as_str) {
        Some("shot") => Some((args[1].clone(), args[2].clone())),
        Some("clip") => Some(("clip".into(), args[1].clone())),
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
    app.add_plugins((
        MaterialPlugin::<BattleMaterial>::default(),
        MaterialPlugin::<sky::EarthMaterial>::default(),
        MaterialPlugin::<FxMaterial>::default(),
    ))
    .insert_resource(ClearColor(Color::BLACK))
    .init_resource::<Fx>()
    .insert_resource(Stage::new(Scene::Stand, Vec3::ZERO))
    .add_systems(Startup, (setup, sky::setup, fx::setup))
    .add_systems(Update, (sky::finish, build, (keys, play, record, place, sky::follow, fx::draw, readout).chain()))
    .run();
}

fn setup(mut commands: Commands, assets: Res<AssetServer>, mut images: ResMut<Assets<Image>>, job: Option<ResMut<Job>>) {
    commands.insert_resource(Models {
        mech: assets.load("models/mech.glb"),
        colony: assets.load("models/colony.glb"),
        textures: Textures::new(&assets),
        built: false,
    });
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
        let (w, h) = if job.name == "clip" { (1280, 720) } else { (1920, 1080) };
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

/// Puts the scene together once both models are in.
#[allow(clippy::too_many_arguments)]
fn build(
    mut commands: Commands,
    models: Option<ResMut<Models>>,
    gltfs: Res<Assets<Gltf>>,
    nodes: Res<Assets<GltfNode>>,
    gmeshes: Res<Assets<GltfMesh>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut standard: ResMut<Assets<StandardMaterial>>,
    mut battle: ResMut<Assets<BattleMaterial>>,
    mut stage: ResMut<Stage>,
    mut images: ResMut<Assets<Image>>,
    job: Option<Res<Job>>,
) {
    let Some(mut models) = models else { return };
    if models.built {
        return;
    }
    let (Some(mech), Some(colony)) = (gltfs.get(&models.mech), gltfs.get(&models.colony)) else { return };
    let textures = models.textures.all();
    if textures.iter().any(|h| images.get(h).is_none()) {
        return;
    }
    for h in &textures {
        sky::add_mips(&mut images.get_mut(h).expect("a loaded picture"));
    }
    models.built = true;

    let names = |g: &Gltf| -> HashMap<_, String> { g.named_materials.iter().map(|(n, h)| (h.id(), n.to_string())).collect() };
    // The normal maps need tangents, which the files leave out to stay small.
    for g in [mech, colony] {
        for h in g.meshes.iter().filter_map(|m| gmeshes.get(m)).flat_map(|m| &m.primitives) {
            if let Some(mut mesh) = meshes.get_mut(&h.mesh) {
                let _ = mesh.generate_tangents();
            }
        }
    }

    // The colony.
    let known = names(colony);
    let mut paints: HashMap<String, Handle<StandardMaterial>> = HashMap::default();
    for (name, place) in colony::layout() {
        let mesh = &gmeshes.get(&colony.named_meshes[name]).expect("a colony piece").primitives;
        for p in mesh {
            let slot = &known[&p.material.as_ref().expect("a named material").id()];
            let paint =
                paints.entry(slot.clone()).or_insert_with(|| standard.add(surfaces::colony(slot, &models.textures))).clone();
            let mut e = commands.spawn((Mesh3d(p.mesh.clone()), MeshMaterial3d(paint), place));
            if slot == "decal" || slot == "lamp" || name.starts_with("ring") || name.starts_with("deck") || name == "hub" {
                e.insert(NotShadowCaster);
            }
            if name.starts_with("ring") || name == "hub" || (name == "spoke" && place.translation.y > 700.0) {
                e.insert(NotShadowReceiver);
            }
        }
    }

    // The mechs.
    let known = names(mech);
    let mut spawn = |livery: &Livery, commands: &mut Commands| {
        let mut paints: HashMap<String, Handle<BattleMaterial>> = HashMap::default();
        let owner = commands.spawn_empty().id();
        let mut parent: HashMap<String, String> = HashMap::default();
        for (name, h) in &mech.named_nodes {
            for c in &nodes.get(h).expect("a node").children {
                parent.insert(nodes.get(c).expect("a node").name.clone(), name.to_string());
            }
        }
        let mut pieces = Vec::new();
        for (name, h) in &mech.named_nodes {
            let node = nodes.get(h).expect("a node");
            let part = commands.spawn((Transform::default(), Visibility::default())).id();
            if let Some(mesh) = node.mesh.as_ref().and_then(|m| gmeshes.get(m)) {
                for p in &mesh.primitives {
                    let slot = &known[&p.material.as_ref().expect("a named material").id()];
                    let paint = paints
                        .entry(slot.clone())
                        .or_insert_with(|| battle.add(surfaces::mech(slot, livery, &models.textures)))
                        .clone();
                    let mut e =
                        commands.spawn((Mesh3d(p.mesh.clone()), MeshMaterial3d(paint), MeshTag { value: 0 }, ChildOf(part)));
                    if slot == "decal" {
                        e.insert(NotShadowCaster);
                    }
                }
            }
            pieces.push(Piece {
                name: name.to_string(),
                parent: parent.get(&**name).cloned(),
                rest: node.transform.translation,
                entity: part,
            });
        }
        commands.entity(owner).insert(Mech::new(pieces));
        owner
    };
    spawn(&LIONFISH, &mut commands);
    let name = job.as_ref().map_or("", |j| j.name.as_str());
    if matches!(name, "" | "duel" | "wear" | "barrage") {
        let other = spawn(if name == "wear" { &LIONFISH } else { &RIVAL }, &mut commands);
        commands.entity(other).insert(Extra);
    }
    commands.spawn((
        PointLight { intensity: 0.0, range: 160.0, color: Color::srgb(1.0, 0.6, 0.32), radius: 1.0, ..default() },
        EngineLight,
    ));

    if name == "clip" || name.starts_with("launch") {
        *stage = Stage::new(Scene::Launch, Vec3::new(0.0, 0.0, 330.0));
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
#[allow(clippy::too_many_arguments)]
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
#[allow(clippy::too_many_arguments)]
fn record(
    mut commands: Commands,
    job: Option<ResMut<Job>>,
    models: Option<Res<Models>>,
    sky: Option<Res<sky::SkyImages>>,
    mut stage: ResMut<Stage>,
    mut fx: ResMut<Fx>,
    mut mech: Query<&mut Mech, Without<Extra>>,
    mut extra: Query<&mut Mech, With<Extra>>,
    mut camera: Single<(&mut Transform, &mut Projection), With<Camera3d>>,
    mut exit: MessageWriter<AppExit>,
) {
    let (Some(mut job), Some(models), Some(sky)) = (job, models, sky) else { return };
    let Ok(mut m) = mech.single_mut() else { return };
    let ready = models.built && sky.is_ready();
    if !ready {
        return;
    }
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
        pose(&job.name, &mut stage, &mut m, &mut fx, extra.single_mut().ok());
    }
    job.warm += 1;
    stage.draw(&m, &mut fx);
    let (eye, at, lens) = view(&job.name, &stage, &m);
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
        _ => 2.4,
    };
    run(stage, m, fx, until);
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
        "duel" => (Vec3::new(-13.0, 9.0, 27.0), Vec3::new(1.0, 10.0, -40.0), 44.0),
        _ => stage.camera(m),
    }
}

/// Moves the drawn parts to their joints and tells their shaders how they are doing.
#[allow(clippy::type_complexity)]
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
            let [(a, w), (b, _)] = m.exhausts();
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
