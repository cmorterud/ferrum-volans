//! Keyboard, mouse and gamepad, gathered each frame and handed to the simulation each tick.
//! The stick handling is adapted from `bellum-magnum` (`src/engine/gamepad.ts`).

use crate::bindings::{Act, Bindings};
use crate::loading::Loading;
use crate::pads::{self, Make, Names};
use crate::sim::{PLAYER, Sim, vec3};
use crate::{Options, autotest, view_tuning::ViewTuning};
use bevy::app::{RunFixedMainLoop, RunFixedMainLoopSystems};
use bevy::input::gamepad::{AxisSettings, ButtonSettings, GamepadConnectionEvent, GamepadSettings};
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PresentMode, PrimaryWindow, WindowFocused, WindowMode};
use mech_sim::{Bot, Buttons, Input, MissionKind, Pilot, Slot, World};
use std::f32::consts::{PI, TAU};

/// Looking no further up or down than this keeps the camera from flipping over.
const STEEPEST: f32 = 1.35;
/// Radians per mouse count.
const MOUSE_TURN: f32 = 0.0022;
/// Radians per second at full stick.
const PAD_TURN: f32 = 3.3;
/// Looking up and down is slower than looking round.
const PAD_CLIMB: f32 = 0.7;

/// Seconds after a battle until a gamepad starts it over.
const SEEN: f32 = 1.5;
/// How far a stick has to go to say that the gamepad is in use. One that hangs a little to a side says nothing.
const IN_USE: f32 = 0.5;

#[derive(Resource, Default, Clone)]
pub struct Controls {
    /// Where the camera looks, in radians. The mech aims where it looks.
    pub yaw: f32,
    pub pitch: f32,
    /// Right and forward.
    stick: Vec2,
    held: Buttons,
    /// Pressed since the last tick. A press and release between two ticks still counts.
    tapped: Buttons,
    /// Whether the game is running, as opposed to waiting for a click.
    pub playing: bool,
    /// Play starts in this frame.
    pub begin: bool,
    /// It is over, and the menu has something to say about it.
    pub end: bool,
    /// The world goes on although nobody plays: it is what there is to see behind the menu.
    pub idle: bool,
    /// The player has left the mech standing and flies the camera. The mech gets no orders.
    pub away: bool,
    /// But what it shows is what whoever fought saw, as it is a fight that is watched again.
    pub as_flown: bool,
    /// What the sticks and the mouse say meanwhile: right and forward, and how far to turn.
    pub fly: (Vec2, Vec2),
    /// The gamepad, if that was touched last and not the keys or the mouse.
    pub pad: Option<Make>,
    /// The screen names the buttons of this one whatever is touched, to have pictures of it.
    pub pretends: Option<Make>,
    /// The gamepad that was in use has gone, and the fight waits for it.
    pub lost_pad: bool,
    /// Whether the view turns to follow what is locked.
    pub tracking: bool,
    /// What was already down when play started. It picked something in the menu, and isn't an order.
    stale: Buttons,
    /// Both sticks were clicked together, and neither has a click of its own until both are up again.
    both_sticks: bool,
    pub scripted: bool,
    /// A bot has the mech, in a window that somebody only watches. So it goes on when that isn't the one in use, and leaves
    /// the mouse alone.
    pub watched: bool,
    /// It goes straight to the fight, and for its blade.
    blades: bool,
    /// It goes from building to building and shoots them down.
    pub wrecks: Option<autotest::Wreck>,
    /// It leaves out the script, as the two are after each other from the start.
    grabs: bool,
    /// For a run with `--hews`.
    hews: Option<(u32, mech_sim::Vec3Fp)>,
    /// For a run with `--bursts`.
    bursts: bool,
    /// Plays for the player once a scripted run is through its script.
    stand_in: Option<Bot>,
    /// The same in a mission.
    pilot: Option<Pilot>,
    /// Which of the ways to fly it takes then, in place of the one that is known to get to the end.
    seed: Option<u32>,
    /// What becomes of a move that is being decided on.
    pub choice: Choice,
    /// Whether it has been up for long enough to choose. Whoever was in the middle of firing hasn't chosen yet.
    pub chooses: bool,
    /// Where the move that was last shown goes, whatever it ends with. So that is where it is going to go.
    pub order: Option<Input>,
}

/// What a player makes of a move while time is slow.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Choice {
    #[default]
    Open,
    /// It goes off, with the attack of this trigger, or with none if it is the button for a dash.
    Goes(Buttons),
    /// It is called off.
    Off,
}

impl Controls {
    pub fn on_pad(&self) -> bool {
        self.pad.is_some()
    }

    /// What to call the keys or the buttons that the player has in hand.
    pub fn names<'a>(&self, bindings: &'a Bindings) -> Names<'a> {
        self.pad.map_or(Names::Keys(bindings), Names::Pad)
    }

    /// The view starts out this way, and what is held down now is no order.
    pub fn look_along(&mut self, yaw: u16) {
        (self.yaw, self.pitch) = (f32::from(yaw) / 65_536.0 * TAU, 0.0);
        self.stale = Buttons(!0);
    }

    #[cfg(test)]
    pub fn tap(&mut self, button: Buttons) {
        self.tapped = self.tapped.with(button);
    }

    /// Whether the player wants to get on with it. A scripted run always sees all there is.
    pub fn cuts_short(&self, pressed: Buttons) -> bool {
        !self.scripted && pressed != Buttons::default()
    }

    /// `scripted` plays by itself, with the blade alone if `blades`.
    pub fn new(scripted: bool, blades: bool) -> Self {
        Self { scripted, blades, playing: scripted, ..default() }
    }

    /// Where the move would go as the player has it now.
    pub fn wish(&self) -> Input {
        self.input(Buttons::default())
    }

    /// What a scripted run does with its hands while it decides on a move.
    pub fn plays(&mut self, stick: Vec2, turn: f32, choice: Choice) {
        (self.stick, self.choice) = (stick, choice);
        self.yaw = (self.yaw + turn).rem_euclid(TAU);
    }

    /// The same, but for who flies in a scripted mission.
    #[cfg(test)]
    pub fn flown_by(mut self, seed: u32) -> Self {
        self.pilot = Some(Pilot::new(seed));
        self
    }

    /// The input for one tick.
    pub fn take(&mut self, world: &World) -> Input {
        if world.mechs[PLAYER].commit.poised {
            return match self.choice {
                Choice::Open => self.wish(),
                // Exactly what was shown, and not what the hands have done since.
                Choice::Goes(attack) => Input { buttons: attack, ..self.order.unwrap_or(self.wish()) },
                // It takes the button to be up and down again, which may take two ticks.
                Choice::Off if world.mechs[PLAYER].commit.loose => self.input(Buttons::REPRISAL),
                Choice::Off => self.wish(),
            };
        }
        if self.scripted {
            let input = if let Some(on) = &mut self.wrecks {
                if world.topples() { autotest::topple(world, on) } else { autotest::wreck(world, on) }
            } else if self.bursts {
                autotest::burst(world)
            } else if let Some(watches) = &mut self.hews {
                if world.topples() { autotest::cleave(world) } else { autotest::hew(world, watches) }
            } else if let Some(mission) = &world.mission {
                // One that gets to the end.
                let seed = match mission.kind {
                    MissionKind::Perigee => 7,
                    MissionKind::Breakaway => 16,
                    MissionKind::Flashover => 4,
                    _ => 1,
                };
                self.pilot.get_or_insert_with(|| Pilot::new(self.seed.unwrap_or(seed))).think(world)
            } else if world.tick < autotest::SCRIPT && world.battle.is_none() && !self.blades && !self.grabs {
                autotest::script(world.tick)
            } else {
                let yaw = world.mechs[PLAYER].aim_yaw;
                let eager = if self.blades { 100 } else { 0 };
                let mut input = self.stand_in.get_or_insert_with(|| Bot::new(900, yaw).with_blade(eager)).think(world, PLAYER);
                if world.can_commit(PLAYER) {
                    input.buttons = input.buttons.with(Buttons::REPRISAL);
                }
                input
            };
            return self.flown(input);
        }
        let buttons = self.held.with(std::mem::take(&mut self.tapped));
        self.input(buttons)
    }

    /// The view goes where this looks, for a run that plays by itself.
    pub fn flown(&mut self, input: Input) -> Input {
        self.yaw = f32::from(input.yaw) / 65_536.0 * TAU;
        self.pitch = f32::from(input.pitch) / 65_536.0 * TAU;
        input
    }

    fn input(&self, buttons: Buttons) -> Input {
        let part = |value: f32| (value.clamp(-1.0, 1.0) * 127.0).round() as i8;
        let turn = |radians: f32| (radians / TAU * 65_536.0).round() as i32;
        Input {
            move_right: part(self.stick.x),
            move_forward: part(self.stick.y),
            yaw: turn(self.yaw) as u16,
            pitch: turn(self.pitch) as i16,
            buttons,
        }
    }
}

pub fn plugin(app: &mut App) {
    let options = app.world().resource::<Options>();
    let scripted = options.scripted();
    let wrecks = options.breaks.then(default);
    let bursts = options.bursts;
    let pretends = options.pad.then_some(Make::PlayStation);
    let controls = Controls {
        pretends,
        pad: pretends,
        wrecks,
        bursts,
        hews: options.hews.then(default),
        grabs: options.grab || options.joust || options.limbs,
        seed: options.seed,
        ..Controls::new(scripted, options.blades)
    };
    app.init_resource::<Bindings>().insert_resource(controls).add_systems(PreUpdate, set_up_pads).add_systems(
        RunFixedMainLoop,
        (start_or_pause, hold, window_keys, read, track).chain().in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop),
    );
}

/// Bevy's own dead zone works on each axis alone, which pulls a stick toward the cross. Ours is
/// round, so its is turned off. Triggers count as pressed early, as a dodge should.
fn set_up_pads(mut pads: Query<&mut GamepadSettings, Added<GamepadSettings>>) {
    for mut settings in &mut pads {
        settings.default_axis_settings = AxisSettings::new(-1.0, 0.0, 0.0, 1.0, 0.005).expect("in range");
        settings.default_button_settings = ButtonSettings::new(0.3, 0.2).expect("in range");
    }
}

/// The menu starts play, which hides the mouse. Escape, Start or losing the window pauses, and so does a gamepad that goes
/// while it is played with: its battery is empty, or somebody pulled the cable.
pub fn start_or_pause(
    mut controls: ResMut<Controls>,
    mut window: Option<Single<(&mut Window, &mut CursorOptions), With<PrimaryWindow>>>,
    mut focus: MessageReader<WindowFocused>,
    mut comings: MessageReader<GamepadConnectionEvent>,
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<&Gamepad>,
    loading: Res<Loading>,
) {
    let lost_focus = focus.read().any(|event| !event.focused);
    let mut lost_pad = false;
    for coming in comings.read() {
        lost_pad = coming.disconnected();
        controls.lost_pad &= lost_pad;
    }
    lost_pad &= controls.on_pad() && pads.is_empty();
    if controls.scripted {
        return;
    }
    let pad = |button| pads.iter().any(|pad| pad.just_pressed(button));
    let was = controls.playing;
    if controls.playing {
        controls.begin = false;
        let ends = std::mem::take(&mut controls.end);
        let lost_focus = lost_focus && !controls.watched;
        let stops = lost_focus || lost_pad || pad(GamepadButton::Start) || keys.just_pressed(KeyCode::Escape);
        controls.playing = !(stops || ends);
        controls.lost_pad = lost_pad;
    } else {
        controls.playing = std::mem::take(&mut controls.begin) && loading.ready;
    }
    if controls.playing != was {
        controls.stale = Buttons(!0);
        if let Some(window) = window.as_mut().filter(|_| !controls.watched) {
            let (window, cursor) = &mut **window;
            if controls.playing {
                // A Mac holds it where it is and clicks there. On the title bar, two quick strikes with the blade would
                // zoom the window.
                let middle = window.size() / 2.0;
                window.set_cursor_position(Some(middle));
            }
            // It went from one to the other, so this is what it isn't any more.
            cursor.visible = was;
            cursor.grab_mode = if was { CursorGrabMode::None } else { CursorGrabMode::Locked };
        }
    }
}

/// Nothing moves while the game is paused, or before there is something to see. But whoever is at the other end of a network
/// can't be paused.
pub(crate) fn hold(controls: Res<Controls>, loading: Res<Loading>, sim: Res<Sim>, mut time: ResMut<Time<Virtual>>) {
    let goes_on = sim.far.as_ref().is_some_and(|far| far.runs);
    match (controls.playing || controls.idle || goes_on) && loading.ready {
        true => time.unpause(),
        false => time.pause(),
    }
}

fn window_keys(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    pads: Query<&Gamepad>,
    bindings: Res<Bindings>,
    time: Res<Time<Real>>,
    mut window: Single<&mut Window, With<PrimaryWindow>>,
    mut sim: ResMut<Sim>,
    mut controls: ResMut<Controls>,
    mut over: Local<f32>,
) {
    if keys.just_pressed(KeyCode::F7) {
        let on = window.present_mode == PresentMode::AutoVsync;
        window.present_mode = if on { PresentMode::AutoNoVsync } else { PresentMode::AutoVsync };
    }
    if keys.just_pressed(KeyCode::F11) {
        let windowed = window.mode == WindowMode::Windowed;
        window.mode = if windowed { WindowMode::BorderlessFullscreen(MonitorSelection::Current) } else { WindowMode::Windowed };
    }
    // A gamepad has no button of its own for it. It takes the one to climb, once whoever held that has seen how it ended.
    *over = if sim.battle_over() { *over + time.delta_secs() } else { 0.0 };
    let again = *over > SEEN && pads.iter().any(|pad| pad.just_pressed(GamepadButton::South));
    // Nobody who is still learning the keys should lose all they have done to one of them.
    let restarts = again || bindings.tapped(Act::Restart, &keys, &mouse);
    // And what was lost on a run stays lost.
    let can = sim.lesson().is_none() && sim.fight().run().is_none();
    if controls.playing && can && sim.far.is_none() && !sim.is_replay() && restarts {
        *over = 0.0;
        sim.restart();
        (controls.yaw, controls.pitch) = (0.0, 0.0);
    }
}

pub(crate) fn read(
    mut controls: ResMut<Controls>,
    bindings: Res<Bindings>,
    view: Res<ViewTuning>,
    time: Res<Time<Real>>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    wheel: Res<AccumulatedMouseScroll>,
    pads: Query<&Gamepad>,
    sim: Res<Sim>,
) {
    if controls.scripted {
        return;
    }
    if keys.get_just_pressed().len() + mouse.get_just_pressed().len() > 0 || motion.delta != Vec2::ZERO {
        controls.pad = None;
    } else if let Some(pad) = pads.iter().find(|pad| {
        let pushed = [pad.left_stick(), pad.right_stick()].into_iter().any(|stick| stick.length() > IN_USE);
        pushed || pad.get_just_pressed().next().is_some()
    }) {
        controls.pad = Some(Make::of(pad));
    }
    controls.pad = controls.pretends.or(controls.pad);
    if !controls.playing {
        controls.stick = Vec2::ZERO;
        controls.held = Buttons::default();
        controls.tapped = Buttons::default();
        controls.fly = default();
        return;
    }
    let axis = |plus, minus| {
        let [plus, minus] = [plus, minus].map(|act| i8::from(bindings.pressed(act, &keys, &mouse)));
        f32::from(plus - minus)
    };
    let mut stick = Vec2::new(axis(Act::Right, Act::Left), axis(Act::Forward, Act::Back));
    let mut look = -motion.delta * MOUSE_TURN * view.mouse_speed;
    let mut held = Buttons::default();
    let mut tapped = controls.tapped;
    let blade = sim.player().blade.open();
    let coreless = sim.player().loadout.core().is_none();
    let order = |act: Act| {
        act.button().map(|button| match act {
            // The blade strikes with the triggers of both hands, and the simulation has its sweep on the shoulders' one.
            Act::LeftHand if blade => Buttons::SHOULDERS,
            // What a mech has on top of its three weapons: its core, or else the guns in its chest.
            Act::Core if coreless => Buttons::GATES,
            _ => button,
        })
    };
    for act in Act::all() {
        let Some(button) = order(act) else { continue };
        if bindings.pressed(act, &keys, &mouse) {
            held = held.with(button);
        }
        if bindings.tapped(act, &keys, &mouse) {
            tapped = tapped.with(button);
        }
    }
    if wheel.delta.y != 0.0 {
        tapped = tapped.with(Buttons::SWITCH);
    }
    // The sticks clicked together let a reprisal go. So while there are any, one alone counts when it comes up.
    let sticks = pads::STICKS.map(|(button, _)| button);
    let together = sim.world.rewards_nerve();
    if together && pads.iter().any(|pad| pad.all_pressed(sticks)) {
        if !std::mem::replace(&mut controls.both_sticks, true) {
            tapped = tapped.with(Buttons::REPRISAL);
        }
        held = held.with(Buttons::REPRISAL);
    }
    let alone = !controls.both_sticks;
    let clicked =
        |button| pads.iter().any(|pad| if together { alone && pad.just_released(button) } else { pad.just_pressed(button) });
    if clicked(GamepadButton::LeftThumb) {
        tapped = tapped.with(Buttons::BOOST);
    }
    if bindings.tapped(Act::Follow, &keys, &mouse) || clicked(GamepadButton::RightThumb) {
        controls.tracking = !controls.tracking;
    }
    if !pads.iter().any(|pad| pad.any_pressed(sticks)) {
        controls.both_sticks = false;
    }
    for pad in &pads {
        stick += dead_zone(pad.left_stick(), view.pad_dead_zone);
        let push = eased(dead_zone(pad.right_stick(), view.pad_dead_zone), 2.0);
        look += push * Vec2::new(-1.0, PAD_CLIMB) * PAD_TURN * view.pad_speed * time.delta_secs();
        for (key, button) in pads::BUTTONS.iter().filter_map(|(key, act)| Some((*key, order(*act)?))) {
            if pad.pressed(key) {
                held = held.with(button);
            }
            if pad.just_pressed(key) {
                tapped = tapped.with(button);
            }
        }
    }
    if view.invert_y > 0.5 {
        look.y = -look.y;
    }
    let stick = stick.clamp_length_max(1.0);
    if controls.away {
        (controls.stick, controls.held, controls.tapped) = default();
        controls.fly = (stick, look);
        return;
    }
    controls.stale = Buttons(controls.stale.0 & (held.0 | tapped.0));
    controls.stick = stick;
    controls.held = held.without(controls.stale);
    controls.tapped = tapped.without(controls.stale);
    if sim.player().commit.poised {
        // A trigger sets it off with that weapon at its end. The first press of the button that began it is long over.
        let tapped = std::mem::take(&mut controls.tapped);
        if controls.choice == Choice::Open && controls.chooses {
            let mut goes = Slot::MOUNTS.map(Slot::button).into_iter().chain([Buttons::QUICK_BOOST]);
            if let Some(button) = goes.find(|button| tapped.has(*button)) {
                controls.choice = Choice::Goes(button);
            } else if tapped.has(Buttons::REPRISAL) {
                controls.choice = Choice::Off;
            }
        }
    }
    controls.yaw = (controls.yaw + look.x).rem_euclid(TAU);
    controls.pitch = (controls.pitch + look.y).clamp(-STEEPEST, STEEPEST);
}

/// Whether the view follows the target. In a duel of blades it does until somebody says that it shouldn't, and
/// everywhere else the other way round.
fn tracks(controls: &Controls, world: &World) -> bool {
    controls.tracking != world.blades_only()
}

/// Turns the view toward the locked target, a little behind it, so that the player can still look about.
fn track(mut controls: ResMut<Controls>, view: Res<ViewTuning>, sim: Res<Sim>, time: Res<Time<Real>>) {
    let mech = sim.player();
    let target =
        mech.lock_target.filter(|_| tracks(&controls, &sim.world) && controls.playing && !controls.scripted && !controls.away);
    let Some(target) = target.filter(|_| mech.locked && mech.alive()) else {
        return;
    };
    let eye = vec3(mech.position) + Vec3::Y * view.camera_up;
    let way = vec3(sim.world.seems(PLAYER, usize::from(target)).middle()) - eye;
    let (yaw, pitch) = ((-way.x).atan2(-way.z), way.y.atan2(way.xz().length()));
    let share = 1.0 - (-view.track_rate * time.delta_secs()).exp();
    // The short way round.
    let turn = (yaw - controls.yaw + PI).rem_euclid(TAU) - PI;
    controls.yaw = (controls.yaw + turn * share).rem_euclid(TAU);
    controls.pitch = (controls.pitch + (pitch - controls.pitch) * share).clamp(-STEEPEST, STEEPEST);
}

/// A stick with the middle `dead` of its travel ignored: 0 at the edge of that, 1 at the rim, in any direction.
fn dead_zone(stick: Vec2, dead: f32) -> Vec2 {
    let length = stick.length();
    if length <= dead { Vec2::ZERO } else { stick / length * ((length - dead) / (1.0 - dead)).min(1.0) }
}

/// Small pushes made finer and a full push left alone, whatever the direction.
fn eased(stick: Vec2, power: f32) -> Vec2 {
    let length = stick.length();
    if length == 0.0 { Vec2::ZERO } else { stick * length.powf(power - 1.0) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dead_zone_is_round_and_starts_from_nothing() {
        assert_eq!(dead_zone(Vec2::new(0.1, 0.09), 0.14), Vec2::ZERO);
        assert!(dead_zone(Vec2::new(0.15, 0.0), 0.14).x < 0.02);
        let rim = dead_zone(Vec2::new(0.6, 0.8), 0.14);
        assert!((rim - Vec2::new(0.6, 0.8)).length() < 1e-5);
        assert!(dead_zone(Vec2::ONE, 0.14).length() < 1.0001);
        assert!((eased(Vec2::new(0.0, 1.0), 2.0).y - 1.0).abs() < 1e-6);
        assert!((eased(Vec2::new(0.5, 0.0), 2.0).x - 0.25).abs() < 1e-6);
    }

    /// On a Mac the hidden mouse still clicks on whatever lies under it, be it the title bar or another program.
    #[test]
    fn the_mouse_is_held_in_the_middle_of_the_window() {
        let mut app = App::new();
        app.insert_resource(Controls { begin: true, ..default() })
            .init_resource::<Loading>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_message::<WindowFocused>()
            .add_message::<GamepadConnectionEvent>()
            .add_systems(Update, start_or_pause);
        app.world_mut().resource_mut::<Loading>().ready = true;
        let mut window = Window { resolution: (1600, 900).into(), ..default() };
        window.set_cursor_position(Some(Vec2::new(700.0, 1.0)));
        let window = app.world_mut().spawn((window, CursorOptions::default(), PrimaryWindow)).id();
        app.update();
        assert!(app.world().resource::<Controls>().playing);
        assert_eq!(app.world().get::<Window>(window).unwrap().cursor_position(), Some(Vec2::new(800.0, 450.0)));
        assert_eq!(app.world().get::<CursorOptions>(window).unwrap().grab_mode, CursorGrabMode::Locked);
    }

    #[test]
    fn a_tap_between_ticks_reaches_the_next_tick_once() {
        let mut controls = Controls { tapped: Buttons::QUICK_BOOST, ..default() };
        let world = Sim::new(default(), default(), default(), &[default(); 2]).world;
        assert!(controls.take(&world).buttons.has(Buttons::QUICK_BOOST));
        assert!(!controls.take(&world).buttons.has(Buttons::QUICK_BOOST));
    }

    /// Only what reads the hands, in the middle of a fight.
    /// `cargo test -p mech-app when_the_wrecker -- --ignored --nocapture`
    #[test]
    #[ignore = "a tool: it lists when a run with --breaks brings something down, to have pictures of it"]
    fn when_the_wrecker_brings_things_down() {
        for id in ["standard", "gatekeeper", "gunsmith", "portcrane", "hermit"] {
            let design = std::fs::read_to_string(format!("{}/../../designs/{id}.toml", env!("CARGO_MANIFEST_DIR"))).unwrap();
            let design = crate::design::Design::read(&design).unwrap();
            let tuning = mech_sim::Tuning { bot_fights: mech_sim::Fp::ZERO, bot_moves: mech_sim::Fp::ZERO, ..default() };
            let mut sim = Sim::new(mech_sim::Place::Colony, default(), tuning, &[design.loadout, default()]);
            sim.world.ruins.breaks = true;
            let mut controls = Controls { wrecks: Some(default()), ..Controls::new(true, false) };
            print!("{id}:");
            for tick in 0..5400 {
                let inputs = [controls.take(&sim.world), sim.bots[0].think(&sim.world, 1)];
                sim.world.step(&inputs);
                for event in &sim.world.events {
                    match event.kind {
                        mech_sim::EventKind::WallFalls { .. } => print!(" FALLS {tick}"),
                        mech_sim::EventKind::WallBroken { .. } => print!(" {tick}"),
                        _ => {}
                    }
                }
            }
            println!(", on {:?}", controls.wrecks);
        }
    }

    fn playing(nerve: bool) -> App {
        let mut app = App::new();
        app.insert_resource(Controls { playing: true, ..default() })
            .insert_resource(Sim::new(default(), default(), crate::nerve::tuning(nerve), &[default(); 2]))
            .init_resource::<Bindings>()
            .init_resource::<ViewTuning>()
            .init_resource::<Time<Real>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<AccumulatedMouseMotion>()
            .init_resource::<AccumulatedMouseScroll>()
            .add_systems(Update, read);
        app
    }

    #[test]
    fn each_hand_has_its_side_of_the_mouse_and_the_blade_has_both() {
        let mut app = playing(false);
        let mut hold = |button: MouseButton, key: KeyCode| {
            app.world_mut().resource_mut::<ButtonInput<MouseButton>>().press(button);
            app.update();
            let mouse = app.world().resource::<Controls>().held;
            app.world_mut().resource_mut::<ButtonInput<MouseButton>>().reset_all();
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(key);
            app.update();
            let keys = app.world().resource::<Controls>().held;
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().reset_all();
            // On with the fight, for as long as the blade takes.
            let mut sim = app.world_mut().resource_mut::<Sim>();
            (0..60).for_each(|_| sim.world.step(&[Input { buttons: keys, ..default() }, default()]));
            (mouse, keys)
        };
        assert_eq!(hold(MouseButton::Left, KeyCode::KeyQ), (Buttons::RIGHT_HAND, Buttons::SHOULDERS));
        assert_eq!(hold(MouseButton::Back, KeyCode::KeyC), (Buttons::SHOULDERS, Buttons::HOVER));
        assert_eq!(hold(MouseButton::Right, KeyCode::Tab), (Buttons::LEFT_HAND, Buttons::BLADE));
        assert_eq!(hold(MouseButton::Right, KeyCode::KeyC).0, Buttons::SHOULDERS, "it sweeps");
        assert_eq!(hold(MouseButton::Left, KeyCode::KeyC).0, Buttons::RIGHT_HAND, "it lunges");
    }

    #[test]
    fn both_sticks_clicked_let_a_reprisal_go_and_one_alone_still_does_what_it_did() {
        const STICKS: [GamepadButton; 2] = [GamepadButton::LeftThumb, GamepadButton::RightThumb];
        for on in [true, false] {
            let mut app = playing(on);
            let pad = app.world_mut().spawn(Gamepad::default()).id();
            // What the simulation gets while these are down, and after that.
            let mut click = |down: &[GamepadButton]| {
                let mut got = Buttons::default();
                for step in 0..3 {
                    let mut pad = app.world_mut().get_mut::<Gamepad>(pad).unwrap();
                    pad.digital_mut().clear();
                    match step {
                        0 => down.iter().for_each(|button| pad.digital_mut().press(*button)),
                        _ => down.iter().for_each(|button| pad.digital_mut().release(*button)),
                    }
                    app.update();
                    let world = app.world().resource::<Sim>().world.clone();
                    got = got.with(app.world_mut().resource_mut::<Controls>().take(&world).buttons);
                }
                (got, app.world().resource::<Controls>().tracking)
            };
            assert_eq!(click(&STICKS[..1]), (Buttons::BOOST, false), "{on}");
            assert_eq!(click(&STICKS[1..]), (Buttons::default(), true), "{on}");
            // It goes back only where both of them mean nothing else.
            let both = if on { (Buttons::REPRISAL, true) } else { (Buttons::BOOST, false) };
            assert_eq!(click(&STICKS), both, "{on}");
        }
    }

    #[test]
    fn while_a_move_is_decided_on_a_trigger_sets_it_off_and_the_first_button_calls_it_off() {
        let buttons = |chooses: bool, key: Option<KeyCode>, click: Option<MouseButton>| {
            let mut app = playing(true);
            app.world_mut().resource_mut::<Sim>().world.mechs[PLAYER].commit.poised = true;
            app.world_mut().resource_mut::<Sim>().world.mechs[PLAYER].commit.loose = true;
            app.world_mut().resource_mut::<Controls>().chooses = chooses;
            key.into_iter().for_each(|key| app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(key));
            click.into_iter().for_each(|click| app.world_mut().resource_mut::<ButtonInput<MouseButton>>().press(click));
            app.update();
            let world = app.world().resource::<Sim>().world.clone();
            app.world_mut().resource_mut::<Controls>().take(&world).buttons
        };
        let nothing = Buttons::default();
        assert_eq!(buttons(true, None, None), nothing);
        assert_eq!(buttons(true, Some(KeyCode::KeyW), None), nothing, "steering is free");
        assert_eq!(buttons(true, None, Some(MouseButton::Left)), Buttons::RIGHT_HAND);
        assert_eq!(buttons(true, None, Some(MouseButton::Right)), Buttons::LEFT_HAND);
        assert_eq!(buttons(true, Some(KeyCode::KeyQ), None), Buttons::SHOULDERS);
        assert_eq!(buttons(true, Some(KeyCode::ShiftLeft), None), Buttons::QUICK_BOOST);
        assert_eq!(buttons(true, Some(KeyCode::KeyV), None), Buttons::REPRISAL);
        assert_eq!(buttons(false, None, Some(MouseButton::Left)), nothing, "that was still the fight");
    }

    #[test]
    fn angles_reach_the_simulation_the_same_way_round() {
        let mut controls = Controls { yaw: TAU * 0.75, pitch: -TAU / 8.0, ..default() };
        let input = controls.take(&Sim::new(default(), default(), default(), &[default(); 2]).world);
        assert_eq!((input.yaw, input.pitch), (0xC000, -0x2000));
    }
}
