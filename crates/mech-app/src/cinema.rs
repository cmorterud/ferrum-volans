//! Moments of a mission that the camera shows by itself: a foot as large as a house that comes down between the
//! roofs, a rocket that leaves the pad. A mission says when one begins, how long it lasts, where the camera is at every
//! moment of it, and whether the player goes on flying. All the rest is here, and the same for every mission.
//!
//! To add one, have the mission's own file give a [`Shot`] from the tick on that it is to begin in, and name that file in
//! [`cue`]. It begins with a tick of the simulation and everything in it follows from the seconds since then, so it is
//! the same in every run and at any frame rate.
//!
//! What holds for all of them: nothing hurts the player while one is on, none is longer than [`LONGEST`], each is seen
//! once in a fight, and a key ends it.

use crate::Draw;
use crate::bindings::{Act, Bindings};
use crate::camera::{self, ChaseCamera};
use crate::controls::Controls;
use crate::finish::Finish;
use crate::hands::Hands;
use crate::interface::Cover;
use crate::scene::Sky;
use crate::sim::{PLAYER, Shown, Sim};
use crate::{menu, mission, ostinato, outrush, roam};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use mech_art::places::outskirts::Walk;
use mech_art::places::spaceport::Ascent;
use mech_sim::{MissionKind, TICKS_PER_SECOND, World};

/// Seconds. Whoever plays wants to play.
pub const LONGEST: f32 = 8.0;
/// How much of the picture's height each of the two bars takes, in percent, while the player has their hands off.
const BARS: f32 = 10.5;

/// The one that a mission has the camera show now, if it has one.
fn cue(world: &World) -> Option<Shot> {
    match world.mission.as_ref()?.kind {
        MissionKind::Aftershock => ostinato::shot(world),
        _ => None,
    }
}

/// What the player does meanwhile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code, reason = "no mission has one yet in which they fly on")]
pub enum Plays {
    /// They fly on, the way they last looked.
    On,
    /// Nobody does anything: neither they nor any other mech. What isn't a mech goes on.
    HandsOff,
}

/// One such moment.
pub struct Shot {
    /// Different from every other of the mission. Each is seen once in a fight, and once more after a restart.
    pub name: &'static str,
    /// Seconds, with those of `blends` in them.
    pub lasts: f32,
    /// Seconds in which the camera goes there from where it was, and back again. 0 is a cut, which is better if it is
    /// far away or something is in between.
    pub blends: [f32; 2],
    pub plays: Plays,
    pub view: View,
}

/// Where the camera is, so many seconds after the shot began. It can keep whatever it has to know about the moment that
/// was.
pub type View = Box<dyn Fn(&Scenery, f32) -> Frame + Send + Sync>;

/// What a view can go by. All of it is where this frame shows it, between two ticks. A place that has more that moves
/// adds it here.
#[derive(SystemParam)]
pub struct Scenery<'w> {
    pub sim: Res<'w, Sim>,
    #[allow(dead_code, reason = "for the missions to come")]
    pub shown: Res<'w, Shown>,
    /// The fortress that walks.
    pub walk: Res<'w, Walk>,
    /// The rocket on its way up.
    #[allow(dead_code, reason = "for the missions to come")]
    pub ascent: Res<'w, Ascent>,
}

/// One picture of the camera.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub eye: Vec3,
    /// What is in the middle of it.
    pub at: Vec3,
    /// How much it takes in from top to bottom, in degrees. The chase camera has about 60.
    pub lens: f32,
    /// How hard it shakes, from 0 to 1.
    pub shakes: f32,
}

/// From 0 to 1 and slow at both ends, for whatever has to go from one place to another.
pub fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

struct Playing {
    shot: Shot,
    /// The tick it began in, and the one that somebody had enough of it in.
    from: u32,
    cut: Option<u32>,
}

impl Playing {
    /// When it is over, in seconds from its beginning.
    fn ends(&self) -> f32 {
        self.cut.map_or(self.shot.lasts, |cut| (seconds(cut - self.from) + self.shot.blends[1]).min(self.shot.lasts))
    }

    /// How much of the picture is its own after so many seconds, from 0 to 1.
    fn share(&self, since: f32) -> f32 {
        let part = |seconds: f32, blend: f32| if blend > 0.0 { smooth(seconds / blend) } else { 1.0 };
        part(since, self.shot.blends[0]).min(part(self.ends() - since, self.shot.blends[1]))
    }

    /// Whether the camera is on its way back.
    fn leaves(&self, since: f32) -> bool {
        self.cut.is_some() || since >= self.shot.lasts - self.shot.blends[1]
    }
}

fn seconds(ticks: u32) -> f32 {
    ticks as f32 / TICKS_PER_SECOND as f32
}

/// The moments of one fight.
#[derive(Default)]
pub struct Stage {
    playing: Option<Playing>,
    seen: Vec<&'static str>,
    tick: u32,
}

impl Stage {
    /// Before each tick: ends what is over and begins what is due. Not while time is slow for something else, which would be
    /// lost: `free` says that nothing is.
    pub fn direct(&mut self, world: &World, free: bool) {
        let commit = &world.mechs[PLAYER].commit;
        let free = free && !commit.poised && !commit.under_way();
        self.follow(world.tick, cue(world).filter(|_| free));
    }

    fn follow(&mut self, tick: u32, cue: Option<Shot>) {
        // Back to the last goal.
        if tick < self.tick {
            self.playing = None;
        }
        self.tick = tick;
        self.playing = self.playing.take().filter(|playing| seconds(tick - playing.from) < playing.ends());
        if let Some(shot) = cue.filter(|shot| self.playing.is_none() && !self.seen.contains(&shot.name)) {
            debug_assert!(shot.lasts <= LONGEST && shot.blends.iter().sum::<f32>() <= shot.lasts, "{}", shot.name);
            self.seen.push(shot.name);
            self.playing = Some(Playing { shot, from: tick, cut: None });
        }
    }

    /// Its name, if there is one.
    pub fn now(&self) -> Option<&'static str> {
        self.playing.as_ref().map(|playing| playing.shot.name)
    }

    /// Whether nobody flies for now. They do again once the camera is on its way back.
    pub fn has_hands_off(&self) -> bool {
        self.playing.as_ref().is_some_and(|playing| playing.shot.plays == Plays::HandsOff) && self.has_the_screen()
    }

    /// Whether the readouts are put away for it.
    pub fn has_the_screen(&self) -> bool {
        self.playing.as_ref().is_some_and(|playing| !playing.leaves(seconds(self.tick - playing.from)))
    }

    /// The player has seen enough.
    pub fn skip(&mut self) {
        let tick = self.tick;
        if let Some(playing) = &mut self.playing {
            playing.cut.get_or_insert(tick);
        }
    }
}

/// One of the two bars that say that this is only to be watched, at the top or not.
#[derive(Component)]
struct Bar;

/// What ends it.
#[derive(Component)]
struct Way;

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, build)
        .add_systems(PreUpdate, skip.after(bevy::input::InputSystems))
        .add_systems(
            Update,
            show.in_set(Draw::Camera).after(camera::follow).run_if(
                not(menu::on_stage).and_then(not(roam::flying)).and_then(not(mission::outside)).and_then(not(outrush::closing)),
            ),
        )
        .add_systems(Update, frame.in_set(Draw::Hud));
}

fn build(mut commands: Commands) {
    let bar = |top: Val, bottom: Val| Node {
        position_type: PositionType::Absolute,
        top,
        bottom,
        width: percent(100),
        height: percent(0),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::FlexEnd,
        overflow: Overflow::clip(),
        ..default()
    };
    let black = BackgroundColor(Color::BLACK);
    commands.spawn((Bar, Cover, bar(px(0), Val::Auto), black, Pickable::IGNORE, GlobalZIndex(-1)));
    commands.spawn((Bar, Cover, bar(Val::Auto, px(0)), black, Pickable::IGNORE, GlobalZIndex(-1)));
    let corner = Node { position_type: PositionType::Absolute, right: px(34), bottom: px(24), ..default() };
    let pale = TextColor(Color::srgba(0.85, 0.9, 0.95, 0.65));
    commands.spawn((Way, Cover, corner, Text::default(), crate::hud::small(16.0), pale, Pickable::IGNORE, Visibility::Hidden));
}

/// Enter ends any of them. So does the key to climb, unless they fly with that.
fn skip(hands: Hands, bindings: Res<Bindings>, controls: Res<Controls>, mut sim: ResMut<Sim>) {
    if !controls.playing || controls.scripted || sim.stage.now().is_none() {
        return;
    }
    let enough = hands.tapped(&[KeyCode::Enter, KeyCode::NumpadEnter], &[GamepadButton::Select]);
    let climb = || hands.does(&bindings, Act::Jump) || hands.tapped(&[], &[GamepadButton::South]);
    if enough || (sim.stage.has_hands_off() && climb()) {
        sim.stage.skip();
    }
}

fn show(
    scenery: Scenery,
    fixed: Res<Time<Fixed>>,
    camera: Single<(&mut Transform, &mut Projection), With<ChaseCamera>>,
    mut sky: Single<&mut Transform, (With<Sky>, Without<ChaseCamera>)>,
) {
    let stage = &scenery.sim.stage;
    let Some(playing) = &stage.playing else { return };
    let since = seconds(stage.tick - playing.from) + fixed.overstep_fraction() / TICKS_PER_SECOND as f32;
    let share = playing.share(since);
    if share <= 0.0 {
        return;
    }
    let Frame { eye, at, lens, shakes } = (playing.shot.view)(&scenery, since);
    let force = 0.04 * shakes * shakes;
    let shake = Quat::from_euler(EulerRot::YXZ, (since * 61.0).sin() * force, (since * 73.0).sin() * force, 0.0);
    let turned = Transform::from_translation(eye).looking_at(at, Vec3::Y).rotation * shake;
    let (mut camera, mut projection) = camera.into_inner();
    camera.translation = camera.translation.lerp(eye, share);
    camera.rotation = camera.rotation.slerp(turned, share);
    if let Projection::Perspective(perspective) = &mut *projection {
        perspective.fov += (lens.to_radians() - perspective.fov) * share;
    }
    sky.translation = camera.translation;
}

/// The bars close in from above and below, and open again as the player gets their mech back.
fn frame(
    time: Res<Time>,
    sim: Res<Sim>,
    controls: Res<Controls>,
    bindings: Res<Bindings>,
    finish: Option<Res<Finish>>,
    mut high: Local<f32>,
    mut bars: Query<&mut Node, With<Bar>>,
    mut way: Single<(&mut Text, &mut Visibility), With<Way>>,
) {
    let shows = sim.stage.has_the_screen() && !controls.idle && !finish.is_some_and(|finish| finish.is_shown());
    let to = if shows && sim.stage.has_hands_off() { BARS } else { 0.0 };
    *high += (to - *high) * (1.0 - (-9.0 * time.delta_secs()).exp());
    if (*high - to).abs() < 0.05 {
        *high = to;
    }
    for mut bar in &mut bars {
        if bar.height != percent(*high) {
            bar.height = percent(*high);
        }
    }
    let (text, visibility) = &mut *way;
    // A scripted run has nobody to press it.
    visibility.set_if_neq(if shows && !controls.scripted { Visibility::Inherited } else { Visibility::Hidden });
    let key = match (sim.stage.has_hands_off(), controls.on_pad) {
        (true, true) => "A",
        (true, false) => bindings.label(Act::Jump).unwrap_or("ENTER"),
        (false, true) => "SELECT",
        (false, false) => "ENTER",
    };
    text.set_if_neq(Text(format!("{key}  skip")));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shot(plays: Plays) -> Shot {
        let view: View = Box::new(|_, _| Frame { eye: Vec3::ZERO, at: Vec3::X, lens: 50.0, shakes: 0.0 });
        Shot { name: "one", lasts: 3.0, blends: [0.5, 1.0], plays, view }
    }

    #[test]
    fn one_goes_there_stays_and_comes_back_once() {
        let mut stage = Stage::default();
        stage.follow(40, Some(shot(Plays::HandsOff)));
        let share = |stage: &Stage, since: f32| stage.playing.as_ref().unwrap().share(since);
        assert_eq!([0.0, 0.25, 0.5, 1.9, 2.5, 3.0].map(|since| share(&stage, since)), [0.0, 0.5, 1.0, 1.0, 0.5, 0.0]);
        for tick in 41..40 + 180 {
            stage.follow(tick, Some(shot(Plays::HandsOff)));
            assert_eq!((stage.now(), stage.has_hands_off()), (Some("one"), tick < 40 + 120), "{tick}");
        }
        for tick in 220..400 {
            stage.follow(tick, Some(shot(Plays::HandsOff)));
            assert!(stage.now().is_none() && !stage.has_the_screen(), "it is seen once");
        }
    }

    #[test]
    fn whoever_has_seen_enough_is_back_at_once_and_without_a_jump() {
        let mut stage = Stage::default();
        stage.follow(0, Some(shot(Plays::On)));
        assert!(stage.has_the_screen() && !stage.has_hands_off(), "they fly on");
        stage.follow(12, None);
        let share = |stage: &Stage, since: f32| stage.playing.as_ref().unwrap().share(since);
        let before = share(&stage, 0.2);
        stage.skip();
        assert_eq!(share(&stage, 0.2), before);
        assert!(!stage.has_the_screen());
        let most = (12..72).map(|tick| share(&stage, seconds(tick + 1)) - share(&stage, seconds(tick))).fold(0.0, f32::max);
        assert!(most < 0.08, "{most}");
        stage.follow(72, None);
        assert!(stage.now().is_none());
    }

    #[test]
    fn a_fight_that_goes_back_leaves_it() {
        let mut stage = Stage::default();
        stage.follow(500, Some(shot(Plays::HandsOff)));
        stage.follow(100, None);
        assert!(stage.now().is_none());
    }

    /// In a real mission, with the player's own hands on the keys.
    #[test]
    fn nobody_flies_and_nobody_is_hurt_while_a_mission_shows_something() {
        use crate::sim::{Fight, Happened, step};
        let mut app = App::new();
        let kind = MissionKind::Aftershock;
        app.insert_resource(Sim::new(kind.place(), Fight::Mission(kind), default(), &[default(); 2]))
            .init_resource::<Controls>()
            .add_message::<Happened>()
            .add_systems(Update, step);
        let mut shown = 0;
        let mut stood = None;
        for _ in 0..900 {
            app.world_mut().resource_mut::<Controls>().tap(mech_sim::Buttons::AFTERBURNER);
            app.update();
            let sim = app.world().resource::<Sim>();
            assert_eq!(sim.world.spared, sim.stage.now().is_some());
            if sim.stage.has_hands_off() {
                shown += 1;
                assert!(!sim.player().charging);
                let armor = *stood.get_or_insert(sim.player().armor);
                assert_eq!(sim.player().armor, armor);
            }
        }
        assert!(shown > 120, "{shown}");
    }
}
