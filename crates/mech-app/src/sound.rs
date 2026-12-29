//! Lets the fight be heard: tells the mixer what happens, where the camera is and how loud to be.

use crate::Draw;
use crate::Options;
use crate::bindings::{Act, Bindings};
use crate::camera::ChaseCamera;
use crate::commit::Plan;
use crate::controls::Controls;
use crate::finish::Finish;
use crate::hewn::Hewn;
use crate::hud::small;
use crate::light::Gaits;
use crate::menu::Menu;
use crate::radio::Radio;
use crate::sim::{Happened, PLAYER, Sim};
use crate::view_tuning::ViewTuning;
use crate::voyage::Flight;
use bevy::prelude::*;
use mech_art::places::gates;
use mech_sim::{EventKind, Place, Weapon};
use mech_sound::{Bank, Director, Ears, Levels, PASSING, Play};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};

mod music;
mod speakers;
mod wish;
use music::Score;
use speakers::Speakers;
pub use wish::Wish;

/// How much a press of a volume key changes it.
const STEP: f32 = 0.1;

struct Sound {
    director: Director,
    /// None when there is nothing to play on. The game goes on without.
    speakers: Option<Speakers>,
    /// The sounds, while a thread of their own is still working them out.
    making: Option<Receiver<Bank>>,
    /// Whether the output has been seen to run, for the log.
    runs: bool,
    /// How far the engines have come down for whoever speaks over the radio, from nothing to one.
    hushed: f32,
}

/// What is left of the engines and of the music while somebody speaks over the radio, and the seconds they take to get
/// there and back.
const ENGINES_UNDER_A_VOICE: f32 = 0.45;
const MUSIC_UNDER_A_VOICE: f32 = 0.6;
/// The same for a song that has opened: whoever sings in it is heard as well.
const SONG_UNDER_A_VOICE: f32 = 0.85;
const HUSHES: f32 = 0.25;

#[derive(Resource, Default)]
struct Volume {
    muted: bool,
    /// Seconds the readout still shows for.
    shown: f32,
}

#[derive(Component)]
struct Readout;

pub fn plugin(app: &mut App) {
    // A scripted run is for its frame times and pictures, often on a machine with nothing to play on.
    let options = app.world().resource::<Options>();
    // But a film of a finishing cut has sound, and any other if it is asked for.
    let tape = options.shots.as_ref().filter(|_| options.finishes || options.sound);
    let speakers = match tape {
        Some(folder) => {
            let tape = std::fs::create_dir_all(folder).and_then(|()| Speakers::tape(&folder.join("sound.pcm")));
            tape.inspect_err(|why| warn!("no sound to go with the pictures: {why}")).ok()
        }
        None if options.scripted() => None,
        None => Speakers::open().inspect_err(|why| warn!("playing without sound: {why}")).ok(),
    };
    let making = speakers.is_some().then(|| {
        let (done, making) = channel();
        std::thread::spawn(move || done.send(Bank::new()));
        making
    });
    app.insert_resource(Score::new(speakers.is_some()));
    // Not every system's output may move between threads.
    app.insert_non_send(Sound { director: Director::new(PLAYER), speakers, making, runs: false, hushed: 0.0 })
        .init_resource::<Volume>()
        .add_plugins(music::plugin)
        .add_systems(Startup, build)
        .add_systems(Update, (keys, play.after(music::conduct), readout).chain().in_set(Draw::Hud));
}

fn build(mut commands: Commands) {
    commands.spawn((
        Readout,
        Text::default(),
        small(18.0),
        TextColor(Color::srgba(0.85, 0.9, 0.95, 0.85)),
        Node { position_type: PositionType::Absolute, right: px(16), bottom: px(16), ..default() },
        Visibility::Hidden,
    ));
}

fn keys(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    bindings: Res<Bindings>,
    menu: Res<Menu>,
    mut view: ResMut<ViewTuning>,
    mut volume: ResMut<Volume>,
) {
    if !menu.is_asking() && bindings.tapped(Act::Mute, &keys, &mouse) {
        volume.muted = !volume.muted;
        volume.shown = 1.5;
    }
    let steps = i8::from(keys.just_pressed(KeyCode::Equal)) - i8::from(keys.just_pressed(KeyCode::Minus));
    if steps != 0 {
        view.volume = (view.volume + f32::from(steps) * STEP).clamp(0.0, 1.0);
        volume.muted = false;
        volume.shown = 1.5;
    }
}

fn play(
    mut sound: NonSendMut<Sound>,
    mut happened: MessageReader<Happened>,
    sim: Res<Sim>,
    time: Res<Time>,
    controls: Res<Controls>,
    view: Res<ViewTuning>,
    volume: Res<Volume>,
    camera: Single<&Transform, With<ChaseCamera>>,
    mut menu: ResMut<Menu>,
    (mut finish, plan): (ResMut<Finish>, Res<Plan>),
    (options, flight): (Res<Options>, Res<Flight>),
    (mut score, mut hewn, mut radio, light): (ResMut<Score>, ResMut<Hewn>, ResMut<Radio>, Res<Gaits>),
) {
    let landed = std::mem::take(&mut hewn.bypass_change_detection().landed);
    let cues = std::mem::take(&mut menu.bypass_change_detection().cues);
    let spoken = std::mem::take(&mut radio.bypass_change_detection().sounds);
    let speaks = radio.now().is_some() && view.radio_volume > 0.0;
    let Sound { director, speakers: Some(speakers), making, runs, hushed } = &mut *sound else {
        happened.clear();
        return;
    };
    if let Some(bank) = making.as_ref().and_then(|making| making.try_recv().ok()) {
        speakers.fill(Arc::new(bank));
        *making = None;
    }
    if let Some(suite) = score.next() {
        speakers.score(suite);
    }
    if !*runs && speakers.played() > 0 {
        *runs = true;
        info!("sound output is running");
    }
    let ears = Ears {
        at: camera.translation.to_array(),
        right: camera.right().to_array(),
        up: camera.up().to_array(),
        back: camera.back().to_array(),
    };
    for Happened(event) in happened.read() {
        // A cut that is shown has its own, as the blade goes through and as what is left goes up.
        let own = matches!(event.kind, EventKind::Hit { weapon: Weapon::Blade, .. } | EventKind::Destroyed { .. });
        if own && finish.takes(event.mech) {
            continue;
        }
        director.hear(&sim.world, event, &ears).into_iter().for_each(|play| speakers.play(play));
    }
    if controls.playing
        && let Some(sound) = finish.next_sound()
    {
        speakers.play(Play::here(sound));
    }
    cues.into_iter().for_each(|cue| speakers.play(Play::here(cue)));
    spoken.into_iter().for_each(|play| speakers.play(play.level(view.radio_volume)));
    let off = |at: Vec3| {
        let off = at - camera.translation;
        [camera.right(), camera.up(), camera.back()].map(|way| off.dot(*way))
    };
    for (at, level) in landed {
        speakers.play(Play::at(mech_sound::Sound::Crash, off(at)).level(level).pitch(0.75));
    }
    // The moment that a light mech is destroyed is heard already. This is what comes of it later.
    for &(at, level, blast) in &light.heard {
        let (sound, pitch) = if blast { (mech_sound::Sound::BigBlast, 0.95) } else { (mech_sound::Sound::Crash, 0.9) };
        speakers.play(Play::at(sound, off(at)).level(level).pitch(pitch));
    }
    director.pass(&sim.world, &ears, time.delta_secs()).into_iter().for_each(|play| speakers.play(play));
    // A gate is heard before it goes over.
    let until = gates::until_next(time.elapsed_secs_wrapped());
    if sim.place() == Place::Headlong && until <= PASSING && until + time.delta_secs() > PASSING {
        speakers.play(Play::here(mech_sound::Sound::Passing));
    }
    // An afterburner roars right where a voice is, so whoever sits in it couldn't tell that somebody speaks.
    let step = time.delta_secs() / HUSHES;
    *hushed = if speaks { (*hushed + step).min(1.0) } else { (*hushed - step).max(0.0) };
    let under = |left: f32| 1.0 - *hushed * (1.0 - left);
    // On the way to a fight there is nothing to hear but the engines.
    let on_the_way = flight.engine().map(|engine| {
        let mut levels = Levels::default();
        levels.engines[0] = (engine, None);
        levels
    });
    let music = score.level();
    speakers.set(Levels {
        volume: loudness(view.volume, volume.muted),
        engine_volume: view.engine_volume * under(ENGINES_UNDER_A_VOICE),
        cue_volume: view.warning_volume,
        running: controls.playing || on_the_way.is_some(),
        slow: finish.slows().max(plan.slows()),
        music,
        music_volume: view.music_volume * under(if music.sings() { SONG_UNDER_A_VOICE } else { MUSIC_UNDER_A_VOICE }),
        ..on_the_way.unwrap_or_else(|| director.levels(&sim.world, &ears))
    });
    speakers.next_frame(sim.world.tick >= options.from);
}

/// Ears hear shares of loudness, so half the volume has to be much less than half the signal.
fn loudness(volume: f32, muted: bool) -> f32 {
    if muted { 0.0 } else { volume * volume }
}

fn readout(
    time: Res<Time<Real>>,
    view: Res<ViewTuning>,
    bindings: Res<Bindings>,
    sound: NonSend<Sound>,
    mut volume: ResMut<Volume>,
    readout: Single<(&mut Text, &mut Visibility), With<Readout>>,
) {
    let (mut text, mut visibility) = readout.into_inner();
    // Muted stays up, or it would look like a fault.
    let show = volume.shown > 0.0 || (volume.muted && sound.speakers.is_some());
    visibility.set_if_neq(if show { Visibility::Inherited } else { Visibility::Hidden });
    if show {
        volume.shown -= time.delta_secs();
        let said = match (&sound.speakers, volume.muted) {
            (None, _) => "no sound output found".into(),
            (_, true) => format!("sound off ({})", bindings.labels(Act::Mute)),
            _ => format!("volume {:.0}%", view.volume * 100.0),
        };
        text.set_if_neq(Text(said));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_keys_change_the_volume_and_mute() {
        let mut app = App::new();
        app.init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<Bindings>()
            .init_resource::<Menu>()
            .init_resource::<ViewTuning>()
            .init_resource::<Volume>()
            .add_systems(Update, keys);
        let mut tap = |key: KeyCode| {
            let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            input.reset_all();
            input.press(key);
            app.update();
            (app.world().resource::<ViewTuning>().volume, app.world().resource::<Volume>().muted)
        };
        let before = ViewTuning::default().volume;
        assert_eq!(tap(KeyCode::KeyM), (before, true));
        assert_eq!(tap(KeyCode::KeyM), (before, false));
        assert_eq!(tap(KeyCode::KeyM), (before, true));
        // Turning it down is also a way of saying that it should be on.
        let (lower, muted) = tap(KeyCode::Minus);
        assert!((before - lower - STEP).abs() < 1e-6 && !muted);
        for _ in 0..12 {
            tap(KeyCode::Equal);
        }
        assert_eq!(tap(KeyCode::Equal), (1.0, false));
        assert_eq!((loudness(1.0, false), loudness(0.5, false), loudness(1.0, true)), (1.0, 0.25, 0.0));
    }
}
