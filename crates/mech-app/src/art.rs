//! Draws the simulation with the detailed art: works out from each mech's state how its body and
//! engines should look, and sets off effects for what happens to it.
//!
//! Nothing here reaches back. Where a mech is, how it moves and how the camera follows are the
//! same as in the plain look.

use crate::Draw;
use crate::aces;
use crate::animate::{Engines, MechEngines};
use crate::background;
use crate::beacon;
use crate::camera::ChaseCamera;
use crate::candlemas;
use crate::carapace;
use crate::chain::Chains;
use crate::combat::{Combat, Sides, glowing};
use crate::cuts;
use crate::descent;
use crate::design::{Design, Designs, Paint, SIDES};
use crate::downpour;
use crate::editor::{Editor, Pose, Stage};
use crate::finish::Finish;
use crate::firebrand::swing_of;
use crate::fortress;
use crate::grab;
use crate::great_cannon;
use crate::greatsword;
use crate::halyard;
use crate::light;
use crate::limbs;
use crate::loading::Loading;
use crate::long_guns;
use crate::look::{Look, Style, art_shows};
use crate::menu;
use crate::outrush;
use crate::props_art;
use crate::rearguard;
use crate::rip;
use crate::sever::Severed;
use crate::sim::{CREW, Fight, Happened, PLAYER, Shown, ShownMech, Sim, vec3};
use crate::stakes;
use crate::view_tuning::ViewTuning;
use crate::wrecks;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::ecs::system::SystemParam;
use bevy::light::{EnvironmentMapLight, GeneratedEnvironmentMapLight};
use bevy::mesh::MeshTag;
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use mech_art::places::reentry::Retros;
use mech_art::voyage::Piece;
use mech_art::{
    ArtPlugin,
    aim::Burn,
    blade::{Slash, Swing},
    extras::Extras,
    four::{Belt, Ground},
    fx::{self, Burns, Fx, FxMaterial},
    impacts,
    kit::{Kit, ZONES},
    loose::{self, Loose},
    mantle::Mantle,
    marks::Marks,
    mech::{Drive, Jet, Manner, Mech as Body, PLACES},
    models::{self, Models, Rehearsal, Workshop, Worn},
    moves::{STEP, Spray},
    places::{self, Backdrop, Block, Column, Place, Scenery, drift, drum::Hole, forge},
    sky,
    surfaces::Livery,
};
use mech_sim::{
    Ace, Blow, CoreKind, EventKind, FixtureKind, Loadout, Reaping, Rig, Slot, Stance, Strike, Stuff, TICKS_PER_SECOND, Vow,
    Weapon,
};

/// The one parent of everything the art shows, so that one switch hides it all.
#[derive(Resource)]
pub struct Root(pub Entity);

/// A drawn mech, and which of the simulation's it is.
#[derive(Component)]
pub struct Drawn {
    pub mech: usize,
    act: Act,
    spray: Spray,
    /// It has stood in its place at least once.
    posed: bool,
    /// It has not been destroyed.
    pub present: bool,
}

impl Drawn {
    fn new(mech: usize) -> Self {
        Self { mech, act: Act::default(), spray: Spray::new(7 + mech as u32), posed: false, present: true }
    }
}

#[derive(Component)]
struct EngineLight(usize);

pub fn plugin(app: &mut App) {
    app.add_plugins(ArtPlugin)
        .init_resource::<Owed>()
        .init_resource::<Exhausts>()
        .init_resource::<SkyLight>()
        // After whatever may go to another place, or what stood in the last one would be drawn once more, with the
        // world of the next.
        .add_systems(PreUpdate, (move_on, bring_in).chain().after(menu::Working))
        .add_systems(Update, dress_camera.run_if(resource_changed::<Look>).before(Draw::Mech))
        .add_systems(Update, (keep_sky_light, end_rehearsal).run_if(art_shows))
        .add_systems(
            Update,
            (
                burn_on,
                rebuild,
                kindle,
                pose.run_if(not(menu::on_stage)),
                stand.run_if(menu::on_stage),
                limbs::tear,
                place,
                (blow, pull, pour, surge),
            )
                .chain()
                .in_set(Draw::Art)
                .run_if(resource_exists::<Root>),
        )
        .add_systems(
            Update,
            (sky::follow, flames, show_shots.run_if(crate::editor::open)).chain().in_set(Draw::Effects).run_if(art_shows),
        )
        // Whatever shines for this one frame has to be in by then, or it would flicker.
        .add_systems(Update, fx::draw.after(Draw::Effects).before(Draw::Hud).run_if(art_shows));
}

/// What the art calls a place of the simulation's.
pub fn art_of(place: mech_sim::Place) -> Place {
    match place {
        mech_sim::Place::Colony => Place::Colony,
        mech_sim::Place::Shipfall => Place::Shipfall,
        mech_sim::Place::Headlong => Place::Headlong,
        mech_sim::Place::Drum => Place::Drum,
        mech_sim::Place::Refinery => Place::Refinery,
        mech_sim::Place::Glacier => Place::Glacier,
        mech_sim::Place::Forge => Place::Forge,
        mech_sim::Place::Tether => Place::Tether,
        mech_sim::Place::FrozenSea => Place::FrozenSea,
        mech_sim::Place::Drift => Place::Drift,
        mech_sim::Place::Cape => Place::Cape,
        mech_sim::Place::Gravamen => Place::Gravamen,
        mech_sim::Place::Candlemas => Place::Candlemas,
        mech_sim::Place::Bulkhead => Place::Bulkhead,
        mech_sim::Place::Spaceport => Place::Spaceport,
        mech_sim::Place::Hearthside => Place::Hearthside,
        mech_sim::Place::Keelrest => Place::Keelrest,
        mech_sim::Place::Outskirts => Place::Outskirts,
        mech_sim::Place::Halyard => Place::Halyard,
        mech_sim::Place::Umbra => Place::Umbra,
        mech_sim::Place::Cantonment => Place::Cantonment,
        mech_sim::Place::Karman => Place::Karman,
        mech_sim::Place::Moorings => Place::Moorings,
    }
}

/// Clears the art away when the fight goes to another place, so that it is built anew.
fn move_on(
    mut commands: Commands,
    assets: Res<AssetServer>,
    sim: Res<Sim>,
    models: Option<ResMut<Models>>,
    root: Option<Res<Root>>,
    mut look: ResMut<Look>,
    mut light: ResMut<SkyLight>,
    mut loading: ResMut<Loading>,
    mut at: Local<Option<mech_sim::Place>>,
) {
    let from = at.replace(sim.place());
    if from.is_none() || from == *at {
        return;
    }
    if let Some(root) = root {
        commands.entity(root.0).despawn();
        commands.remove_resource::<Root>();
    }
    if let Some(mut models) = models {
        models.go_to(art_of(sim.place()).own(&assets));
    }
    *light = SkyLight::default();
    look.shown = Style::Plain;
    loading.again();
}

/// Loads the art when it is first wanted, puts it together, and shows it once it is ready.
fn bring_in(
    mut commands: Commands,
    assets: Res<AssetServer>,
    sim: Res<Sim>,
    designs: Res<Designs>,
    models: Option<ResMut<Models>>,
    root: Option<Res<Root>>,
    mut look: ResMut<Look>,
    mut visibility: Query<&mut Visibility>,
) {
    let wanted = look.wanted == Style::Art;
    if let Some(root) = &root
        && let Ok(mut visibility) = visibility.get_mut(root.0)
    {
        let now = if wanted { Visibility::Inherited } else { Visibility::Hidden };
        visibility.set_if_neq(now);
    }
    if !wanted || look.shown == Style::Art {
        return;
    }
    match (models, root) {
        (None, _) => models::load(&mut commands, &assets, art_of(sim.place()).own(&assets)),
        (Some(mut models), None) => {
            let crew = (0..CREW)
                .map(|mech| designs.of(sim.fight().role(mech)).0)
                .chain(aces::to_come(&sim).map(|guest| guest.design().kit()));
            // Counted, so that all of them are asked for and load at once.
            let late = crew.filter(|kit| !models.fetch(&assets, kit)).count();
            if late == 0 && models.is_ready() {
                commands.run_system_cached(build);
            }
        }
        (Some(models), Some(_)) if models.is_made() => look.shown = Style::Art,
        _ => {}
    }
}

fn build(
    mut commands: Commands,
    sim: Res<Sim>,
    designs: Res<Designs>,
    mut scenery: Scenery,
    mut effects: ResMut<Assets<FxMaterial>>,
    mut paints: ResMut<Assets<StandardMaterial>>,
    mut debris: ResMut<Loose>,
    mut mantle: ResMut<Mantle>,
) {
    // A little in each frame, and then this is asked for again.
    if !scenery.workshop.foresee_some(&needed(&designs, &sim)) {
        return;
    }
    let root = commands.spawn((Transform::default(), Visibility::default())).id();
    commands.insert_resource(Root(root));
    let place = art_of(sim.place());
    fx::spawn(&mut commands, root, &mut scenery.workshop.meshes, &mut effects, &mut scenery.images, place.sun());
    impacts::spawn(&mut commands, root);
    let arena = &sim.world.arena;
    scenery.workshop.lay(&mut mantle, place, arena.half.to_num());
    loose::spawn(&mut commands, root, &mut debris, mantle.lays().color, &mut scenery.workshop.meshes, &mut paints);
    let on_ground = |at: mech_sim::Vec2Fp| Vec3::new(at.x.to_num(), 0.0, at.z.to_num());
    let vents = arena.vents.iter().map(|vent| places::Vent {
        at: on_ground(vent.at),
        radius: vent.radius.to_num(),
        height: vent.height.to_num(),
    });
    let flat = |at: mech_sim::Vec2Fp| Vec2::new(at.x.to_num(), at.z.to_num());
    let lanes =
        arena.lanes.iter().map(|lane| places::Lane { min: flat(lane.min), max: flat(lane.max), flow: lane.flow.z.to_num() });
    let breach = arena.breach.map(|breach| places::Breach { at: on_ground(breach.at), radius: breach.radius.to_num() });
    let arena = places::Arena {
        half: arena.half.to_num(),
        blocks: blocks(arena),
        vents: vents.collect(),
        lanes: lanes.collect(),
        breach,
        storm: arena.storm.map(|storm| storm.top.to_num()),
        melts: melts(arena),
        high: arena.ceiling.to_num(),
        // In the last duel some may be gone already.
        hulks: hulks(sim.world.plunge().map_or(arena, mech_sim::Plunge::whole)),
        sections: descent::sections(&sim.world),
        plumes: descent::plumes(&sim.world),
        ship: candlemas::ship(&sim.world),
        tops: outrush::tops(&sim.world),
        anchors: outrush::feet(&sim.world, FixtureKind::Anchor),
        rams: outrush::feet(&sim.world, FixtureKind::Ram),
        seams: halyard::seams(&sim.world),
        swept: (mantle.image(), mantle.frame()),
    };
    scenery.raise(&mut commands, root, place, &arena);
    commands.run_system_cached(props_art::dress);
    commands.run_system_cached(fortress::dress);
    commands.run_system_cached(stakes::dress);
    commands.run_system_cached(light::dress);
    commands.run_system_cached(beacon::dress);
    commands.run_system_cached(rearguard::dress);
    commands.run_system_cached(background::dress);
    scenery.workshop.rehearse(&mut commands, root);
    scenery.workshop.foresee(&needed(&designs, &sim));
    (0..CREW).for_each(|mech| recruit(&mut commands, root, &mut scenery.workshop, Made::of(&designs, sim.fight(), mech), mech));
}

/// Once everything has been drawn, what was only there for that can go.
fn end_rehearsal(mut commands: Commands, loading: Res<Loading>, look: Res<Look>, tiny: Query<Entity, With<Rehearsal>>) {
    if loading.ready && look.shown == Style::Art {
        tiny.iter().for_each(|tiny| commands.entity(tiny).despawn());
    }
}

fn blocks(arena: &mech_sim::Arena) -> Vec<Block> {
    let solids = arena.solids.iter().enumerate();
    let block = |(index, solid): (usize, &mech_sim::Solid)| {
        let ice = arena.stuff(index) == Stuff::Ice;
        Block { min: vec3(solid.min), max: vec3(solid.max), ice }
    };
    solids.map(block).collect()
}

fn hulks(arena: &mech_sim::Arena) -> Vec<drift::Hulk> {
    let hulk = |hulk: &mech_sim::Hulk| {
        let at = Transform::from_translation(vec3(hulk.middle)).with_rotation(wrecks::turn(hulk));
        drift::Hulk { name: hulk.name, at }
    };
    arena.hulks.iter().map(hulk).collect()
}

fn melts(arena: &mech_sim::Arena) -> Vec<forge::Melt> {
    let flat = |at: mech_sim::Vec2Fp| Vec2::new(at.x.to_num(), at.z.to_num());
    let melt = |melt: &mech_sim::Melt| forge::Melt {
        min: flat(melt.min),
        max: flat(melt.max),
        level: melt.level.to_num(),
        source: flat(melt.source),
        begins: melt.begins.to_num(),
    };
    arena.melts.iter().map(melt).collect()
}

/// Tells the forge what its ladle is doing, and between two ticks what it would be doing.
fn pour(mut commands: Commands, sim: Res<Sim>, fixed: Res<Time<Fixed>>, shown: Option<Res<forge::Pour>>) {
    let now = if sim.world.arena.melts.is_empty() { default() } else { pour_at(sim.world.tick, fixed.overstep_fraction()) };
    if shown.is_none_or(|shown| *shown != now) {
        commands.insert_resource(now);
    }
}

fn pour_at(tick: u32, past: f32) -> forge::Pour {
    use mech_sim::Pour;
    // What is shown lies between the last tick and the one before.
    let last = tick.saturating_sub(1);
    let mut shown = forge::Pour::default();
    match Pour::at(tick) {
        Pour::Quiet => {}
        Pour::Glows(part) => shown.glows = part.to_num(),
        Pour::Falls(part) => shown.falls = Some(part.to_num()),
    }
    shown.wave = Pour::wave(tick).map(|front| {
        let front: f32 = front.to_num();
        let before = Pour::wave(last).map_or(0.0, |before| before.to_num::<f32>());
        // A new wave does not come back from where the last one went.
        if before < front { before + (front - before) * past } else { front }
    });
    shown
}

/// Lets steam rise from the vents. It comes in a burst and drifts off slowly.
fn blow(time: Res<Time>, sim: Res<Sim>, mut columns: Query<&mut Column>) {
    for mut column in &mut columns {
        let target = sim.force(column.vent);
        toward(&mut column.force, target, 5.0, 1.6, time.delta_secs());
        if target == 0.0 && column.force < 0.004 {
            column.force = 0.0;
        }
    }
}

/// Opens and shuts the hole in the ground, a little behind the simulation, because the shutters are heavy.
fn pull(time: Res<Time>, sim: Res<Sim>, mut holes: Query<&mut Hole>) {
    let Some(breach) = sim.world.arena.breach else { return };
    for mut hole in &mut holes {
        let (force, blow) = (breach.force(sim.world.tick).to_num(), breach.blow(sim.world.tick));
        toward(&mut hole.force, force, 6.0, 3.0, time.delta_secs());
        let open = match blow {
            Blow::Quiet => 0.0,
            // They shake in their rails before they give way.
            Blow::Rumbles(part) => part.to_num::<f32>().powi(3) * 0.12,
            Blow::Erupts(_) => 1.0,
        };
        toward(&mut hole.open, open, 3.2, 1.3, time.delta_secs());
        if open == 0.0 && hole.open < 0.002 {
            (hole.open, hole.force) = (0.0, 0.0);
        }
        hole.warns = blow != Blow::Quiet;
    }
}

/// Says how far the surge has come, a little further on than the last tick.
fn surge(fixed: Res<Time<Fixed>>, sim: Res<Sim>, mut commands: Commands) {
    commands.insert_resource(sim.surge(fixed.overstep_fraction()));
}

/// Puts together the body of a mech that hasn't had one.
fn recruit(commands: &mut Commands, root: Entity, workshop: &mut Workshop, made: Made, mech: usize) {
    let body = made.put_up(commands, root, workshop);
    commands.entity(body).insert(made).insert(Drawn::new(mech));
    let light = PointLight { intensity: 0.0, range: 160.0, radius: 1.0, ..default() };
    commands.spawn((EngineLight(mech), light, Transform::default(), ChildOf(root)));
}

/// What a drawn mech was put together from.
#[derive(Component, Clone, PartialEq)]
pub struct Made {
    pub kit: Kit,
    liveries: [Livery; ZONES],
    marks: Marks,
    extras: Extras,
}

impl Made {
    /// Of a design that somebody on this side has, and who has no marks for victories.
    fn by(design: &Design, side: usize) -> Self {
        let marks = Marks { wins: 0, ..design.marks.clone() };
        Self { kit: design.kit(), liveries: design.paint.over(SIDES[side]), marks, extras: design.extras }
    }

    pub fn of(designs: &Designs, fight: Fight, mech: usize) -> Self {
        let role = fight.role(mech);
        let (kit, liveries) = designs.of(role);
        Self { kit, liveries, marks: designs.marks(role), extras: designs.extras(role) }
    }

    /// Puts one together under this. Its [`Body`] is on what comes back.
    pub fn put_up(&self, commands: &mut Commands, root: Entity, workshop: &mut Workshop) -> Entity {
        workshop.mech(commands, root, &self.liveries, &self.kit, &self.marks, &self.extras)
    }
}

/// All that this fight may need a mech to be put together from: what everybody is made of, whatever an ace may still
/// come in, and what stands there again once the ace is gone.
fn needed(designs: &Designs, sim: &Sim) -> Vec<Worn> {
    let (fight, usual) = (sim.fight(), designs.without_guest());
    let all =
        [designs, &usual].into_iter().flat_map(|designs| (0..sim.world.mechs.len()).map(|mech| Made::of(designs, fight, mech)));
    let coming = aces::to_come(sim).map(|guest| Made::by(guest.design(), 1));
    let mut needed: Vec<Worn> = Vec::new();
    for made in all.chain(coming) {
        let worn = (made.kit, made.liveries, made.marks, made.extras);
        if !needed.contains(&worn) {
            needed.push(worn);
        }
    }
    needed
}

/// Puts a mech together again when it is to be made of something else, in the stance it was in. A battle
/// brings mechs that nobody has seen yet.
fn rebuild(
    mut commands: Commands,
    designs: Res<Designs>,
    sim: Res<Sim>,
    root: Res<Root>,
    mut workshop: Workshop,
    mut bodies: Query<(Entity, &mut Drawn, &Made, &Body)>,
    mut fought: Local<Option<Fight>>,
    mut foreseen: Local<Option<(Option<(Ace, Vec<usize>)>, Loadout)>>,
) {
    let fight = sim.fight();
    let coming = Some((sim.to_come(), sim.player().loadout));
    if designs.is_changed() || *fought != Some(fight) || *foreseen != coming {
        *foreseen = if workshop.foresee(&needed(&designs, &sim)) { coming } else { None };
    }
    if !designs.is_changed() && *fought == Some(fight) {
        return;
    }
    *fought = Some(fight);
    for mech in bodies.iter().len()..sim.world.mechs.len() {
        let made = Made::of(&designs, fight, mech);
        if !workshop.fetch(&made.kit) {
            // They come in order, so the next ones wait for it too.
            *fought = None;
            break;
        }
        recruit(&mut commands, root.0, &mut workshop, made, mech);
    }
    for (entity, mut drawn, made, body) in bodies.iter_mut().filter(|(_, drawn, ..)| fight.has(drawn.mech)) {
        let wanted = Made::of(&designs, fight, drawn.mech);
        if *made == wanted {
            continue;
        }
        // Until its models are loaded it stays what it is.
        if !workshop.fetch(&wanted.kit) {
            *fought = None;
            continue;
        }
        let new = wanted.put_up(&mut commands, root.0, &mut workshop);
        let fresh = Drawn { mech: drawn.mech, act: Act::default(), spray: Spray::new(0), posed: false, present: true };
        let (drawn, old) = (std::mem::replace(&mut *drawn, fresh), body.clone());
        commands.entity(new).insert((wanted, drawn));
        commands.entity(new).entry::<Body>().and_modify(move |mut body| body.take_over(&old));
        body.let_go(&mut workshop.scars);
        commands.entity(entity).despawn();
    }
}

/// The light of the sky, worked out from its picture.
#[derive(Resource, Default)]
struct SkyLight {
    light: Option<EnvironmentMapLight>,
    /// How many frames it has been worked out for.
    frames: u32,
}

/// Bevy works the light of the sky out anew in every frame. This sky never changes, so once is enough.
fn keep_sky_light(
    mut commands: Commands,
    loading: Res<Loading>,
    mut kept: ResMut<SkyLight>,
    camera: Single<(Entity, &EnvironmentMapLight), (With<ChaseCamera>, With<GeneratedEnvironmentMapLight>)>,
) {
    kept.frames = if loading.ready { kept.frames + 1 } else { 0 };
    if kept.frames > 5 {
        let (camera, light) = *camera;
        kept.light = Some(light.clone());
        commands.entity(camera).remove::<GeneratedEnvironmentMapLight>();
    }
}

/// The two looks expose and light the picture differently.
fn dress_camera(
    mut commands: Commands,
    look: Res<Look>,
    backdrop: Option<Res<Backdrop>>,
    mut light: ResMut<SkyLight>,
    mut ambient: ResMut<GlobalAmbientLight>,
    camera: Single<(Entity, &mut Projection), With<ChaseCamera>>,
    mut plain: Local<Option<(GlobalAmbientLight, f32)>>,
) {
    let (camera, mut projection) = camera.into_inner();
    let Projection::Perspective(lens) = &mut *projection else { return };
    let (plain_ambient, plain_far) = plain.get_or_insert_with(|| (ambient.clone(), lens.far)).clone();
    let mut camera = commands.entity(camera);
    match (look.shown, backdrop) {
        (Style::Art, Some(backdrop)) => {
            backdrop.dress(&mut camera);
            camera.insert((Tonemapping::AcesFitted, Bloom { intensity: 0.2, ..Bloom::NATURAL }));
            match &light.light {
                Some(light) => {
                    camera.remove::<GeneratedEnvironmentMapLight>().insert(light.clone());
                }
                None => light.frames = 0,
            }
            *ambient = GlobalAmbientLight::default();
            // Earth is that far off.
            lens.far = 90_000.0;
        }
        _ => {
            places::undress(&mut camera);
            camera.insert((Tonemapping::default(), Bloom::NATURAL));
            *ambient = plain_ambient;
            lens.far = plain_far;
        }
    }
}

/// Seconds that the gates in a torso take.
const GATES_OPEN: f32 = 0.42;
const GATES_CLOSE: f32 = 0.55;

/// How strongly each stance shows, carried from frame to frame so that one runs into the next.
#[derive(Default)]
struct Act {
    drive: Drive,
    /// How deep the last landing goes, and how long it still holds.
    landing: f32,
    landing_left: f32,
    /// How fast it goes over the ground, and how fast it went as it began to slow down.
    went: f32,
    slows_from: f32,
    /// Seconds for which hammers that have struck stay out.
    holds: f32,
    /// Seconds for which the guns stay raised.
    aiming: f32,
    /// The same for the gun in the right hand and the one in the left, and for the racks on the shoulders.
    hands: [f32; 2],
    racks: f32,
    /// The nose's rise during a launch, in radians.
    climb: f32,
    /// How far it is bent back in somebody's hands, or how far round it has turned since it was thrown, in radians.
    flung: f32,
    /// How far it is pressed down onto its back, from 0 to 1.
    lies: f32,
    /// How it stands while it drags its blade through something, and how far it has got into that, from 0 to 1.
    drags: (Quat, f32),
    /// How far the tiles over a fire are lifted, from 0 to 1.
    embers: f32,
    /// Seconds that the spines on its back stay open because they have fired, and how far.
    fanned: f32,
    fans: f32,
    /// Seconds since the afterburner was let go.
    burned: f32,
    /// Whether this launch has torn through the air yet.
    torn: bool,
    /// The last strike with the blade, and seconds since it was over.
    struck: Option<(Strike, f32)>,
    /// How its blade last met another, and seconds since then.
    met: Option<(Met, f32)>,
}

/// What becomes of the arm when two blades meet.
#[derive(Clone, Copy, PartialEq)]
enum Met {
    /// It caught the other one.
    Caught,
    /// It turned the other one aside.
    Parried,
    /// It was caught, and is thrown back.
    Thrown,
    /// Both struck, and lock before both are thrown back.
    Locked,
}

fn toward(value: &mut f32, target: f32, up: f32, down: f32, seconds: f32) {
    let rate = if target > *value { up } else { down };
    *value += (target - *value) * (1.0 - (-rate * seconds).exp());
}

fn smooth(from: f32, to: f32, at: f32) -> f32 {
    let x = ((at - from) / (to - from)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// How fast a mech walks and boosts, in meters a second.
#[derive(Clone, Copy)]
struct Pace {
    walk: f32,
    boost: f32,
}

impl Act {
    fn land(&mut self, speed: f32) {
        let hard = speed / 95.0;
        self.landing = (hard * 1.6).clamp(0.2, 1.0);
        self.landing_left = 0.08 + 0.35 * hard;
    }

    /// Reads one mech's state as a stance and what its engines are doing.
    /// `over` is how fast it moves over what it stands on, and `keeps` how much flame an afterburner keeps.
    fn read(
        &mut self,
        mech: &mech_sim::Mech,
        rig: &Rig,
        // Whether its blade is about to catch another one, and how its last lunge ends.
        (in_space, catches, slash): (bool, bool, Slash),
        pace: Pace,
        // `floor` is how high whatever is under it is.
        (shown, over, floor): (&ShownMech, Vec3, f32),
        (engines, keeps): (&MechEngines, f32),
        // `past` is how far this is from the last tick to the next.
        (seconds, past): (f32, f32),
    ) {
        let d = &mut self.drive;
        let top = pace.boost;
        let going = Quat::from_rotation_y(-shown.body_yaw) * over / top;
        let (ahead, back) = ((-going.z).clamp(0.0, 1.0), going.z.clamp(0.0, 1.0));
        let speed = over.xz().length();
        let thrust: f32 = mech.thrust.to_num();
        let charge: f32 = if mech.charging { mech.charge.to_num() } else { 0.0 };
        let burning = mech.burn_ticks > 0;
        let quick = mech.dashing() || mech.commit.runs();
        let free = !burning && !mech.braced();
        let on_deck = mech.grounded && free;
        let stroll = pace.walk;
        let boosting = thrust > 0.1 || speed > stroll * 2.0;

        // It leans against its own speed as soon as that is less than it was, and until it stands.
        let lost = (self.went - speed) / seconds.max(1e-3);
        self.went = speed;
        self.slows_from = if lost > 15.0 { self.slows_from.max(speed) } else { speed.max(self.slows_from - 160.0 * seconds) };
        let against = smooth(20.0, 80.0, lost) * smooth(stroll * 1.1, stroll * 2.5, self.slows_from) * smooth(3.0, 14.0, speed);
        let coasting = if thrust < 0.1 { smooth(stroll * 1.2, stroll * 2.5, speed) } else { 0.0 };
        let forward = smooth(-0.2, 0.6, -going.z * top / speed.max(1.0));
        let slowing = if on_deck { coasting.max(against) * forward } else { 0.0 };
        let hover = !mech.grounded && !burning;
        let flying = if hover || quick { ahead * smooth(0.25, 0.8, speed / top) } else { 0.0 };
        let reversing = back * smooth(0.2, 0.8, speed / top) * 0.75;
        toward(&mut d.hover, f32::from(u8::from(hover)), 9.0, 12.0, seconds);
        toward(&mut d.skate, if on_deck && boosting { 1.0 } else { 0.0 }, 9.0, 7.0, seconds);
        toward(
            &mut d.boost,
            if free {
                flying.max(if mech.coasting { 0.8 * ahead } else { 0.0 }) * f32::from(u8::from(!mech.grounded))
            } else {
                0.0
            },
            7.0,
            5.0,
            seconds,
        );
        toward(&mut d.launch, f32::from(u8::from(burning)), 26.0, 4.5, seconds);
        toward(&mut d.brake, if free { slowing.max(reversing) } else { 0.0 }, 13.0, 6.0, seconds);
        toward(&mut d.charge, if mech.braced() { 0.35 + 0.65 * charge } else { 0.0 }, 11.0, 30.0, seconds);
        let walks = on_deck && !boosting && slowing < 0.1;
        toward(&mut d.walk, if walks { smooth(1.0, 9.0, speed) } else { 0.0 }, 10.0, 9.0, seconds);
        // A pair of steps covers about this many meters.
        const PACES: f32 = 13.0;
        let backward = if going.z > 0.05 { -1.0 } else { 1.0 };
        d.stride = (d.stride + backward * speed * seconds / PACES * std::f32::consts::TAU).rem_euclid(std::f32::consts::TAU);

        self.landing_left -= seconds;
        let landing = if self.landing_left > 0.0 && on_deck { self.landing } else { 0.0 };
        toward(&mut d.land, landing, 24.0, 4.0, seconds);
        // It gets its feet under itself while there is still time.
        let falls = -shown.velocity.y;
        let there = if hover && falls > 4.0 { 1.0 - smooth(0.12, 0.42, (shown.position.y - floor) / falls) } else { 0.0 };
        toward(&mut d.alights, there * (1.0 - d.recline), 14.0, 9.0, seconds);

        // A weapon in both hands points where the simulation has it, and opens as it charges.
        if mech.loadout.two_handed() {
            let bolt = mech.weapons[Slot::LeftHand.mount()].windup > 0;
            let long = long_guns::gathers(mech, rig);
            let full = mech.loaded(rig).map(|full| full.to_num::<f32>()).or(long.map(|(_, full)| full));
            if full.is_some() {
                self.aiming = self.aiming.max(0.5);
            }
            // The housing stays hot for a while.
            let burns = mech.burns();
            let coil = mech.loadout.weapon(Slot::RightHand) == Weapon::Coil;
            let swells = mech.loadout.weapon(Slot::RightHand) == Weapon::Swell;
            let behind_a_gate = mech.loadout.weapon(Slot::RightHand) == Weapon::Shell && mech.guard().is_some();
            // The jaws of a coil's cannon only part once it is let go.
            let open = match full {
                Some(_) if coil => {
                    if burns || mech.burns_soon() {
                        1.0
                    } else {
                        0.12
                    }
                }
                Some(_) if swells && burns => 1.0,
                Some(full) => full,
                // It comes out through its shield before it fires.
                None if behind_a_gate => f32::from(u8::from(mech.is_apart() || mech.weapons[Slot::RightHand.mount()].windup > 0)),
                None => {
                    if bolt {
                        0.45
                    } else {
                        0.0
                    }
                }
            };
            toward(&mut d.open, open, if behind_a_gate { 9.0 } else { 16.0 }, if behind_a_gate { 5.0 } else { 1.4 }, seconds);
            toward(&mut d.wound, full.filter(|_| coil || swells).unwrap_or(0.0), 20.0, 3.0, seconds);
            let steady = mech.steadied(rig).to_num::<f32>();
            toward(&mut d.steady, steady, 12.0, 7.0, seconds);
            // The spades have to reach the ground.
            if swells && on_deck {
                d.land = d.land.max(0.4 * d.steady);
            }
            toward(&mut d.kick, if burns { 0.55 } else { 0.0 }, 30.0, 5.0, seconds);
            // A gun in each hand of it, which come together for one stream, and their doors after that.
            if let Some(cells) = mech.cells(rig) {
                d.cells = cells.map(|cell| cell.to_num());
                toward(&mut d.joined, f32::from(u8::from(mech.joins())), 11.0, 5.0, seconds);
                toward(&mut d.doors, f32::from(u8::from(mech.is_emptied())), 16.0, 3.0, seconds);
            }
        } else {
            (d.open, d.kick, d.wound, d.steady) = (0.0, 0.0, 0.0, 0.0);
        }
        // With the blade out the gun arm swings that, and all that lets heat out is open.
        let (blade, own) = (&mech.blade, &rig.body);
        let part = |ticks: u16, whole: mech_sim::Fp| {
            ((f32::from(ticks) - past) / (whole.to_num::<f32>() * TICKS_PER_SECOND as f32).max(1.0)).clamp(0.0, 1.0)
        };
        d.bare = match blade.stance {
            // Beaten or thrown off its feet it lost the blade at once, and its guns still take a moment to come back.
            Stance::Guns => (d.bare - seconds / 0.35).max(0.0),
            Stance::Drawing => 1.0 - part(blade.shift, own.blade_draw),
            Stance::Drawn => 1.0,
            // One that got too hot stays open for as long as it can.
            Stance::Stowing => d.bare.min(part(blade.shift, own.blade_stow)),
        };
        if let Some(strike) = blade.strike {
            self.struck = Some((strike, 0.0));
        } else if let Some((_, ago)) = &mut self.struck {
            // The blade is slow to go through what it cuts.
            *ago += if blade.still > 0 { seconds * 0.6 } else { seconds };
        }
        d.swing = match mech.carving(rig) {
            Some(carving) => cuts::swing_of(carving),
            None => swing_of(mech, own, self.struck, slash, past),
        };
        if let Some((met, ago)) = &mut self.met {
            // While they are locked nothing moves.
            if blade.still == 0 {
                *ago += seconds;
                *met = if *met == Met::Locked { Met::Thrown } else { *met };
            }
            // Whoever's strike was caught hangs there for as long as they are open.
            if *ago > 0.36 && blade.parry.bare == 0 || blade.strike.is_some() || !blade.lit() {
                self.met = None;
            } else {
                d.swing = match met {
                    Met::Thrown => Swing::Thrown((*ago / 0.16).min(1.0)),
                    Met::Parried => Swing::Parry((*ago / 0.1).min(1.0)),
                    Met::Caught | Met::Locked => Swing::Guard,
                };
            }
        } else if catches {
            d.swing = Swing::Guard;
        }
        toward(&mut d.fast, (over.length() / top).min(1.0), 5.0, 5.0, seconds);
        let lunges = blade.lunging();
        if blade.open() {
            self.aiming = 0.0;
            if lunges || blade.steps_in().is_some() {
                toward(&mut d.launch, if lunges { 0.8 } else { 0.45 }, 40.0, 40.0, seconds);
            }
        }

        toward(&mut d.stagger, if mech.stagger_ticks > 0 && on_deck { 1.0 } else { 0.0 }, 24.0, 4.5, seconds);

        self.aiming -= seconds;
        toward(&mut d.aim, if self.aiming > 0.0 && free { 1.0 } else { 0.0 }, 14.0, 4.0, seconds);

        // They take a while to come to rest.
        let firing = [Slot::RightHand, Slot::LeftHand].into_iter().any(|hand| {
            let gun = mech.weapons[hand.mount()];
            mech.loadout.weapon(hand) == mech_sim::Weapon::Rotary && (gun.windup > 0 || gun.left > 0)
        });
        toward(&mut d.barrels, if firing { 1.0 } else { 0.0 }, 9.0, 1.3, seconds);
        toward(&mut d.guard, if mech.guarding().is_some() || mech.is_apart() { 1.0 } else { 0.0 }, 24.0, 9.0, seconds);
        if downpour::has_them(mech) {
            downpour::work(d, mech, rig, seconds);
        }

        // The springs over the fists. Once they have gone off it stands there for a moment, and gets them back slowly.
        let drawn = mech.drawn(rig).map_or(0.0, |drawn| drawn.to_num::<f32>());
        toward(&mut d.drawn, drawn, 16.0, 9.0, seconds);
        toward(&mut d.leap, if mech.leaps() { 1.0 } else { 0.0 }, 22.0, 5.0, seconds);
        self.holds -= seconds;
        // Flung out while they strike, and only stirring before that.
        let storm = if mech.stings() { 1.0 } else { 0.45 * f32::from(u8::from(mech.storm(rig).is_some())) };
        toward(&mut d.storm, storm, 9.0, 3.0, seconds);
        if self.holds <= 0.0 {
            toward(&mut d.struck, 0.0, 9.0, 3.4, seconds);
        }

        // The gates are heavy, and swing at one pace. The guns behind them spin up as they come out.
        let chest = mech.chest;
        let way = if mech.gates_open() { seconds / GATES_OPEN } else { -seconds / GATES_CLOSE };
        d.gates = (d.gates + way).clamp(0.0, 1.0);
        toward(&mut d.chest, if mech.gates_open() { 1.0 } else { 0.0 }, 6.0, 2.2, seconds);
        let firing = chest.left > 0 && chest.windup == 0;
        d.chest_kick = if firing { f32::from(chest.left % 4) / 3.0 } else { 0.0 };

        // Barrels are thrown back at once and creep home.
        d.bores.iter_mut().for_each(|kick| toward(kick, 0.0, 4.0, 4.0, seconds));
        d.recoil.iter_mut().chain([&mut d.tubes]).for_each(|kick| toward(kick, 0.0, 6.5, 6.5, seconds));
        let shoulders = Slot::Shoulders;
        let rolling = mech.loadout.weapon(shoulders) == Weapon::Rocket && mech.weapons[shoulders.mount()].left > 0;
        toward(&mut d.drums, if rolling { 1.0 } else { 0.0 }, 14.0, 2.5, seconds);
        let whiter = if mech.runs(CoreKind::Floodtide) {
            1.0
        } else if mech.runs_hot(&rig.body) {
            0.45 + 0.4 * smooth(0.6, 1.0, mech.heat.to_num())
        } else {
            0.0
        };
        let whiter = if blade.lit() { whiter.max(0.7) } else { whiter };
        toward(&mut d.white, whiter, 12.0, 2.0, seconds);
        // The bolt is thrown back by the shot, waits there, and rams the next slug home.
        d.bolt = (d.bolt - seconds * if d.bolt > 0.85 { 0.35 } else { 3.2 }).max(0.0);
        for (hand, slot) in [Slot::RightHand, Slot::LeftHand].into_iter().enumerate() {
            let (mount, own) = (&mech.weapons[slot.mount()], &rig.weapons[slot.mount()]);
            let (weapon, winds) = (mech.loadout.weapon(slot), mount.windup > 0);
            // It idles, and howls when it is about to go off.
            let spins = if weapon == Weapon::Arc && winds { 1.0 } else { 0.05 };
            toward(&mut d.rotors[hand], spins, 7.0, 1.1, seconds);
            let fans = weapon == Weapon::Fan && mount.left > 0;
            // It spreads as it glows, and is wide open for the sweep.
            let left = f32::from(mount.windup) / (own.fan_windup.to_num::<f32>() * TICKS_PER_SECOND as f32).max(1.0);
            toward(&mut d.fans[hand], if fans { (1.0 - left).max(0.12) } else { 0.0 }, 14.0, 5.0, seconds);
            if fans {
                self.aiming = self.aiming.max(0.4);
            }
            if weapon == Weapon::Harpoon && (winds || mech.line.is_some()) {
                // The gun stays on whatever is at the other end, and jerks at it.
                self.aiming = self.aiming.max(0.4);
                d.shake += if winds { 0.0 } else { 0.35 };
            }
            let ward = mech.ward() == Some(slot);
            toward(&mut d.leaves[hand], if ward { 1.0 } else { 0.0 }, 16.0, 7.0, seconds);
            if ward {
                self.aiming = self.aiming.max(0.4);
            }
        }

        let working = ((engines.level.max(0.0).sqrt() - 0.2) / 0.8).clamp(0.0, 1.0);
        // The launch throws out all it has. Then the flame draws in, or it would hide the mech and what lies ahead.
        if burning {
            self.burned += seconds;
        } else if engines.burn < 0.05 {
            self.burned = 0.0;
        }
        let full = 1.0 - smooth(0.35, 1.1, self.burned);
        let steady = working * (1.0 + (keeps - 1.0) * engines.burn);
        d.thrust = if mech.braced() { 0.3 * charge } else { steady + (working + 0.4 * engines.burn - steady) * full };
        // Hot in a second, cool in several: the radiators tell how hard it has been working.
        // The real heat of its engines on top of that, which makes them glow longest.
        let hot: f32 = mech.heat.to_num();
        let works = (d.thrust * 0.9).max(d.charge).max(charge).max(engines.burn).min(1.0);
        toward(&mut d.heat, (works * 0.6).max(hot), 2.2, 0.6, seconds);
        toward(&mut d.vanes, smooth(0.45, 0.95, d.heat).max(d.charge), 8.0, 2.0, seconds);
        toward(&mut d.petals, if mech.braced() { -0.9 * charge } else { d.thrust.min(1.0) * 0.8 }, 14.0, 9.0, seconds);
        self.move_parts(mech, rig, engines, going, (hot, seconds));
        if mech.loadout.weapon(Slot::RightHand) == Weapon::Quill {
            self.open_fan(mech, rig, seconds);
        }
        let d = &mut self.drive;
        if lunges {
            d.thrust = d.thrust.max(1.5);
        }
        d.heat = d.heat.max(d.bare * (0.55 + 0.45 * blade.heat.to_num::<f32>()));
        d.vanes = d.vanes.max(d.bare);
        if engines.astern > 0.0 {
            // It leans back into it, and everything that lets heat out is open.
            toward(&mut d.brake, engines.astern, 10.0, 6.0, seconds);
            (d.vanes, d.petals) = (d.vanes.max(engines.astern), engines.astern);
        }
        d.shake = 0.35 * charge * charge + 0.45 * engines.burn + 0.1 * d.thrust.min(1.0);
        if mech.dash_ticks > 0 {
            d.shake += 0.12;
        }
        if firing {
            d.shake += 0.3;
        }
        if mech.beam.is_some() {
            d.shake += 0.45 * d.open.max(d.wound * 0.5);
        }
        // The stances lean forward by themselves.
        d.lean = Vec2::new(engines.lean.x * 0.3 * (1.0 - d.launch) * (1.0 - d.charge), engines.lean.y).map(f32::to_degrees);
        d.look = f32::from(mech.aim_pitch) / 65_536.0 * 360.0;
        d.exhaust = (engines.exhaust != Vec3::ZERO).then_some(engines.exhaust);
        d.push = engines.push;
        // Thrown back at once, and up again in its own time.
        toward(&mut d.recline, engines.recline, 34.0, 5.0, seconds);
        d.astern = engines.astern;
        let rise = shown.velocity.y.atan2(speed.max(1.0));
        // In space it turns its nose some of the way to where it flies, too.
        let nose = if in_space && !mech.grounded { rise * flying * 0.55 } else { 0.0 };
        toward(&mut self.climb, if burning { rise } else { nose }, 9.0, 5.0, seconds);
    }
}

/// Meters a second at which a full launch tears through the air.
const TEARS: f32 = 420.0;

/// How much lower the middle of a mech is that lies on its back, in meters.
const SINKS: f32 = 4.5;

impl Act {
    /// Its arms go out for whom it is about to hit and shut round them. Whoever is held is bent back over their own engines, and
    /// goes head over heels once they are thrown.
    fn grapple(&mut self, mech: &mech_sim::Mech, reaches: f32, seconds: f32) {
        /// Radians a second.
        const TUMBLES: f32 = 6.5;
        /// How far back whoever is dragged along the ground lies, in radians.
        const LIES: f32 = 1.15;
        let d = &mut self.drive;
        let is = |so: bool| if so { 1.0 } else { 0.0 };
        let (holds, thrown) = (mech.grab.holds().is_some(), mech.grab.thrown());
        let held = mech.grab.held_by().is_some() || thrown;
        // The arms are still out for a moment after a throw.
        let threw = d.grips > 0.5 && !holds;
        d.hurls = if threw { 1.0 } else { (d.hurls - seconds * 2.6).max(0.0) };
        toward(&mut d.reaches, if holds { 0.0 } else { reaches }, 22.0, 7.0, seconds);
        d.grips = if threw { 0.0 } else { d.grips };
        toward(&mut d.grips, is(holds), 40.0, 40.0, seconds);
        toward(&mut d.limp, is(held), 26.0, 6.0, seconds);
        // Neither gives way, and what they lean into it with grows until it bursts.
        let locks = mech.grab.locked_with().is_some();
        if d.locks > 0.5 && !locks && !thrown {
            d.hurls = 1.0;
        }
        toward(&mut d.locks, is(locks), 40.0, 12.0, seconds);
        if locks {
            d.shake += 0.9;
            if mech.blade.open() {
                d.swing = Swing::Guard;
            }
        }
        // Fire all round the two would hide what they do to each other.
        d.thrust = d.thrust.min(1.6 - d.grips);
        if held || holds || locks {
            (self.aiming, d.aim) = (0.0, 0.0);
            // The jolt of whatever breaks, for as long as both hang in it.
            d.shake += if mech.grab.still > 0 { 2.2 } else { 0.5 };
        }
        // Onto their back, so that is what leaves the furrow.
        let lies = held && mech.grounded && mech.grab.scrapes;
        toward(&mut self.lies, is(lies), 16.0, 7.0, seconds);
        if thrown && !mech.grounded {
            self.flung += TUMBLES * seconds;
        } else {
            // On round to where it is upright again, and no further.
            let round = std::f32::consts::TAU;
            if self.flung > round / 2.0 {
                self.flung -= round;
            }
            // Nobody is back on their feet as fast as they were thrown off them.
            toward(&mut self.flung, if held { 0.3 + (LIES - 0.3) * self.lies } else { 0.0 }, 10.0, 6.5, seconds);
        }
    }

    /// What it aims at and with what: its body bends to whom it fights for as long as it has them locked, and a gun is all the way up
    /// when it is about to fire.
    fn take_aim(&mut self, sim: &Sim, index: usize, shown: &ShownMech, burns: [Option<Burn>; 2], muzzle: Vec3, seconds: f32) {
        /// How far guns are up that have somebody to shoot at but nothing to fire yet, and how much of a bow goes with that.
        const READY: f32 = 0.6;
        const WATCHES: f32 = 0.75;
        /// Seconds that a gun stays on its target after a shot.
        const STAYS: f32 = 1.0;
        /// How bright it is deep in a gun that rests.
        const EMBERS: f32 = 0.18;
        let mech = &sim.world.mechs[index];
        let d = &mut self.drive;
        let armed = !mech.blade.open() && mech.alive() && mech.stagger_ticks == 0 && !mech.grab.busy();
        let calm = mech.burn_ticks == 0 && !mech.braced();
        let locked = mech.locked && mech.lock_target.is_some();
        // Where that is on the way from the last tick to the next.
        let late = shown.position - vec3(mech.position);
        let point = |mount: usize| vec3(sim.world.points_at(index, mount)) + late;
        let two = mech.loadout.two_handed();
        let fires = |mount: usize| {
            let state = mech.weapons[mount];
            state.windup > 0 || state.left > 0 || mech.beam.is_some() && holds_beam(mech.loadout.weapon(Slot::MOUNTS[mount]))
        };
        let glows =
            |slot: Slot| glowing(&sim.world, index).find(|glow| glow.slot == slot).map_or(EMBERS, |glow| glow.full.max(EMBERS));
        for (side, slot) in [Slot::RightHand, Slot::LeftHand].into_iter().enumerate() {
            toward(&mut d.loads[side], glows(slot), 30.0, 2.5, seconds);
        }
        let mut mark = None;
        // Two guns on one trigger do the same.
        let twins = downpour::has_them(mech);
        for (side, slot) in [Slot::RightHand, Slot::LeftHand].into_iter().enumerate() {
            let mount = slot.mount();
            let points = twins || mech.loadout.weapon(slot).points() || mech.loadout.weapon(slot) == Weapon::Cluster;
            let fires = if twins { mech.weapons[Slot::RightHand.mount()].windup > 0 } else { fires(mount) };
            let left = &mut self.hands[side];
            *left = if points && fires { STAYS } else { (*left - seconds).max(0.0) };
            let up = if !armed || !points {
                0.0
            } else if *left > 0.0 {
                1.0
            } else if locked && calm {
                READY
            } else {
                0.0
            };
            toward(&mut d.aims.raised[side], up, 15.0, 4.0, seconds);
            let to = (up > 0.0).then(|| point(mount));
            if *left > 0.0 {
                mark = mark.or(to);
            }
            // On its way down it stays on what it was at last.
            d.aims.hands[side] = to.or(d.aims.hands[side]).or(Some(shown.position + Vec3::Y * 9.0));
        }
        let shoulders = Slot::Shoulders.mount();
        let rockets = mech.loadout.weapon(Slot::Shoulders).points();
        self.racks = if rockets && fires(shoulders) { STAYS } else { (self.racks - seconds).max(0.0) };
        toward(&mut d.aims.racked, if self.racks > 0.0 && armed { 1.0 } else { 0.0 }, 15.0, 4.0, seconds);
        if self.racks > 0.0 {
            d.aims.racks = Some(point(shoulders));
            mark = mark.or(d.aims.racks);
        }
        if mech.gates_open() {
            d.aims.chest = Some(point(mech_sim::CHEST));
            mark = d.aims.chest;
        }
        d.great = two.then(|| {
            // From the end of the barrel and not from the middle of the mech, so that it has nowhere to jump to as a beam comes.
            let to = point(Slot::RightHand.mount());
            let way = (to - shown.position - Vec3::Y * 9.5).normalize_or(Vec3::NEG_Z);
            Burn { way, to: Some(to) }.out_of(muzzle)
        });
        d.aims.burns = burns;
        // With nothing to fire it looks at whom it has locked. Laid out for speed it hardly bends, and off balance not at all.
        let fires = mark.is_some();
        let foe = mech.lock_target.filter(|_| locked).map(|target| vec3(sim.world.unit(target.into()).middle()) + late);
        let mark = mark.or(foe);
        let bends = match mark {
            _ if !armed => 0.0,
            None => 0.0,
            Some(_) if fires => 1.0,
            Some(_) => WATCHES,
        };
        toward(&mut d.aims.bends, bends, 9.0, 3.5, seconds);
        d.aims.mark = mark.or(d.aims.mark);
        if d.aims.bends < 0.01 && bends == 0.0 {
            (d.aims.bends, d.aims.mark) = (0.0, None);
        }
    }
}

/// Whether this is a weapon whose beam has a way of its own.
fn holds_beam(weapon: Weapon) -> bool {
    matches!(weapon, Weapon::Beam | Weapon::Coil | Weapon::Rail | Weapon::Twin | Weapon::Swell)
}

impl Act {
    /// What the arms do with a sword that takes both, and how far that is drawn.
    fn swing_sword(&mut self, reaping: Option<Reaping>, vow: Option<Vow>, seconds: f32) {
        let d = &mut self.drive;
        d.bout = greatsword::bout_of(reaping);
        d.vow = vow.map_or(0.0, |vow| 1.0 - vow.drawn().to_num::<f32>());
        toward(&mut d.glow, greatsword::glow_of(reaping), 30.0, 5.0, seconds);
        if greatsword::lunges(reaping) {
            d.thrust = d.thrust.max(1.5);
            toward(&mut d.launch, 0.3, 40.0, 40.0, seconds);
        }
        if let Some(Vow::Breaks(_)) = vow {
            d.shake += 0.5 * smooth(0.6, 1.0, d.vow);
        }
    }

    /// Up go the standards, and the lance with them for as long as it takes everybody to see it.
    fn order(&mut self, world: &mech_sim::World, index: usize, seconds: f32) {
        let comes = world.comes_in(index);
        let shows = comes.is_some_and(|left| (-112..-14).contains(&left));
        // Beaten, it salutes.
        let salutes = world.leaves_since(index).is_some_and(|since| since > 26);
        let up = shows || world.standards(index) > 0;
        let whole = world.rig(index).weapons[Slot::Shoulders.mount()].mortar_fall.to_num::<f32>() * TICKS_PER_SECOND as f32;
        let own = world.marked.iter().filter(|mark| usize::from(mark.owner) == index).map(|mark| mark.ticks).min();
        let orders = shows && comes > Some(-88) || salutes || own.is_some_and(|soonest| f32::from(soonest) > whole * 0.5);
        let d = &mut self.drive;
        toward(&mut d.standards, if up { 1.0 } else { 0.0 }, 9.0, 5.0, seconds);
        toward(&mut d.orders, if orders { 1.0 } else { 0.0 }, 10.0, 6.0, seconds);
    }

    /// Tiles lie flat over a fire that has only just been fed, and lift as it catches. A blow fans it, and whoever `comes` and
    /// still has so many ticks to go is burning all over until they stand there.
    fn kindle(&mut self, kindled: f32, comes: Option<i32>, reaping: Option<Reaping>, seconds: f32) {
        let burns = match (comes, reaping.map(|reaping| reaping.stage)) {
            (Some(left), _) if left > -24 => 1.0,
            (_, Some(mech_sim::Stage::Flashes(_) | mech_sim::Stage::Comes(_))) => 0.35 + 0.65 * kindled.sqrt(),
            _ => 0.12 + 0.88 * kindled.powf(0.8),
        };
        toward(&mut self.embers, burns, 7.0, if comes.is_some() { 2.0 } else { 1.0 }, seconds);
        self.drive.scales = self.embers;
    }

    /// Spines, shield, visor, air brakes and scales, for those that have them. `going` is how it moves in its own
    /// directions, 1 for its top speed, and `hot` how hot its engines are.
    fn move_parts(&mut self, mech: &mech_sim::Mech, rig: &Rig, engines: &MechEngines, going: Vec3, (hot, seconds): (f32, f32)) {
        let d = &mut self.drive;
        let moving = &mech.moving;
        let burning = mech.burn_ticks > 0;
        // They burst open with the afterburner. A dash or thrust to the front only throws them half open.
        d.fins = if burning {
            1.0
        } else if mech.dash_ticks > 0 {
            0.5
        } else {
            0.55 * engines.astern
        };
        // The faster it flies the farther they lie back.
        d.sweep = 16.0 + 34.0 * smooth(0.9, 2.2, going.length());
        // Those on the side that it goes to fold down, those on the other push. In a turn they do the same, but less.
        let aside = if burning { engines.lean.y * 34.0 } else { going.x.clamp(-1.0, 1.0) * 17.0 };
        let flick = if d.fins > 0.0 { aside } else { 0.0 };
        for (own, side) in d.flick.iter_mut().zip([-1.0, 1.0]) {
            toward(own, side * flick, 18.0, 18.0, seconds);
        }
        d.shield = moving.shut.to_num();
        d.visor = if mech.visor_down(&rig.body) { 1.0 } else { 0.0 };
        d.flaps = if moving.shed > 0 { 1.0 } else { 0.0 };
        d.scales = hot;
    }
}

impl Act {
    /// An ace who has them opens them for whoever looks on as they arrive.
    fn show_fan(&mut self) {
        (self.fanned, self.fans) = (0.4, 1.0);
    }

    /// Spines that are guns stand open from when they are loaded until what they sent has struck, whatever the engines do.
    fn open_fan(&mut self, mech: &mech_sim::Mech, rig: &Rig, seconds: f32) {
        // All of them stay open while the needles hang there. The few of the other trigger are gone sooner.
        self.fanned -= seconds;
        let bristling = mech.bristling(rig);
        if let Some(bristling) = bristling {
            self.fanned = if bristling.all { FANNED } else { 0.25 };
            self.fans = if bristling.all { 1.0 } else { 0.55 };
        }
        let d = &mut self.drive;
        if self.fanned > 0.0 {
            d.fins = d.fins.max(self.fans);
            d.sweep = d.sweep.min(20.0);
        }
        // They light up as they load, and glow on for a while.
        let loads = bristling.map_or(0.0, |bristling| bristling.on.to_num::<f32>() * self.fans);
        toward(&mut d.primed, loads, 30.0, 2.4, seconds);
    }
}

/// Seconds that a fan stays open once the last needle has left it: the needles need as long to get to their places and flash.
const FANNED: f32 = 0.95;

/// Time not yet spent on what is counted in even steps.
#[derive(Resource, Default)]
struct Owed(f32);

/// The height of whatever is straight under `at`.
pub fn floor_under(sim: &Sim, at: Vec3) -> f32 {
    let boxes = sim.world.solids().map(|solid| (vec3(solid.min), vec3(solid.max)));
    let under = boxes.filter(|(min, max)| {
        max.y <= at.y + 3.0 && at.x > min.x - 3.0 && at.x < max.x + 3.0 && at.z > min.z - 3.0 && at.z < max.z + 3.0
    });
    under.map(|(_, max)| max.y).fold(sim.world.arena.floor.to_num(), f32::max)
}

/// Where each of a mech's drones is drawn: in its rack, or out on its own.
fn fly(drones: &mut [Jet; 6], sim: &Sim, index: usize, near: Vec3, behind: f32, seconds: f32) {
    /// They are small for this fight, so those in the air are drawn a bit larger than those in the rack.
    const SIZE: f32 = 1.6;
    let mech = &sim.world.mechs[index];
    if mech.loadout.weapon(Slot::Shoulders) != Weapon::Drone {
        return;
    }
    let mount = mech.weapons[Slot::Shoulders.mount()];
    for (seat, jet) in drones.iter_mut().enumerate() {
        let Some(drone) =
            sim.world.drones.iter().find(|drone| usize::from(drone.owner) == index && usize::from(drone.seat) == seat)
        else {
            let waits = mount.wait == 0 || usize::from(mount.left) > seat;
            *jet = if waits { Jet::Home } else { Jet::Gone };
            continue;
        };
        let velocity = vec3(drone.velocity);
        let at = vec3(drone.position) - velocity * behind / TICKS_PER_SECOND as f32;
        // It looks at whoever it circles, and banks the way it slides.
        let target = drone.target.filter(|_| drone.age > 30).map(|target| vec3(sim.world.unit(target.into()).middle()));
        let ahead = target.map_or(velocity, |target| target - at).normalize_or(Vec3::NEG_Z);
        let side = ahead.cross(Vec3::Y).normalize_or(Vec3::X);
        let up = Vec3::Y + side * (velocity.dot(side) * 0.009).clamp(-0.9, 0.9);
        let want = Transform::default().looking_to(ahead, up).rotation;
        let turn = match *jet {
            Jet::Away(_, turn, _) => turn.slerp(want, 1.0 - (-9.0 * seconds).exp()),
            _ => want,
        };
        let grown = (f32::from(drone.age) / 25.0).min(1.0);
        // It starts out where the simulation has its mech, which is a little ahead of where that is drawn.
        let late = (near - vec3(mech.position)) * (1.0 - grown);
        *jet = Jet::Away(at + late, turn, 1.0 + (SIZE - 1.0) * grown);
    }
}

/// Where a mech's lamp and the spear of its harpoon are drawn: at home, or where they were sent.
fn send(drive: &mut Drive, sim: &Sim, shown: &[ShownMech], index: usize, behind: f32, seconds: f32) {
    /// Ticks before it can be fired again that the next spear is in the tube.
    const LOADED: u16 = 26;
    /// How far ahead of the middle of the spear its tip is, and how far that goes in.
    const TIP: f32 = 3.2;
    let mech = &sim.world.mechs[index];
    if mech.loadout.weapon(Slot::Shoulders) == Weapon::Lure {
        let wait = mech.weapons[Slot::Shoulders.mount()].wait;
        drive.lamp = match sim.world.lamp_of(index) {
            Some(lamp) => {
                let at = vec3(lamp.position) - vec3(lamp.velocity) * behind / TICKS_PER_SECOND as f32;
                let age = (f32::from(lamp.age) - behind).max(0.0) / TICKS_PER_SECOND as f32;
                // It rocks as it comes to rest, and turns slowly after that.
                let rocks = (age * 9.0).sin() * 0.5 * (-age * 1.4).exp();
                let turn = Quat::from_rotation_y(age * 0.7) * Quat::from_rotation_x(rocks);
                // Its piece hangs from the top.
                Jet::Away(at + turn * Vec3::Y * 2.3, turn, 1.0 + 0.45 * (age / 0.4).min(1.0))
            }
            None if wait < 45 => Jet::Home,
            None => Jet::Gone,
        };
    }
    if mech.loadout.weapon(Slot::RightHand) != Weapon::Harpoon {
        return;
    }
    let mount = mech.weapons[Slot::RightHand.mount()];
    let flying = sim.world.projectiles.iter().find(|shot| shot.weapon == Weapon::Harpoon && usize::from(shot.owner) == index);
    drive.spear = if let Some(line) = mech.line {
        let was = match drive.spear {
            Jet::Away(_, turn, _) => turn,
            _ => Quat::IDENTITY,
        };
        // It goes along with whoever it is in.
        let at = match line.to.map(usize::from) {
            Some(to) => shown[to].position + vec3(line.at) - vec3(sim.world.unit(to).position),
            None => vec3(line.at),
        };
        let away = (at - shown[index].position - Vec3::Y * 9.0).normalize_or(Vec3::NEG_Z);
        let turn = was.slerp(Transform::default().looking_to(away, Vec3::Y).rotation, 1.0 - (-6.0 * seconds).exp());
        let deep = if line.to.is_some() { TIP + 1.6 } else { TIP };
        Jet::Away(at - turn * Vec3::NEG_Z * deep, turn, 1.25)
    } else if let Some(shot) = flying {
        let velocity = vec3(shot.velocity);
        let turn = Transform::default().looking_to(velocity.normalize_or(Vec3::NEG_Z), Vec3::Y).rotation;
        let at = vec3(shot.position) - velocity * behind.min(f32::from(shot.age)) / TICKS_PER_SECOND as f32;
        Jet::Away(at, turn, 1.25)
    } else if mount.wait < LOADED || mount.windup > 0 {
        Jet::Home
    } else {
        Jet::Gone
    };
}

/// What there is to put a foot on round a mech.
fn ground_near(sim: &Sim, at: Vec3) -> Ground {
    /// As far as the feet of the widest mech go, and a step.
    const REACH: f32 = 14.0;
    let boxes = sim.world.solids().map(|solid| (vec3(solid.min), vec3(solid.max)));
    let near = boxes.filter(|(min, max)| (at.xz() - at.xz().clamp(min.xz(), max.xz())).length_squared() < REACH * REACH);
    let flat = |at: mech_sim::Vec2Fp| Vec2::new(at.x.to_num(), at.z.to_num());
    let belts = sim.world.arena.lanes.iter().map(|lane| Belt { min: flat(lane.min), max: flat(lane.max), flow: flat(lane.flow) });
    Ground { floor: Some(sim.world.arena.floor.to_num()), blocks: near.collect(), belts: belts.collect() }
}

/// Moves every body on to this frame, and lets loose whatever it throws off.
fn pose(
    time: Res<Time>,
    fixed: Res<Time<Fixed>>,
    sim: Res<Sim>,
    shown: Res<Shown>,
    engines: Res<Engines>,
    mut happened: MessageReader<Happened>,
    mut owed: ResMut<Owed>,
    mut effects: ResMut<Fx>,
    view: Res<ViewTuning>,
    (severed, finish, combat, chains): (Res<Severed>, Res<Finish>, Res<Combat>, Res<Chains>),
    mut bodies: Query<(&mut Drawn, &mut Body)>,
) {
    let seconds = time.delta_secs();
    let happened: Vec<mech_sim::Event> = happened.read().map(|Happened(event)| *event).collect();
    let fx = &mut *effects;
    owed.0 = (owed.0 + seconds).min(0.1);
    let steps = (owed.0 / STEP) as u32;
    owed.0 -= steps as f32 * STEP;
    for (mut drawn, mut body) in &mut bodies {
        if drawn.mech >= sim.world.mechs.len() {
            // Nobody drives it at the moment.
            drawn.present = false;
            continue;
        }
        // A pause holds everything still, but there has to be something to hold.
        if seconds == 0.0 && drawn.posed {
            continue;
        }
        let Drawn { mech: index, act, spray, posed, present } = &mut *drawn;
        let (everybody, mech, engines) = (&shown.0, &sim.world.mechs[*index], &engines.0[*index]);
        let shown = &everybody[*index];
        for event in &happened {
            match event.kind {
                EventKind::Blocked { .. } if event.mech == *index => act.met = Some((Met::Caught, 0.0)),
                EventKind::Parried { .. } if event.mech == *index => act.met = Some((Met::Parried, 0.0)),
                EventKind::Blocked { by, .. } | EventKind::Parried { by, .. } if by == *index => {
                    act.met = Some((Met::Thrown, 0.0))
                }
                EventKind::Clash { with, .. } if event.mech == *index || with == *index => act.met = Some((Met::Locked, 0.0)),
                _ => {}
            }
        }
        for event in happened.iter().filter(|event| event.mech == *index) {
            match event.kind {
                EventKind::Landed { speed } => act.land(speed.to_num()),
                EventKind::Launched {
                    weapon: weapon @ (Weapon::Scatter | Weapon::Cluster | Weapon::Shell | Weapon::Harpoon),
                    mount,
                    ..
                } => {
                    act.aiming = 1.2;
                    let left = usize::from(mount) == Slot::LeftHand.mount();
                    let kick = &mut act.drive.recoil[usize::from(left)];
                    // All the slugs of a scatter cannon leave at once, and kick once.
                    if *kick < 1.0 {
                        body.recoil(left, if weapon == Weapon::Shell { 1.25 } else { 1.0 });
                    }
                    *kick = 1.0;
                    if mech.loadout.two_handed() {
                        // As in `Mech::muzzle`: left, right, middle, and the middle one for grapeshot.
                        let left = mech.weapons[Slot::RightHand.mount()].left;
                        let bore = match left {
                            2 if weapon == Weapon::Shell => 0,
                            1 if weapon == Weapon::Shell => 2,
                            _ => 1,
                        };
                        act.drive.bores[bore] = 1.0;
                        act.drive.kick = 0.5;
                    }
                }
                // It hammers away at the arm that holds it, never twice the same.
                EventKind::Launched { weapon: Weapon::Rotary, mount, .. } => {
                    act.aiming = 1.2;
                    if usize::from(mount) != mech_sim::CHEST {
                        let left = usize::from(mount) == Slot::LeftHand.mount();
                        act.drive.recoil[usize::from(left)] = 1.0;
                        body.recoil(left, spray.dice.range(0.05, 0.16));
                    }
                }
                // Each slug throws the whole arm back, and the bolt with it.
                EventKind::Launched { weapon: Weapon::Slug, .. } => {
                    act.aiming = 1.6;
                    act.drive.bolt = 0.8;
                    body.recoil(false, 0.55);
                }
                EventKind::Launched { weapon: Weapon::Plasma, mount, .. } => {
                    act.aiming = 1.2;
                    body.recoil(usize::from(mount) == Slot::LeftHand.mount(), 0.85);
                }
                EventKind::Hammered { .. } => (act.drive.struck, act.drive.drawn, act.holds) = (1.0, 0.0, 0.16),
                EventKind::Lobbed { .. } => act.drive.tubes = 1.0,
                // What falls or rains was fired long ago.
                EventKind::Launched { weapon: Weapon::Mortar | Weapon::Bomblet | Weapon::Drone, .. } => {}
                EventKind::Pierced { .. } => (act.aiming, act.drive.kick, act.drive.bolt) = (1.4, 2.4, 1.0),
                EventKind::Needled { sharp, .. } => (act.aiming, act.drive.kick) = (1.2, if sharp { 1.4 } else { 0.9 }),
                // Nobody aims a storm. Only the left arm throws.
                EventKind::Primed { .. }
                    if mech.loadout.weapon(Slot::RightHand) == Weapon::Sting && mech.storm(&sim.world.rig(*index)).is_some() => {}
                EventKind::CannonWindup
                | EventKind::PlasmaWindup
                | EventKind::Launched { .. }
                | EventKind::BeamCharging
                | EventKind::Primed { .. } => {
                    act.aiming = 1.2;
                    if mech.loadout.two_handed()
                        && let EventKind::Launched { weapon: Weapon::Cannon, .. } = event.kind
                    {
                        act.drive.kick = 1.1;
                    }
                }
                EventKind::BeamFired if mech.has_twins() => {
                    (act.aiming, act.drive.recoil) = (1.2, [1.0; 2]);
                    [false, true].into_iter().for_each(|left| body.recoil(left, 1.1));
                }
                EventKind::BeamFired if mech.loadout.weapon(Slot::RightHand) == Weapon::Swell => {
                    (act.aiming, act.drive.kick) = (1.6, 2.4);
                }
                EventKind::BeamFired => (act.aiming, act.drive.kick) = (1.2, 1.5),
                EventKind::TwinFired { mount } => {
                    let left = usize::from(mount) == Slot::LeftHand.mount();
                    (act.aiming, act.drive.recoil[usize::from(left)]) = (1.2, 1.0);
                    body.recoil(left, 0.9);
                }
                EventKind::Shocked { .. } => body.flash = 0.5,
                EventKind::Hit { damage, at, weapon, by, .. } => {
                    let damage = damage.to_num::<f32>();
                    // A beam pushes, and everything else strikes.
                    if !matches!(weapon, Weapon::Beam | Weapon::Coil | Weapon::Swell | Weapon::Twin | Weapon::Fan) {
                        let way = vec3(mech.middle()) - vec3(sim.world.unit(by).middle());
                        // Small ones are felt more than their share, or most fights would leave it standing there like a post.
                        let hard = (damage / 260.0).powf(0.75).min(1.3);
                        body.jolt(way.normalize_or(Vec3::NEG_Y), hard, vec3(at) - vec3(mech.middle()));
                    }
                    body.flash = (0.08 + damage / 500.0).min(0.4);
                    body.scorch(vec3(at) - vec3(mech.position) + shown.position, (0.8 + damage / 90.0).min(3.5));
                }
                EventKind::Struck { .. } => {
                    body.flash = 0.6;
                    places::refinery::strike(fx, shown.position, &mut spray.dice);
                }
                // The rest of it leaves in one piece.
                EventKind::Withdrew { .. } => {
                    body.flash = 0.6;
                    fx.explosion(shown.position + Vec3::Y * 12.0, 15.0, &mut spray.dice);
                }
                EventKind::Destroyed { .. } if severed.just_now(*index) => {}
                EventKind::Destroyed { .. } => {
                    fx.explosion(shown.position + Vec3::Y * 9.0, 24.0, &mut spray.dice);
                    for _ in 0..4 {
                        let away = spray.dice.ball() * Vec3::new(14.0, 9.0, 14.0);
                        fx.explosion(shown.position + Vec3::Y * 10.0 + away, 12.0, &mut spray.dice);
                    }
                }
                _ => {}
            }
        }
        *present = sim.world.is_there(*index);
        if !*present {
            // Whatever comes back is a new machine.
            *act = Act::default();
            body.hurt = [0.0; PLACES];
            continue;
        }
        let rig = sim.world.rig(*index);
        let tuning = &rig.body;
        let pace = Pace { walk: tuning.walk_speed.to_num::<f32>().max(1.0), boost: tuning.boost_speed.to_num::<f32>().max(1.0) };
        // Standing on a cargo track, it goes nowhere as far as its legs can tell.
        let lane = sim.world.arena.lanes.iter().find(|lane| mech.grounded && lane.carries(mech.position));
        let over = shown.velocity - lane.map_or(Vec3::ZERO, |lane| Vec3::new(lane.flow.x.to_num(), 0.0, lane.flow.z.to_num()));
        if mech.grounded && sim.watching().is_some_and(|(who, _)| who == *index) {
            act.show_fan();
        }
        act.read(
            mech,
            &rig,
            (sim.in_space(), sim.world.about_to_catch(*index), chains.of(*index)),
            pace,
            (shown, over, spray.floor),
            (engines, view.burn_flame),
            (seconds, fixed.overstep_fraction()),
        );
        // Whoever has been standing there with a shield up raised it long ago.
        if mech.guard().is_some() && sim.world.comes_in(*index).is_some_and(|left| left > 0) {
            act.drive.guard = 1.0;
        }
        // Where the barrels were a frame ago, moved along with the mech.
        let guns = [false, true].map(|left| body.gun(left).0 - body.at + shown.position);
        let burns = combat.burns(&sim.world, *index, guns, 1.0 - fixed.overstep_fraction());
        act.take_aim(&sim, *index, shown, burns, guns[0], seconds);
        act.grapple(mech, grab::reaches(&sim.world, *index), seconds);
        if greatsword::has_one(mech) {
            act.swing_sword(sim.world.reaping(*index), sim.world.vow(*index), seconds);
        }
        if rig.weapons[Slot::Shoulders.mount()].mortar_ranks > 0 {
            act.order(&sim.world, *index, seconds);
        }
        if rig.body.ember_speed > 0 {
            act.kindle(mech.kindled(&rig.body).to_num(), sim.world.comes_in(*index), sim.world.reaping(*index), seconds);
        }
        let turn = Quat::from_rotation_y(shown.body_yaw) * Quat::from_rotation_x(act.climb + act.flung);
        let ripping = sim.world.rips(*index);
        let stands = halyard::stands(&sim.world, *index).or_else(|| rip::stands(&sim.world, *index));
        if let Some(stands) = stands {
            act.drive.swing = if ripping.is_some_and(|ripping| !rip::goes_down(ripping)) { Swing::Rip } else { Swing::Drag };
            act.drags.0 = if act.drags.1 < 0.05 { stands } else { act.drags.0.slerp(stands, 1.0 - (-12.0 * seconds).exp()) };
        }
        toward(&mut act.drags.1, if stands.is_some() { 1.0 } else { 0.0 }, 10.0, 6.0, seconds);
        let turn = turn.slerp(act.drags.0, act.drags.1);
        if let Some(swing) = rip::swings(&sim.world, *index, turn, fixed.overstep_fraction()) {
            act.drive.swing = swing;
        }
        if let Some(swing) = finish.swing(*index, turn) {
            act.drive.swing = swing;
        }
        act.drive.thrust *= finish.throttle(*index) * crate::plunge::throttle(&sim.world);
        act.drive.unarmed = sim.world.plunge().is_some_and(mech_sim::Plunge::is_bare);
        let armor = tuning.armor_max.to_num::<f32>().max(1.0);
        let worn = 1.0 - mech.armor.to_num::<f32>() / armor;
        act.drive.damage = worn * 0.6;
        for (hurt, taken) in body.hurt.iter_mut().zip(mech.part_damage) {
            // A quarter of all it can take, in one place, wrecks that place.
            *hurt = (taken.to_num::<f32>() / armor * 4.0).min(1.0);
        }
        if carapace::has_one(mech) {
            let drive = &mut act.drive;
            carapace::send(&mut drive.drones, &mut drive.plates, mech, &body, shown.position, seconds);
            let own = &sim.world.rig(*index).weapons[Slot::LeftHand.mount()];
            toward(&mut drive.shell, mech.guard_left(own).to_num(), 9.0, 9.0, seconds);
        } else {
            fly(&mut act.drive.drones, &sim, *index, shown.position, 1.0 - fixed.overstep_fraction(), seconds);
        }
        send(&mut act.drive, &sim, everybody, *index, 1.0 - fixed.overstep_fraction(), seconds);
        if *index == PLAYER
            && let Some((way, kick)) = great_cannon::held(&sim, fixed.overstep_fraction())
        {
            (act.drive.finisher, act.drive.kick) = (Some(way), kick);
            act.drive.aims.burns = [great_cannon::burns(&sim), None];
        } else {
            act.drive.finisher = None;
        }
        body.drive = act.drive;
        // On its back it stands on nothing.
        body.grounded = mech.grounded && act.lies < 0.2;
        body.turn = turn;
        // It tips about its middle, not its feet.
        let middle = Vec3::Y * 9.0;
        body.at = shown.position + middle - body.turn * middle - Vec3::Y * SINKS * act.lies;
        body.manner =
            Manner { heft: view.heft, hips: view.hip_turn, footing: view.footing.clamp(0.0, 1.0), blade: view.blade_body };
        (body.going, body.over, body.weightless) = (shown.velocity, over, sim.in_space());
        if body.on_four() {
            body.ground = ground_near(&sim, shown.position);
        }
        // Joints are springs, and long steps would make them swing too far.
        let moves = seconds * finish.quickens(*index);
        let parts = (moves / STEP).ceil().max(1.0);
        for _ in 0..parts as u32 {
            body.step(moves / parts);
        }
        body.shed(mech.core.molted);
        if !*posed {
            *posed = true;
            for _ in 0..180 {
                body.step(STEP);
            }
        }

        spray.now = fx.now;
        spray.velocity = shown.velocity;
        spray.floor = floor_under(&sim, shown.position);
        spray.wet = spray.floor < 0.5 && sim.world.arena.ground == Stuff::Water;
        for event in happened.iter().filter(|event| event.mech == *index) {
            match event.kind {
                EventKind::Afterburner { charge } => {
                    act.torn = false;
                    spray.blast(&body, fx, engines.exhaust, 0.55 + 0.45 * charge.to_num::<f32>());
                }
                EventKind::BurnsAstern => spray.blast(&body, fx, engines.exhaust, 0.9),
                EventKind::BladeSwung { strike: Strike::Lunge } if mech.blade.lunging() => {
                    spray.dodge(&body, fx, vec3(mech.blade.way), 1.0);
                }
                EventKind::BladeSwung { strike: Strike::Sweep } => {
                    if let Some(step) = mech.blade.steps_in() {
                        spray.dodge(&body, fx, vec3(step).normalize_or_zero(), 0.55);
                    }
                }
                // It throws out a good deal more, all at once.
                EventKind::WellTimed => spray.blast(&body, fx, engines.exhaust, 0.45),
                EventKind::QuickBoost { direction } => {
                    let way = Vec3::new(direction.x.to_num(), mech.quick_rise.to_num(), direction.z.to_num());
                    spray.dodge(&body, fx, way, 1.0);
                }
                EventKind::Leapt { direction } => spray.blast(&body, fx, -vec3(direction), 0.5),
                EventKind::Reversed { direction } => spray.dodge(&body, fx, vec3(direction), 0.55),
                EventKind::Landed { speed } => spray.touch_down(&body, fx, (speed.to_num::<f32>() / 95.0).min(1.0)),
                EventKind::Vaulted => spray.dodge(&body, fx, Vec3::Y, 1.0),
                EventKind::Jumped => spray.dust(&body, fx, 16, 26.0, 0.3),
                EventKind::HitWall { .. } => spray.touch_down(&body, fx, 1.0),
                // In the flame of somebody else's engines, or thrown back by one.
                EventKind::Singed { by, .. } | EventKind::Blasted { by, .. } if sim.world.is_mech(by) && !mech.grab.busy() => {
                    let way = shown.position - vec3(sim.world.mechs[by].position);
                    let hard = if matches!(event.kind, EventKind::Blasted { .. }) { 1.0 } else { 0.4 };
                    spray.singe(&body, fx, way.normalize_or(Vec3::Y), hard);
                }
                _ => {}
            }
        }
        // A full launch tears through the air a moment later, and drags the dust along under it.
        let surge: f32 = mech.surge(&sim.world.tuning_of(*index)).to_num();
        let fast = shown.velocity.length();
        if surge > 0.35 && fast > TEARS && !act.torn {
            act.torn = true;
            spray.tear(&body, fx, shown.velocity / fast, surge);
        }
        // The one that all four come down in is dressed by the landing itself.
        for (at, hard) in body.footfalls().into_iter().filter(|_| *posed) {
            spray.tread(fx, at, hard);
        }
        for _ in 0..steps {
            if mech.charging {
                spray.charge(&body, fx, mech.charge.to_num());
            }
            spray.wake(&body, fx);
            if surge > 0.2 {
                spray.drag_along(&body, fx, surge);
            }
            spray.sparks(&body, fx, body.drive.damage);
            let speed = over.xz().length();
            if mech.grounded && !mech.loadout.floats() && speed > 35.0 {
                // Skating strikes a few sparks. Digging in from speed strikes a lot.
                spray.skid(&body, fx, if body.drive.brake > 0.3 { smooth(35.0, 140.0, speed) } else { 0.12 });
            }
        }
    }
}

/// Fire and sparks age behind the menu too, or the first shots fired there would flash forever.
fn burn_on(time: Res<Time>, mut effects: ResMut<Fx>) {
    effects.now = time.elapsed_secs();
}

/// Behind the menu the player's mech stands still. In the editor it is the one that is worked on, and it
/// shows off what is being picked.
fn stand(
    time: Res<Time<Real>>,
    editor: Res<Editor>,
    stage: Res<Stage>,
    sim: Res<Sim>,
    mut bodies: Query<(&mut Drawn, &mut Body)>,
) {
    let seconds = time.delta_secs().min(0.05);
    let (who, slot) = if editor.is_open() { (sim.fight().lead(editor.who()), editor.slot()) } else { (PLAYER, None) };
    for (mut drawn, mut body) in &mut bodies {
        drawn.present = drawn.mech == who;
        // The fight has to put it back where it was.
        drawn.posed = false;
        if !drawn.present {
            continue;
        }
        let show = |on: bool| if on { 1.0 } else { 0.0 };
        let d = &mut drawn.act.drive;
        let armed = slot.is_some_and(|slot| matches!(slot, Slot::RightHand | Slot::LeftHand | Slot::Arms));
        let pose = if editor.is_open() { editor.pose() } else { Pose::Ease };
        let stands = |other: Pose| show(pose == other);
        toward(&mut d.land, stands(Pose::Knee), 5.0, 4.0, seconds);
        toward(&mut d.skate, stands(Pose::Skate), 4.0, 4.0, seconds);
        toward(&mut d.charge, 0.9 * stands(Pose::Launch), 4.0, 4.0, seconds);
        toward(&mut d.hover, stands(Pose::Hover), 4.0, 4.0, seconds);
        toward(&mut d.launch, stands(Pose::Flight), 4.0, 4.0, seconds);
        toward(&mut d.aim, show(armed || pose == Pose::Aim), 5.0, 4.0, seconds);
        let running = match pose {
            Pose::Ease | Pose::Aim | Pose::Knee => show(slot == Some(Slot::Engines)),
            Pose::Hover | Pose::Launch => 1.0,
            Pose::Skate => 1.5,
            Pose::Flight => 2.0,
        };
        toward(&mut d.thrust, 0.55 * running, 3.0, 3.0, seconds);
        toward(&mut d.petals, (0.7 * running).min(1.0), 5.0, 5.0, seconds);
        toward(&mut d.vanes, running.min(1.0), 3.0, 2.0, seconds);
        toward(&mut d.heat, (0.6 * running).min(1.0), 2.0, 1.0, seconds);
        toward(&mut d.open, 0.7 * show(armed), 3.0, 2.0, seconds);
        // Whatever is behind the plates of a torso is worth a look, too.
        let bared = show(slot == Some(Slot::Torso));
        d.gates = (d.gates + (bared * 2.0 - 1.0) * seconds / (GATES_OPEN * 2.0)).clamp(0.0, 1.0);
        toward(&mut d.chest, 0.35 * bared, 2.0, 2.0, seconds);
        toward(&mut d.storm, 0.6 * show(slot == Some(Slot::RightHand)), 2.0, 1.5, seconds);
        let storm = d.storm;
        // Parts that move stand as they do at work.
        let flies = matches!(pose, Pose::Flight | Pose::Launch);
        let armed_fan = matches!(slot, Some(Slot::RightHand | Slot::LeftHand)) || pose == Pose::Aim;
        let fins = show(slot == Some(Slot::Engines) || pose == Pose::Flight || armed_fan);
        toward(&mut d.primed, 0.6 * show(armed_fan), 2.5, 2.0, seconds);
        let primed = d.primed;
        let sweep = if pose == Pose::Flight { 42.0 } else { 16.0 };
        let shield = show(slot == Some(Slot::Arms) && !flies);
        let visor = show(slot == Some(Slot::Head) || pose == Pose::Aim);
        let flaps = show(slot == Some(Slot::Legs) && !flies);
        let scales = show(slot == Some(Slot::Torso)).max(if flies { 0.7 } else { 0.0 });
        let (aim, thrust, petals, vanes, heat, open) = (d.aim, d.thrust, d.petals, d.vanes, d.heat, d.open);
        let (gates, chest) = (d.gates, d.chest);
        let (land, skate, charge, hover, launch) = (d.land, d.skate, d.charge, d.hover, d.launch);
        let great = Some(stage.turn * Vec3::NEG_Z);
        body.shed(false);
        body.drive = Drive {
            aim,
            thrust,
            petals,
            vanes,
            heat,
            open,
            great,
            gates,
            chest,
            land,
            skate,
            charge,
            hover,
            launch,
            storm,
            fins,
            primed,
            sweep,
            shield,
            visor,
            flaps,
            scales,
            ..default()
        };
        *d = body.drive;
        (body.hurt, body.grounded, body.turn) = ([0.0; PLACES], pose.height() == 0.0, stage.turn);
        // Boosting on the spot, it is the air that goes by.
        let passes = match pose {
            Pose::Skate => 70.0,
            Pose::Flight => 130.0,
            _ => 0.0,
        };
        let share = 1.0 - (-2.5 * seconds).exp();
        let wind = stage.turn * Vec3::NEG_Z * passes;
        (body.going, body.weightless) = (body.going.lerp(wind, share), sim.in_space());
        // It rises, and comes down again.
        let up = if editor.is_open() { body.at.y - stage.at.y } else { 0.0 };
        let share = 1.0 - (-3.0 * seconds).exp();
        let up = up.clamp(0.0, 10.0);
        body.at = stage.at + Vec3::Y * (up + (pose.height() - up) * share);
        let parts = (seconds / STEP).ceil().max(1.0);
        for _ in 0..parts as u32 {
            body.step(seconds / parts);
        }
        drawn.spray.now = time.elapsed_secs();
    }
}

/// Says what the engines of each mech burn in.
fn kindle(sim: Res<Sim>, designs: Res<Designs>, mut bodies: Query<&mut Drawn>) {
    for mut drawn in bodies.iter_mut().filter(|drawn| sim.fight().has(drawn.mech)) {
        drawn.spray.burns = burns(&designs, sim.fight(), drawn.mech);
    }
}

pub fn burns(designs: &Designs, fight: Fight, mech: usize) -> Burns {
    Burns(designs.paint(fight.role(mech)).and_then(Paint::flame))
}

/// What is surely no part of a mech, so that it can be moved along with them.
type OfMechs = (Without<EngineLight>, Without<Piece>, Without<Camera3d>);

/// The drawn parts of mechs, to put them where the joints are and to tell their shaders how they are doing.
#[derive(SystemParam)]
pub struct Parts<'w, 's> {
    children: Query<'w, 's, &'static Children>,
    parts: Query<'w, 's, (&'static mut Transform, &'static mut Visibility), OfMechs>,
    tags: Query<'w, 's, &'static mut MeshTag>,
}

impl Parts<'_, '_> {
    /// All of one mech, or nothing of it if it isn't `present`.
    pub fn place(&mut self, body: &Body, present: bool) {
        for (name, part, at) in body.placed() {
            if let Ok((mut transform, mut visibility)) = self.parts.get_mut(part) {
                *transform = if present { at } else { at.with_scale(Vec3::ZERO) };
                // What is tucked away in the armor, or lost, costs nothing.
                let seen = transform.scale.max_element() > 0.01;
                visibility.set_if_neq(if seen { Visibility::Inherited } else { Visibility::Hidden });
            }
            let tag = body.tag(name);
            for child in self.children.get(part).into_iter().flatten() {
                if let Ok(mut shown) = self.tags.get_mut(*child)
                    && shown.value != tag
                {
                    shown.value = tag;
                }
            }
        }
    }
}

/// Where engines burn, and how strongly, from 0 to 1.
#[derive(Resource, Default)]
pub struct Exhausts(pub Vec<(Vec3, f32)>);

fn place(
    bodies: Query<(&Drawn, &Body)>,
    mut parts: Parts,
    mut lights: Query<(&EngineLight, &mut PointLight, &mut Transform)>,
    mut burning: ResMut<Exhausts>,
) {
    bodies.iter().for_each(|(drawn, body)| parts.place(body, drawn.present));
    burning.0.clear();
    for (light, mut lamp, mut at) in &mut lights {
        let Some((drawn, body)) = bodies.iter().find(|(drawn, _)| drawn.mech == light.0) else { continue };
        let [(right, way, _), (left, ..)] = body.exhausts();
        at.translation = (right + left) / 2.0 + way * 5.0;
        let (thrust, charge) = if drawn.present { (body.drive.thrust, body.drive.charge) } else { (0.0, 0.0) };
        burning.0.push((at.translation + way * 5.0, thrust.max(charge * 0.7)));
        lamp.intensity = 1.5e7 * thrust.max(charge * 0.6).powi(3);
        // Charging burns blue white; the flame itself is orange.
        let blue = charge * (1.0 - thrust).max(0.0);
        let color = Vec3::new(1.0 - 0.35 * blue, 0.6 + 0.2 * blue, 0.32 + 0.68 * blue);
        lamp.color = Color::srgb_from_array(drawn.spray.burns.light(color).to_array());
    }
}

/// In the editor, what leaves a gun whose color is being picked: shot after shot, slow enough to look at.
fn show_shots(
    time: Res<Time<Real>>,
    editor: Res<Editor>,
    sim: Res<Sim>,
    designs: Res<Designs>,
    sides: Sides,
    bodies: Query<(&Drawn, &Body)>,
    mut effects: ResMut<Fx>,
) {
    const EVERY: f32 = 0.9;
    let Some(slot) = editor.shots() else { return };
    let unit = sim.fight().lead(editor.who());
    let Some((_, body)) = bodies.iter().find(|(drawn, _)| drawn.mech == unit) else { return };
    let plasma = designs.shown(editor.who()).loadout.weapon(slot) == mech_sim::Weapon::Plasma;
    let colors = sides.of(unit, slot.mount());
    let color = if plasma { colors.plasma } else { colors.hot };
    let (muzzle, _) = body.gun(slot == Slot::LeftHand);
    let way = body.turn * Vec3::NEG_Z;
    let since = time.elapsed_secs() % EVERY;
    let at = muzzle + way * since * 26.0;
    if plasma {
        effects.glow(at, 3.6, color);
        effects.glow(at, 1.5, color * 0.5 + 3.0);
    } else {
        effects.beam(at, at + way * 7.0, 0.9, color, time.elapsed_secs());
    }
    effects.glow(muzzle, 4.0, color * (1.0 - since / EVERY).powi(2));
}

/// The flames themselves. Everything else that burns was let loose earlier.
pub fn flames(bodies: Query<(&Drawn, &Body)>, mut effects: ResMut<Fx>, mut retros: ResMut<Retros>) {
    // Only the player ever burns astern.
    let astern = bodies.iter().find(|(drawn, body)| drawn.present && body.drive.astern > 0.0);
    *retros = astern.map_or_else(Retros::default, |(_, body)| Retros { jets: body.exhausts(), strong: body.drive.astern });
    for (drawn, body) in bodies.iter().filter(|(drawn, _)| drawn.present) {
        drawn.spray.engines(body, &mut effects);
    }
}

#[cfg(test)]
mod barrels;

#[cfg(test)]
mod clearance;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Role;
    use mech_art::models::block_name;

    /// The names in a file of models, which are in the text at its front.
    fn names(file: &str) -> String {
        let file = std::fs::read(format!("{}/../mech-assets/assets/models/{file}", env!("CARGO_MANIFEST_DIR"))).unwrap();
        let length = u32::from_le_bytes(file[12..16].try_into().unwrap()) as usize;
        String::from_utf8(file[20..20 + length].to_vec()).unwrap()
    }

    /// Or it would be worked out all over again in the middle of the fight.
    #[test]
    fn an_ace_is_foreseen_as_they_come() {
        let undertow = Design::find("undertow").unwrap().loadout;
        for (ace, beaten) in Ace::ALL.into_iter().flat_map(|ace| (0..3).map(move |beaten| (ace, beaten))) {
            let sim = Sim::new(default(), Fight::BATTLE, default(), &[undertow, default()]).against(Some(ace), beaten);
            let coming: Vec<_> = aces::to_come(&sim).map(|guest| Made::by(guest.design(), 1)).collect();
            for place in [0, 1] {
                let mut designs = Designs::named(&[None, None]);
                designs.wins = 5;
                let mut guest = aces::to_come(&sim).next().unwrap();
                guest.role = Role { side: 1, place };
                designs.guest = Some(guest);
                let mech = Fight::BATTLE.lead(1) + place;
                assert!(coming == [Made::of(&designs, Fight::BATTLE, mech)], "{ace:?} after {beaten}");
            }
        }
    }

    /// Once an ace is gone, whoever they stood in for is put together again.
    #[test]
    fn who_an_ace_stands_in_for_is_foreseen_too() {
        let sim = Sim::new(default(), Fight::BATTLE, default(), &[default(); 2]).against(Some(Ace::Hush), 0);
        let mut designs = Designs::named(&[None, None]);
        let before: Vec<_> = (0..sim.world.mechs.len()).map(|mech| Made::of(&designs, Fight::BATTLE, mech)).collect();
        for place in 0..3 {
            let mut guest = aces::to_come(&sim).next().unwrap();
            guest.role = Role { side: 1, place };
            designs.guest = Some(guest);
            let needed = needed(&designs, &sim);
            for made in before.iter().cloned().chain([Made::of(&designs, Fight::BATTLE, Fight::BATTLE.lead(1) + place)]) {
                assert!(needed.contains(&(made.kit, made.liveries, made.marks, made.extras)), "with the ace in place {place}");
            }
        }
    }

    #[test]
    fn every_block_in_every_arena_has_a_model() {
        let (colony, shipfall) = (names("arena.glb"), names("shipfall.glb"));
        let (drum, refinery) = (names("drum.glb"), names("refinery.glb"));
        for block in blocks(&mech_sim::Place::Colony.arena()) {
            let name = block_name(block.size());
            assert!(colony.contains(&format!("\"{name}\"")), "art/blender/arena.py has to make {name}");
        }
        // Ice is made when the game starts.
        for block in blocks(&mech_sim::Place::Shipfall.arena()).iter().filter(|block| !block.ice) {
            let name = places::shipfall::part_name(block.size());
            assert!(shipfall.contains(&format!("\"{name}\"")), "art/blender/shipfall.py has to make {name}");
        }
        let headlong = names("headlong.glb");
        for block in blocks(&mech_sim::Place::Headlong.arena()) {
            let name = places::headlong::part_name(block.size());
            assert!(headlong.contains(&format!("\"{name}\"")), "art/blender/headlong.py has to make {name}");
        }
        // What a blade cuts of the places themselves.
        for (place, file) in [
            (mech_sim::Place::Shipfall, &shipfall),
            (mech_sim::Place::Headlong, &headlong),
            (mech_sim::Place::Refinery, &refinery),
        ] {
            for spar in place.arena().props().iter().filter(|prop| prop.kind == mech_sim::PropKind::Spar) {
                let name = crate::props_art::spar_name(place, vec3(spar.solid.max) - vec3(spar.solid.min));
                assert!(file.contains(&format!("\"{name}\"")), "{name} is missing in the models of the {}", place.name());
            }
        }
        let drift = names("drift.glb");
        for hulk in &mech_sim::Place::Drift.arena().hulks {
            assert!(drift.contains(&format!("\"{}\"", hulk.name)), "art/blender/drift.py has to make {}", hulk.name);
        }
        for block in blocks(&mech_sim::Place::Drum.arena()) {
            let name = places::drum::building_name(block.size());
            assert!(drum.contains(&format!("\"{name}\"")), "art/blender/drum.py has to make {name}");
        }
        for block in blocks(&mech_sim::Place::Refinery.arena()) {
            let name = places::refinery::part_name(&block);
            assert!(refinery.contains(&format!("\"{name}\"")), "art/blender/refinery.py has to make {name}");
        }
        let own = names("forge.glb");
        for block in blocks(&mech_sim::Place::Forge.arena()) {
            let Some(name) = forge::part_name(block.size()) else { continue };
            let made = own.contains(&format!("\"{name}\"")) || colony.contains(&format!("\"{}\"", block_name(block.size())));
            assert!(made, "art/blender/forge.py has to make {name}");
        }
        // The foot of the cable is one model, and the town is made of the colony's houses.
        let tether = names("tether.glb");
        assert!(tether.contains("\"foot\"") && tether.contains("\"climber\""));
        for block in blocks(&mech_sim::Place::Tether.arena()).iter().filter(|block| !places::tether::is_foot(block)) {
            let (own, house) = (places::tether::part_name(block.size()), block_name(block.size()));
            let made = tether.contains(&format!("\"{own}\"")) || colony.contains(&format!("\"{house}\""));
            assert!(made, "art/blender/tether.py has to make {own}");
        }
        let gravamen = names("gravamen.glb");
        let sections = descent::sections(&descent::mission());
        for name in
            sections.iter().map(|section| section.name).chain(["drive", "heart", "chunk_a", "chunk_b", "great_cannon", "sled"])
        {
            // The left one of a pair is the right one in a mirror.
            let name = name.trim_end_matches("_left");
            assert!(gravamen.contains(&format!("\"{name}\"")), "art/blender/gravamen.py has to make {name}");
        }
        // Its halls hold all of their blocks, and a test in `candlemas.rs` looks at the rest.
        let ship = names("candlemas.glb");
        let halls = [
            "hall_boats",
            "hall_hold",
            "hall_well",
            "hall_window",
            "bulkhead_0",
            "bulkhead_1",
            "bulkhead_2",
            "bulkhead_3",
            "leaf",
            "girder",
            "plate_a",
            "plate_b",
        ];
        let aboard = ["side_low_a", "side_low_b", "side_high_a", "side_high_b", "cab", "runner", "pod", "escort"];
        for name in halls.into_iter().chain(aboard) {
            assert!(ship.contains(&format!("\"{name}\"")), "art/blender/candlemas.py has to make {name}");
        }
        let site = names("spaceport.glb");
        let launch = mech_sim::World::for_mission(mech_sim::MissionKind::Liftoff, default(), default(), default());
        for name in descent::sections(&launch).iter().map(|section| section.name).chain(["clamps", "crane"]) {
            assert!(site.contains(&format!("\"{name}\"")), "art/blender/spaceport.py has to make {name}");
        }
        for name in blocks(&launch.arena)
            .iter()
            .filter(|block| !places::spaceport::is_rock(block) && !places::spaceport::is_clamp(block))
            .map(|block| places::spaceport::part_name(block.size()))
        {
            assert!(site.contains(&format!("\"{name}\"")), "art/blender/spaceport.py has to make {name}");
        }
        let base = names("cantonment.glb");
        let drop = mech_sim::World::for_mission(mech_sim::MissionKind::Freefall, default(), default(), default());
        let whole = ["wall", "dish", "lifter", "lifter_broken", "shell_nose", "shell_petal", "shell_cap", "shell_far"];
        let sections = descent::sections(&drop);
        let stands = blocks(&drop.arena)
            .iter()
            .map(Block::size)
            .filter(|size| !places::cantonment::has_no_model(*size))
            .collect::<Vec<_>>();
        let stands = stands.into_iter().map(places::cantonment::part_name);
        for name in sections.iter().map(|section| section.name).chain(whole).map(String::from).chain(stands) {
            assert!(base.contains(&format!("\"{name}\"")), "art/blender/cantonment.py has to make {name}");
        }
        let outskirts = names("outskirts.glb");
        let town = mech_sim::Place::Outskirts.arena();
        let props: Vec<Vec3> = town.props().iter().map(|prop| vec3(prop.solid.max) - vec3(prop.solid.min)).collect();
        let houses = blocks(&town).iter().map(Block::size).chain(props).map(places::drum::building_name).collect::<Vec<_>>();
        let whole = ["hull", "hatch", "gate", "wheel", "plate", "spar", "shoe", "step", "land", "hills"].map(String::from);
        for name in houses.into_iter().chain(whole) {
            assert!(outskirts.contains(&format!("\"{name}\"")), "art/blender/outskirts.py has to make {name}");
        }
        let station = names("halyard.glb");
        let world = mech_sim::World::for_mission(mech_sim::MissionKind::Breakaway, default(), default(), default());
        let hulks = world.arena.hulks.iter().map(|hulk| hulk.name);
        for name in descent::sections(&world).iter().map(|section| section.name).chain(hulks).chain(["buoy"]) {
            let name = name.trim_end_matches("_left");
            assert!(station.contains(&format!("\"{name}\"")), "art/blender/halyard.py has to make {name}");
        }
        // The wrecks in front of the cannon are those of the drift.
        let cannon = names("umbra.glb");
        for hulk in &mech_sim::Place::Umbra.arena().hulks {
            let there = [&cannon, &drift].iter().any(|made| made.contains(&format!("\"{}\"", hulk.name)));
            assert!(there, "art/blender/umbra.py has to make {}", hulk.name);
        }
        // Its rocks, cliffs and ground are made when it is put up. What is built of steel has a model.
        let cape = names("cape.glb");
        let built = blocks(&mech_sim::Place::Cape.arena()).into_iter().filter(places::cape::is_built);
        let keep = names("keep.glb");
        for name in built.map(|block| places::cape::part_name(block.size())) {
            let name = format!("\"{name}\"");
            assert!(cape.contains(&name) || keep.contains(&name), "art/blender/cape.py or keep.py has to make {name}");
        }
        for name in ["dynamo_petal", "brace", "gate"] {
            let name = format!("\"{name}\"");
            assert!(cape.contains(&name) || keep.contains(&name), "art/blender/cape.py or keep.py has to make {name}");
        }
        let world = mech_sim::World::for_mission(mech_sim::MissionKind::Blowout, default(), default(), default());
        let city = blocks(&world.arena).into_iter().filter(places::bulkhead::is_built).chain(outrush::tops(&world));
        for name in city.map(|block| places::drum::building_name(block.size())) {
            assert!(drum.contains(&format!("\"{name}\"")), "art/blender/drum.py has to make {name}");
        }
    }

    #[test]
    fn a_stance_eases_in_and_out() {
        let mut value = 0.0;
        for _ in 0..60 {
            toward(&mut value, 1.0, 9.0, 3.0, 1.0 / 60.0);
        }
        assert!(value > 0.99 && value <= 1.0);
        toward(&mut value, 0.0, 9.0, 3.0, 1.0 / 60.0);
        assert!(value > 0.9);
    }
}
