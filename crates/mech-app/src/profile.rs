//! `--profile`: says what a frame's time goes on. It plays the scripted run and a fight one tick a
//! frame, and stops at a few heavy moments. Each is held still and drawn over and over: first as
//! it is, then with one thing at a time left out. The time that saves is what the thing costs.
//!
//! That works on any graphics card. One that can time its own steps (Vulkan and DirectX, not
//! Apple's) also says what each step of drawing took.

use crate::camera::ChaseCamera;
use crate::combat::{Batch, Combat};
use crate::frame_stats::Summary;
use crate::light::Piece;
use crate::offscreen::{Offscreen, Waited};
use crate::one_pass::OnePass;
use crate::resolution::{Backdrop, Resolution};
use crate::screen::in_one_go;
use crate::sim::{Happened, PLAYER, Shown, Sim};
use crate::view_tuning::ViewTuning;
use crate::{Options, loading::Loading};
use bevy::camera::visibility::RenderLayers;
use bevy::core_pipeline::prepass::DepthPrepass;
use bevy::diagnostic::DiagnosticsStore;
use bevy::ecs::query::QueryFilter;
use bevy::image::ImageSampler;
use bevy::light::{
    CascadeShadowConfig, CascadeShadowConfigBuilder, DirectionalLightShadowMap, EnvironmentMapLight, ShadowFilteringMethod,
};
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy::render::camera::CameraRenderGraph;
use bevy::render::diagnostic::RenderDiagnosticsPlugin;
use bevy::render::mesh::{RenderMesh, RenderMeshBufferInfo};
use bevy::render::render_asset::RenderAssets;
use bevy::render::render_resource::{TextureFormat, WgpuFeatures};
use bevy::render::renderer::{RenderAdapter, RenderDevice};
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::render::{ExtractSchedule, MainWorld, RenderApp};
use bevy::time::TimeUpdateStrategy;
use mech_art::cloak::ClothMaterial;
use mech_art::fx::FxMesh;
use mech_art::places::Column;
use mech_art::places::hearthside::{FlurryMaterial, SnowMaterial};
use mech_art::places::tether::TetherMaterial;
use mech_art::scars::Scars;
use mech_art::shadows::Caster;
use mech_art::surfaces::{BattleMaterial, ColonyMaterial, FrostMaterial};
use mech_sim::{Event, EventKind, PropKind};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write;
use std::time::Duration;
use web_time::Instant;

/// The size drawn when nothing says otherwise: a 14 inch MacBook Pro's screen.
pub const SIZE: UVec2 = UVec2::new(3024, 1890);
/// The tick the run ends at.
const END: u32 = 1_800;
/// Frames drawn after a change before any is timed. What the card says of its steps comes late.
const SETTLE: u32 = 7;
/// How often it goes through all it leaves out. A machine that is slow for a second is slow for one
/// round of a few rows then, and not for all there is of one row.
const ROUNDS: u32 = 3;
/// How long each held picture is timed for in a round, and the fewest frames of it.
const HELD: Duration = Duration::from_millis(160);
const FEWEST: usize = 14;

/// Something set off for the profile alone, near the camera, where it costs the most.
#[derive(Clone, Copy, PartialEq)]
enum Staged {
    Nothing,
    /// The tank that goes up, and how far ahead of the camera.
    Tank(f32),
    /// The player's own mech, as if it were destroyed.
    Mech,
}

/// A moment to hold still: its name, its tick, and what is set off how many ticks before.
struct Scene(&'static str, u32, Staged, u32);

const SCENES: [Scene; 5] = [
    Scene("standing", 40, Staged::Nothing, 0),
    Scene("launch", 516, Staged::Nothing, 0),
    Scene("fight", 1_310, Staged::Nothing, 0),
    Scene("tank", 1_400, Staged::Tank(70.0), 14),
    Scene("destroyed", 1_600, Staged::Mech, 14),
];

/// What can be left out of a picture, or made simpler.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Cut {
    Nothing,
    Shadows,
    ShadowEdges,
    ShadowMap,
    Smoothing,
    LessSmoothing,
    DepthFirst,
    TwoPasses,
    Bloom,
    Shots,
    Flames,
    Scars,
    SkyLight,
    Haze,
    Lamps,
    BlastLight,
    Rays,
    BentAir,
    SpeedBlur,
    Lens,
    Background,
    FillLights,
    Shading,
    Bumps,
    SlantedTextures,
    Buildings,
    Mechs,
    LightMechs,
    Snow,
    Flakes,
    Words,
    Screen,
    CopiedScreen,
    HalfPixels,
    QuarterPixels,
    FewPixels,
    Everything,
    /// All but a hundredth of the pixels, and one thing more.
    Few(Part),
}

/// What takes work before there is a pixel of it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Part {
    Shadows,
    /// The shadows of mechs, and those of everything else.
    MechShadows,
    OtherShadows,
    /// A layer of shadows less, and only the one furthest out.
    ThreeLayers,
    OneLayer,
    Buildings,
    Mechs,
    Effects,
    All,
    /// All of that, and the picture isn't put on the screen either.
    Screen,
}

const CUTS: [(Cut, &str); 48] = [
    (Cut::Nothing, "as it is"),
    (Cut::Shadows, "no shadows"),
    (Cut::ShadowEdges, "shadows with plain edges"),
    (Cut::ShadowMap, "shadows half as sharp"),
    (Cut::Smoothing, "no edge smoothing (MSAA)"),
    (Cut::LessSmoothing, "half the edge smoothing"),
    (Cut::DepthFirst, "depth drawn first, or not if it is"),
    (Cut::TwoPasses, "solid and see-through drawn apart"),
    (Cut::Bloom, "no bloom"),
    (Cut::Shots, "no shots, smoke, explosions"),
    (Cut::Flames, "no engine flames, dust, fire"),
    (Cut::Scars, "no scars"),
    (Cut::SkyLight, "no light from the sky"),
    (Cut::Haze, "no haze"),
    (Cut::Lamps, "no lamps and flashes"),
    // Nothing changes with these unless `--set` has switched them on.
    (Cut::BlastLight, "no light from blasts and shots"),
    (Cut::Rays, "no rays of light"),
    (Cut::BentAir, "no bent air"),
    (Cut::SpeedBlur, "no speed blur"),
    (Cut::Lens, "none of those four"),
    (Cut::Background, "nothing going on far off"),
    (Cut::FillLights, "the sun as the only far light"),
    (Cut::Shading, "buildings without shading"),
    (Cut::Bumps, "no normal maps"),
    (Cut::SlantedTextures, "textures less sharp at a slant"),
    (Cut::Buildings, "no buildings, deck, props"),
    (Cut::Mechs, "no mechs"),
    (Cut::LightMechs, "no light mechs"),
    (Cut::Snow, "no deep snow on the ground"),
    (Cut::Flakes, "no flakes in the air"),
    (Cut::Words, "no readouts"),
    (Cut::Screen, "not stretched over the screen"),
    (Cut::CopiedScreen, "copied to the screen"),
    (Cut::HalfPixels, "half the pixels"),
    (Cut::QuarterPixels, "a quarter of the pixels"),
    // What is left is hardly pixels any more: triangles, shadows and the processor's work.
    (Cut::FewPixels, "a hundredth of the pixels"),
    (Cut::Few(Part::Shadows), "  and no shadows"),
    (Cut::Few(Part::MechShadows), "  and no shadows of mechs"),
    (Cut::Few(Part::OtherShadows), "  and no shadows but those of mechs"),
    (Cut::Few(Part::ThreeLayers), "  and three layers of shadows"),
    (Cut::Few(Part::OneLayer), "  and one layer of shadows"),
    (Cut::Few(Part::Buildings), "  and no buildings, deck, props"),
    (Cut::Few(Part::Mechs), "  and no mechs"),
    (Cut::Few(Part::Effects), "  and no effects"),
    (Cut::Few(Part::All), "  and nothing but the sky"),
    (Cut::Few(Part::Screen), "  and not even the screen"),
    (Cut::Everything, "nothing but the sky"),
    // How far this is from the first row is how much the rest can be trusted.
    (Cut::Nothing, "as it is, again"),
];

type Undo = Box<dyn FnOnce(&mut World) + Send + Sync>;
/// Milliseconds for each step the graphics card took.
type Steps = BTreeMap<String, f64>;

/// One held picture's times, of all rounds, and what each step added up to in how many frames.
#[derive(Default)]
struct Held {
    times: Vec<Duration>,
    steps: BTreeMap<String, (f64, u32)>,
}

#[derive(Default)]
enum Stage {
    #[default]
    Loading,
    Playing,
    /// Frames drawn in a row since the last change with nothing left to prepare.
    Settling(u32),
    Timing,
    Done,
}

#[derive(Resource, Default)]
struct Profile {
    stage: Stage,
    scene: usize,
    cut: usize,
    round: u32,
    staged: bool,
    undo: Vec<Undo>,
    last: Option<Instant>,
    /// How long the game's own part of the last frame took.
    own: Duration,
    times: Vec<Duration>,
    held: Vec<Vec<Held>>,
    /// What there is to draw in each scene.
    counts: Vec<String>,
    /// Each frame of the run between the held moments.
    run: Vec<(u32, Duration, Steps)>,
}

pub fn plugin(app: &mut App) {
    if app.world().resource::<Options>().profile {
        app.add_plugins(RenderDiagnosticsPlugin)
            .init_resource::<Profile>()
            .init_resource::<Triangles>()
            .add_systems(First, turn)
            .add_systems(Last, note);
        app.sub_app_mut(RenderApp).add_systems(ExtractSchedule, triangles);
    }
}

/// How many triangles each shape has. Only the drawing half of Bevy still knows once it is loaded.
#[derive(Resource, Default)]
struct Triangles(HashMap<AssetId<Mesh>, u32>);

fn triangles(mut main: ResMut<MainWorld>, meshes: Res<RenderAssets<RenderMesh>>) {
    let mut known = main.resource_mut::<Triangles>();
    if meshes.iter().count() != known.0.len() {
        let of = |mesh: &RenderMesh| match mesh.buffer_info {
            RenderMeshBufferInfo::Indexed { count, .. } => count / 3,
            RenderMeshBufferInfo::NonIndexed => mesh.vertex_count / 3,
        };
        known.0 = meshes.iter().map(|(id, mesh)| (id, of(mesh))).collect();
    }
}

fn note(mut profile: ResMut<Profile>) {
    profile.own = profile.last.map_or(Duration::ZERO, |began| began.elapsed());
}

/// Between two frames. Before the next one and not after the last, because Bevy works out what is
/// seen late in a frame: a light switched on after that would be drawn with nothing in its shadows.
fn turn(world: &mut World) {
    world.resource_scope(|world, mut profile: Mut<Profile>| {
        let now = Instant::now();
        let own = profile.own;
        let took = profile.last.replace(now).map_or(Duration::ZERO, |last| now - last);
        profile.advance(world, took, own);
        // What was done between frames is not part of one.
        profile.last = Some(Instant::now());
    });
}

/// `true` lets the next frame play one tick, however long it takes to draw.
fn play(world: &mut World, on: bool) {
    let one = if on { TimeUpdateStrategy::FixedTimesteps(1) } else { TimeUpdateStrategy::ManualDuration(Duration::ZERO) };
    world.insert_resource(one);
}

const OWN: &str = "(processor) the game's own work";
const WAITED: &str = "(processor) waiting for the card";

/// What the last frame's time went on: `own` is the game's part of it, before drawing.
fn steps_now(world: &World, own: Duration) -> Steps {
    let measured = world.resource::<DiagnosticsStore>();
    let steps = measured.iter().filter_map(|one| {
        let step = one.path().as_str().strip_suffix("/elapsed_gpu")?.trim_start_matches("render/");
        let last = one.measurement()?;
        // A step that is no longer taken keeps its last value for ever.
        (last.time.elapsed() < Duration::from_secs(1)).then(|| (step.to_string(), last.value))
    });
    let mut steps: Steps = steps.collect();
    steps.insert(OWN.into(), own.as_secs_f64() * 1000.0);
    steps.insert(WAITED.into(), world.resource::<Waited>().ms());
    steps
}

impl Profile {
    fn advance(&mut self, world: &mut World, took: Duration, own: Duration) {
        let tick = world.resource::<Sim>().world.tick;
        match self.stage {
            Stage::Loading => {
                if world.resource::<Loading>().ready {
                    println!("profile: playing");
                    play(world, true);
                    self.stage = Stage::Playing;
                }
            }
            Stage::Playing => {
                self.run.push((tick, took, steps_now(world, own)));
                let later = world.resource::<Options>().profile_later;
                let Some(Scene(_, at, staged, before)) = SCENES.get(self.scene) else {
                    if tick >= END + later {
                        self.stage = Stage::Done;
                        self.finish(world);
                    }
                    return;
                };
                if !self.staged && tick + before >= at + later {
                    self.staged = true;
                    set_off(world, *staged);
                }
                if tick >= at + later {
                    play(world, false);
                    self.held.push(CUTS.iter().map(|_| Held::default()).collect());
                    let count = count(world);
                    println!("profile: {}, {count}", SCENES[self.scene].0);
                    self.counts.push(count);
                    self.picture(world, SCENES[self.scene].0);
                    self.stage = Stage::Settling(0);
                }
            }
            Stage::Settling(quiet) => {
                let quiet = if world.resource::<Loading>().waiting() == 0 { quiet + 1 } else { 0 };
                self.stage = if quiet >= SETTLE { Stage::Timing } else { Stage::Settling(quiet) };
            }
            Stage::Timing => {
                self.times.push(took);
                for (step, took) in steps_now(world, own) {
                    let sum = self.held[self.scene][self.cut].steps.entry(step).or_default();
                    *sum = (sum.0 + took, sum.1 + 1);
                }
                if self.times.len() < FEWEST || self.times.iter().sum::<Duration>() < HELD {
                    return;
                }
                self.next_cut(world);
            }
            Stage::Done => {}
        }
    }

    /// Notes down one held picture, puts back what it left out, and leaves out the next thing.
    fn next_cut(&mut self, world: &mut World) {
        self.held[self.scene][self.cut].times.append(&mut self.times);
        for undo in self.undo.drain(..).rev() {
            undo(world);
        }
        self.cut += 1;
        if self.cut == CUTS.len() && self.round + 1 < ROUNDS {
            (self.cut, self.round) = (0, self.round + 1);
        }
        if let Some((cut, _)) = CUTS.get(self.cut) {
            println!("profile: {}", CUTS[self.cut].1);
            leave_out(world, *cut, &mut self.undo);
            self.stage = Stage::Settling(0);
            return;
        }
        println!("profile: timed \"{}\"", SCENES[self.scene].0);
        (self.cut, self.round, self.staged) = (0, 0, false);
        self.scene += 1;
        play(world, true);
        self.stage = Stage::Playing;
    }

    /// With `--shots`, saves what is being held, to see that it is the moment it should be.
    fn picture(&self, world: &mut World, name: &str) {
        let Some(folder) = world.resource::<Options>().shots.clone() else { return };
        let picture = Screenshot::image(world.resource::<Offscreen>().image.clone());
        world.spawn(picture).observe(save_to_disk(folder.join(format!("{name}.png"))));
    }

    fn finish(&self, world: &mut World) {
        let size = world.resource::<Offscreen>().size;
        let sim = world.resource::<Sim>();
        let of =
            if sim.world.battle.is_some() { format!("a battle in {}", sim.place().name()) } else { sim.place().name().into() };
        let report = self.report(&of, size, world.resource::<Resolution>().size);
        println!("{report}");
        let file = format!("logs/profile-{}x{}", size.x, size.y);
        let saved = std::fs::create_dir_all("logs")
            .and_then(|()| std::fs::write(format!("{file}.txt"), &report))
            .and_then(|()| std::fs::write(format!("{file}-ticks.csv"), self.ticks()));
        if let Err(why) = saved {
            eprintln!("could not save {file}: {why}");
        }
        world.write_message(AppExit::Success);
    }

    fn report(&self, of: &str, size: UVec2, drawn: UVec2) -> String {
        let mut out = format!("==== profile of {of} at {}x{}, the fight drawn at {}x{} ====\n", size.x, size.y, drawn.x, drawn.y);
        let times: Vec<_> = self.run.iter().map(|(_, took, _)| *took).collect();
        let _ = writeln!(out, "whole run: {}", Summary::of(&times));
        let mut worst: Vec<_> = self.run.iter().collect();
        worst.sort_by_key(|frame| std::cmp::Reverse(frame.1));
        // One of each tenth of a second, and what it went on.
        let mut seen = Vec::new();
        worst.retain(|(tick, ..)| {
            seen.iter().all(|other: &u32| other.abs_diff(*tick) > 6) && {
                seen.push(*tick);
                true
            }
        });
        let _ = writeln!(out, "slowest ticks, ms, and their dearest steps:");
        for (tick, took, steps) in worst.iter().take(8) {
            let mut steps: Vec<_> = steps.iter().collect();
            steps.sort_by(|a, b| b.1.total_cmp(a.1));
            let steps = steps.iter().take(5).map(|(step, ms)| format!("{step} {ms:.1}"));
            let _ = writeln!(out, "  {tick}: {:.1} ({})", took.as_secs_f64() * 1000.0, steps.collect::<Vec<_>>().join(", "));
        }
        let names: String = SCENES.iter().map(|scene| format!("{:>11}", scene.0)).collect();
        let _ = writeln!(out, "\n{:<32}{names}", "ms a frame");
        for (row, (_, name)) in CUTS.iter().enumerate() {
            let cells = self.held.iter().map(|scene| Summary::of(&scene[row].times).p50);
            let _ = writeln!(out, "{name:<32}{}", cells.map(|ms| format!("{ms:>11.2}")).collect::<String>());
        }
        // The rest of a frame is the processor's: working out what to draw, and saying so to the card.
        let _ = writeln!(out, "\n{:<32}{names}", "of that, the card's own time");
        for (row, (_, name)) in CUTS.iter().enumerate() {
            let cells = self.held.iter().map(|scene| scene[row].steps.get(WAITED).map_or(0.0, |(sum, n)| sum / f64::from(*n)));
            let _ = writeln!(out, "{name:<32}{}", cells.map(|ms| format!("{ms:>11.2}")).collect::<String>());
        }
        // Each step of each scene as it is, the dearest first.
        let mut steps: BTreeMap<&str, Vec<f64>> = BTreeMap::new();
        for (index, scene) in self.held.iter().enumerate() {
            for (step, (sum, frames)) in &scene[0].steps {
                steps.entry(step).or_insert_with(|| vec![0.0; self.held.len()])[index] = sum / f64::from(*frames);
            }
        }
        let mut steps: Vec<_> = steps.into_iter().filter(|(_, took)| took.iter().any(|ms| *ms >= 0.02)).collect();
        steps.sort_by(|a, b| b.1.iter().sum::<f64>().total_cmp(&a.1.iter().sum()));
        let _ = writeln!(out, "\n{:<32}{names}", "steps of a frame as it is, ms");
        for (step, took) in steps {
            let _ = writeln!(out, "{step:<32}{}", took.iter().map(|ms| format!("{ms:>11.2}")).collect::<String>());
        }
        let _ = writeln!(out, "\nwhat there is to draw, in sight of the camera or the sun:");
        for (scene, count) in SCENES.iter().zip(&self.counts) {
            let _ = writeln!(out, "  {}: {count}", scene.0);
        }
        out.push_str("==== end ====\n");
        out
    }

    fn ticks(&self) -> String {
        let mut names: Vec<&String> = self.run.iter().flat_map(|(.., steps)| steps.keys()).collect();
        names.sort_unstable();
        names.dedup();
        let mut out = String::from("tick,frame_ms");
        for name in &names {
            let _ = write!(out, ",{name}");
        }
        for (tick, took, steps) in &self.run {
            let _ = write!(out, "\n{tick},{:.2}", took.as_secs_f64() * 1000.0);
            for name in &names {
                let _ = write!(out, ",{:.3}", steps.get(*name).copied().unwrap_or(0.0));
            }
        }
        out.push('\n');
        out
    }
}

/// How many things are in sight, of how many shapes, and their triangles.
fn count(world: &mut World) -> String {
    let mut all = world.query::<(&Mesh3d, &ViewVisibility, Has<MeshMaterial3d<BattleMaterial>>)>();
    let triangles = &world.resource::<Triangles>().0;
    let [mut mechs, mut rest] = [(0, 0); 2];
    let mut shapes = HashSet::new();
    for (mesh, _, mech) in all.iter(world).filter(|(_, seen, _)| seen.get()) {
        let sum = if mech { &mut mechs } else { &mut rest };
        sum.0 += 1;
        sum.1 += triangles.get(&mesh.id()).copied().unwrap_or(0) as usize;
        shapes.insert(mesh.id());
    }
    format!(
        "{} pieces of mechs with {} thousand triangles, {} other things with {} thousand, {} shapes",
        mechs.0,
        mechs.1 / 1000,
        rest.0,
        rest.1 / 1000,
        shapes.len()
    )
}

/// Goes through the game's own effects, so that what is timed is what a player would see.
fn set_off(world: &mut World, staged: Staged) {
    match staged {
        Staged::Nothing => {}
        Staged::Mech => {
            world.write_message(Happened(Event { mech: PLAYER, kind: EventKind::Destroyed { by: 1 } }));
        }
        Staged::Tank(ahead) => {
            let mut camera = world.query_filtered::<&Transform, With<ChaseCamera>>();
            let Ok(camera) = camera.single(world) else { return };
            let forward = camera.forward().with_y(0.0).normalize_or(Vec3::NEG_Z);
            let floor = world.resource::<Shown>().player().position.y;
            let at = (camera.translation + forward * ahead).with_y(floor + 7.0);
            world.resource_mut::<Combat>().crumble(at, Vec3::splat(7.0), Vec3::ZERO, PropKind::Tank);
        }
    }
}

/// Puts numbers of the F2 panel at 0.
fn without(world: &mut World, names: &[&str], undo: &mut Vec<Undo>) {
    let mut set = world.resource_mut::<ViewTuning>();
    let before = set.clone();
    ViewTuning::PARAMS.iter().filter(|param| names.contains(&param.name)).for_each(|param| param.set(&mut set, 0.0));
    undo.push(Box::new(|world| world.insert_resource(before)));
}

fn leave_out(world: &mut World, cut: Cut, undo: &mut Vec<Undo>) {
    match cut {
        Cut::Nothing => {}
        Cut::Shadows => {
            for (entity, mut light) in world.query::<(Entity, &mut DirectionalLight)>().iter_mut(world) {
                if std::mem::take(&mut light.shadow_maps_enabled) {
                    undo.push(Box::new(move |world| {
                        if let Some(mut light) = world.get_mut::<DirectionalLight>(entity) {
                            light.shadow_maps_enabled = true;
                        }
                    }));
                }
            }
        }
        Cut::ShadowEdges => swap(world, ShadowFilteringMethod::Hardware2x2, undo),
        Cut::ShadowMap => {
            let size = std::mem::replace(&mut world.resource_mut::<DirectionalLightShadowMap>().size, 1024);
            undo.push(Box::new(move |world| world.resource_mut::<DirectionalLightShadowMap>().size = size));
        }
        Cut::Smoothing => swap(world, Msaa::Off, undo),
        Cut::LessSmoothing => {
            // Few cards can't, and it would end the program on those.
            let device = world.resource::<RenderDevice>().features();
            let format = world.resource::<RenderAdapter>().get_texture_format_features(TextureFormat::Rgba16Float);
            if device.contains(WgpuFeatures::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES) && format.flags.sample_count_supported(2) {
                swap(world, Msaa::Sample2, undo);
            } else {
                println!("profile: this card has no smoothing between none and all of it");
            }
        }
        Cut::DepthFirst => {
            let first = camera(world).is_some_and(|camera| world.get::<DepthPrepass>(camera).is_some());
            if first { take::<DepthPrepass>(world, undo) } else { swap(world, DepthPrepass, undo) }
        }
        Cut::TwoPasses => {
            world.insert_resource(OnePass(false));
            undo.push(Box::new(|world| world.insert_resource(OnePass(true))));
        }
        Cut::Bloom => take::<Bloom>(world, undo),
        Cut::Haze => take::<DistanceFog>(world, undo),
        Cut::SkyLight => take::<EnvironmentMapLight>(world, undo),
        Cut::Shots => hide::<With<Batch>>(world, undo),
        Cut::Flames => hide::<With<FxMesh>>(world, undo),
        Cut::Scars => {
            let lists = world.resource::<Scars>().lists();
            let empty = |image: &mut Image| {
                if let Some(data) = &mut image.data {
                    data.fill(0);
                }
            };
            change::<Image>(world, |id, _| lists.contains(&id), empty, undo);
        }
        Cut::Lamps => hide::<With<PointLight>>(world, undo),
        Cut::BlastLight => without(world, &["blast_light"], undo),
        Cut::Rays => without(world, &["light_rays"], undo),
        Cut::BentAir => without(world, &["bent_air"], undo),
        Cut::SpeedBlur => without(world, &["speed_blur"], undo),
        Cut::Lens => without(world, &["blast_light", "light_rays", "bent_air", "speed_blur"], undo),
        Cut::Background => without(world, &["background"], undo),
        Cut::FillLights => {
            let mut all = world.query::<(Entity, &DirectionalLight)>();
            let fill: Vec<_> = all.iter(world).filter(|(_, light)| !light.shadow_maps_enabled).map(|(e, _)| e).collect();
            hide_these(world, fill, undo);
        }
        Cut::Shading => {
            change::<ColonyMaterial>(world, |_, _| true, |material| material.base.unlit = true, undo);
        }
        Cut::Bumps => {
            change::<ColonyMaterial>(world, |_, _| true, |material| material.base.normal_map_texture = None, undo);
            change::<FrostMaterial>(world, |_, _| true, |material| material.base.normal_map_texture = None, undo);
            change::<BattleMaterial>(world, |_, _| true, |material| material.base.normal_map_texture = None, undo);
        }
        Cut::SlantedTextures => {
            fn slanted(image: &Image) -> bool {
                matches!(&image.sampler, ImageSampler::Descriptor(sampler) if sampler.anisotropy_clamp > LESS)
            }
            const LESS: u16 = 4;
            let how = |image: &mut Image| {
                if let ImageSampler::Descriptor(sampler) = &mut image.sampler {
                    sampler.anisotropy_clamp = LESS;
                }
            };
            change::<Image>(world, |_, image| image.data.is_some() && slanted(image), how, undo);
            // These hold on to the pictures as they were until they are made again.
            change::<ColonyMaterial>(world, |_, _| true, |_| (), undo);
            change::<FrostMaterial>(world, |_, _| true, |_| (), undo);
            change::<BattleMaterial>(world, |_, _| true, |_| (), undo);
        }
        Cut::Buildings => {
            type Stands = Or<(
                With<MeshMaterial3d<ColonyMaterial>>,
                With<MeshMaterial3d<FrostMaterial>>,
                With<MeshMaterial3d<TetherMaterial>>,
                With<Column>,
            )>;
            hide::<Stands>(world, undo);
            leave_out(world, Cut::Snow, undo);
        }
        Cut::Mechs => {
            hide::<Or<(With<MeshMaterial3d<BattleMaterial>>, With<MeshMaterial3d<ClothMaterial>>)>>(world, undo);
        }
        Cut::LightMechs => look_past::<With<Piece>>(world, undo),
        Cut::Snow => look_past::<With<MeshMaterial3d<SnowMaterial>>>(world, undo),
        Cut::Flakes => look_past::<With<MeshMaterial3d<FlurryMaterial>>>(world, undo),
        Cut::Words => hide::<(With<Node>, Without<ChildOf>, Without<Backdrop>)>(world, undo),
        Cut::Screen => {
            let screens: Vec<_> = world.query_filtered::<Entity, With<IsDefaultUiCamera>>().iter(world).collect();
            for screen in screens {
                let Some(mut camera) = world.get_mut::<Camera>(screen) else { continue };
                camera.is_active = false;
                undo.push(Box::new(move |world| {
                    if let Some(mut camera) = world.get_mut::<Camera>(screen) {
                        camera.is_active = true;
                    }
                }));
            }
        }
        Cut::CopiedScreen => {
            let mut steps = world.query_filtered::<&mut CameraRenderGraph, With<IsDefaultUiCamera>>();
            steps.iter_mut(world).for_each(|mut steps| *steps = in_one_go(false));
            undo.push(Box::new(move |world| steps.iter_mut(world).for_each(|mut steps| *steps = in_one_go(true))));
        }
        Cut::HalfPixels => shrink(world, 0.5_f32.sqrt(), undo),
        Cut::QuarterPixels => shrink(world, 0.5, undo),
        Cut::FewPixels => shrink(world, 0.1, undo),
        Cut::Few(part) => {
            leave_out(world, Cut::FewPixels, undo);
            let cuts: &[Cut] = match part {
                Part::Shadows => &[Cut::Shadows],
                Part::MechShadows | Part::OtherShadows => {
                    let casters = casters(world, part == Part::MechShadows);
                    hide_these(world, casters, undo);
                    &[]
                }
                Part::ThreeLayers => {
                    layers(world, 3, 60.0, undo);
                    &[]
                }
                Part::OneLayer => {
                    layers(world, 1, 1500.0, undo);
                    &[]
                }
                Part::Buildings => &[Cut::Buildings],
                Part::Mechs => &[Cut::Mechs],
                Part::Effects => &[Cut::Shots, Cut::Flames],
                Part::All => &[Cut::Everything],
                Part::Screen => &[Cut::Everything, Cut::Screen],
            };
            for cut in cuts {
                leave_out(world, *cut, undo);
            }
        }
        Cut::Everything => {
            for cut in [
                Cut::Shots,
                Cut::Flames,
                Cut::Buildings,
                Cut::Mechs,
                Cut::LightMechs,
                Cut::Flakes,
                Cut::Words,
                Cut::Shadows,
                Cut::Lamps,
            ] {
                leave_out(world, cut, undo);
            }
        }
    }
}

/// The shapes that cast the shadows of mechs, or those of everything else.
fn casters(world: &mut World, mechs: bool) -> Vec<Entity> {
    let mut parts = world.query_filtered::<&ChildOf, With<MeshMaterial3d<BattleMaterial>>>();
    let parts: HashSet<Entity> = parts.iter(world).map(|parent| parent.0).collect();
    let mut casters = world.query_filtered::<(Entity, &ChildOf), With<Caster>>();
    casters.iter(world).filter(|(_, parent)| parts.contains(&parent.0) == mechs).map(|(caster, _)| caster).collect()
}

/// Splits the sun's shadows into this many layers.
fn layers(world: &mut World, count: usize, first: f32, undo: &mut Vec<Undo>) {
    let new =
        CascadeShadowConfigBuilder { num_cascades: count, first_cascade_far_bound: first, maximum_distance: 1500.0, ..default() };
    for (sun, mut config) in world.query::<(Entity, &mut CascadeShadowConfig)>().iter_mut(world) {
        let was = std::mem::replace(&mut *config, new.build());
        undo.push(Box::new(move |world| {
            if let Some(mut config) = world.get_mut::<CascadeShadowConfig>(sun) {
                *config = was;
            }
        }));
    }
}

/// Changes the assets of a kind for now that `which` says yes to.
fn change<A: Asset + Clone>(
    world: &mut World,
    which: impl Fn(AssetId<A>, &A) -> bool,
    how: impl Fn(&mut A),
    undo: &mut Vec<Undo>,
) {
    let mut assets = world.resource_mut::<Assets<A>>();
    let was: Vec<_> = assets.iter().filter(|(id, asset)| which(*id, asset)).map(|(id, asset)| (id, asset.clone())).collect();
    for (id, asset) in &was {
        let mut asset = asset.clone();
        how(&mut asset);
        let _ = assets.insert(*id, asset);
    }
    undo.push(Box::new(move |world| {
        let mut assets = world.resource_mut::<Assets<A>>();
        for (id, asset) in was {
            let _ = assets.insert(id, asset);
        }
    }));
}

fn camera(world: &mut World) -> Option<Entity> {
    world.query_filtered::<Entity, With<ChaseCamera>>().single(world).ok()
}

/// Gives the camera another `C` for now.
fn swap<C: Component + Clone>(world: &mut World, with: C, undo: &mut Vec<Undo>) {
    let Some(camera) = camera(world) else { return };
    let was = world.get::<C>(camera).cloned();
    world.entity_mut(camera).insert(with);
    undo.push(Box::new(move |world| {
        match was {
            Some(was) => world.entity_mut(camera).insert(was),
            None => world.entity_mut(camera).remove::<C>(),
        };
    }));
}

/// Takes the camera's `C` away for now.
fn take<C: Component + Clone>(world: &mut World, undo: &mut Vec<Undo>) {
    let Some(camera) = camera(world) else { return };
    if let Some(was) = world.get::<C>(camera).cloned() {
        world.entity_mut(camera).remove::<C>();
        undo.push(Box::new(move |world| {
            world.entity_mut(camera).insert(was);
        }));
    }
}

fn hide<F: QueryFilter>(world: &mut World, undo: &mut Vec<Undo>) {
    let all = world.query_filtered::<Entity, F>().iter(world).collect();
    hide_these(world, all, undo);
}

fn hide_these(world: &mut World, all: Vec<Entity>, undo: &mut Vec<Undo>) {
    for entity in all {
        let Some(mut visibility) = world.get_mut::<Visibility>(entity) else { continue };
        let was = std::mem::replace(&mut *visibility, Visibility::Hidden);
        undo.push(Box::new(move |world| {
            if let Some(mut visibility) = world.get_mut::<Visibility>(entity) {
                *visibility = was;
            }
        }));
    }
}

/// For what is told anew in each frame whether it shows: puts it where no camera and no light looks.
fn look_past<F: QueryFilter>(world: &mut World, undo: &mut Vec<Undo>) {
    let mut pieces = world.query_filtered::<(Entity, Option<&RenderLayers>), F>();
    let all: Vec<_> = pieces.iter(world).map(|(piece, layers)| (piece, layers.cloned())).collect();
    for &(piece, _) in &all {
        world.entity_mut(piece).insert(RenderLayers::none());
    }
    undo.push(Box::new(move |world| {
        for (piece, layers) in all {
            let Ok(mut piece) = world.get_entity_mut(piece) else { continue };
            // What casts the shadows of light mechs has a layer of its own.
            match layers {
                Some(layers) => piece.insert(layers),
                None => piece.remove::<RenderLayers>(),
            };
        }
    }));
}

/// Draws the fight this much smaller on each side.
fn shrink(world: &mut World, share: f32, undo: &mut Vec<Undo>) {
    world.resource_mut::<Resolution>().less = Some(share);
    undo.push(Box::new(|world| world.resource_mut::<Resolution>().less = None));
}

/// The size the game was last played at, from its own log, or else [`SIZE`].
pub fn size_last_played(log: Option<&str>) -> UVec2 {
    let read = |line: &str| {
        let mut fields = line.split(',').skip(9);
        let size = UVec2::new(fields.next()?.parse().ok()?, fields.next()?.parse().ok()?);
        // A run without a window says nothing about this machine's screen, and has no vsync.
        (size.min_element() > 0 && fields.next()? == "true").then_some(size)
    };
    log.and_then(|log| log.lines().rev().find_map(read)).unwrap_or(SIZE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_size_is_the_last_one_played_in_a_window() {
        let log = "unix_time,version,part,seconds,frames,average_fps,p50_ms,p99_ms,max_ms,width,height,vsync\n\
            1,0.1.0,run,10.0,300,30.0,33.0,40.0,50.0,2940,1912,true\n\
            2,0.1.0,run,10.0,300,30.0,33.0,40.0,50.0,1920,1080,false\n";
        assert_eq!(size_last_played(Some(log)), UVec2::new(2940, 1912));
        assert_eq!(size_last_played(Some("nonsense\n1,2,3")), SIZE);
        assert_eq!(size_last_played(None), SIZE);
    }

    #[test]
    fn the_moments_come_in_order_and_before_the_end() {
        assert!(SCENES.is_sorted_by_key(|scene| scene.1));
        assert!(SCENES.iter().all(|Scene(_, at, _, before)| before < at && *at < END));
    }
}
