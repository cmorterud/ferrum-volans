//! `--tour FOLDER`: goes through the menu by itself, as if somebody pressed the keys, and saves what
//! it shows. That is how to see the menu on a machine with nobody at it, and where the pictures of the
//! places in the menu come from: it saves those without any words on them, as `place-NAME.png`.
//!
//! It starts as if the game had never been played, and leaves `garage/` alone.
//!
//! With `--hangar` it only goes through the pages of the hangar, and with `--settings` through those of the settings.
//! With `--online` it only goes through the pages of a fight with somebody at another copy, where nobody comes.
//! With `--fights` it goes from every fight to every other. Before it leaves it breaks all that breaks and tears an arm off
//! everybody else, because what one place leaves behind must not be taken for a part of the next. With `--flight NAME` as well only from that one to
//! all others and back.
//! With `--campaign` it only goes through the campaign's page, and with `--won NAME` through what comes after a mission or a
//! hunt that was won.
//! With `--survival RUN:FIGHT` it goes on with that run, wins that fight, takes something along, and goes down in the next.
//! With `--flight NAME` it shows the way to one fight, and how that begins. Of the first flight also its pages.
//! With `--watch FILE` it picks that replay from the list and shows what can be done with it.
//! With `--film` it saves every frame, 30 for each second.

use crate::Options;
use crate::camera::ChaseCamera;
use crate::campaign::STOPS;
use crate::menu::settings::PICTURE;
use crate::menu::{self, Menu};
use crate::mission;
use crate::offscreen::Offscreen;
use crate::resolution::Picture;
use crate::sim::{Fight, Happened, Sim};
use crate::voyage::Flight;
use bevy::input::keyboard::{Key, KeyboardInput, NativeKeyCode};
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::input::{ButtonState, InputSystems};
use bevy::prelude::*;
use bevy::render::view::screenshot::{Capturing, Screenshot, save_to_disk};
use bevy::time::TimeUpdateStrategy;
use mech_sim::{Event, EventKind, MissionKind, Outcome, Place, Slot, Vec3Fp};
use std::time::Duration;

enum Step {
    Press(KeyCode),
    /// Types this.
    Type(&'static str),
    /// Holds a key down until it is let go.
    Hold(KeyCode),
    Free(KeyCode),
    /// Puts the mouse there, as shares of the screen, or takes it away. Only without a window.
    Mouse(Option<Vec2>),
    /// Moves the mouse so far in each second from now on, in points.
    Turn(f32, f32),
    /// Goes on for so many seconds.
    Rest(f32),
    /// Until the place is there to look at.
    Ready,
    /// Saves the screen under this name.
    Shot(&'static str),
    /// Saves the picture of the place, without what lies on top.
    Card,
    /// Saves the screen with the place on it, as `free-play-NAME.png`, as `fight-NAME.png` in a fight, or as
    /// `campaign-NAME.png` where NAME is the mission.
    Page,
    /// Goes to this fight, and waits until it has begun.
    Go(Place, Fight),
    Begun,
    /// Breaks everything that can be broken.
    Wreck,
    /// Ends the mission or the hunt that is being fought, as if it had been won.
    Win,
    /// Goes down in a fight of a survival run.
    Lose,
    /// Waits until a mission that is over has said so. How long that takes is up to the mission.
    Told,
    /// Leaves the fight for the title.
    Leave,
}

use KeyCode::{
    ArrowDown, ArrowLeft, ArrowRight, ArrowUp, Enter, Escape, KeyD, KeyE, KeyF, KeyH, KeyK, KeyP, KeyS, KeyT, KeyW, ShiftLeft,
    Space, Tab,
};
use Step::{Begun, Card, Free, Go, Hold, Leave, Lose, Mouse, Page, Press, Ready, Rest, Shot, Told, Turn, Type, Win, Wreck};

/// At the side of the screen.
const RIGHT: Vec2 = Vec2::new(0.985, 0.5);

fn steps() -> Vec<Step> {
    let mut steps = vec![Rest(0.3), Shot("starting-up"), Ready, Rest(2.4), Shot("title")];
    // Nobody has ever flown, so learning to is offered first.
    steps.extend([Press(ArrowDown), Rest(0.5), Shot("campaign-next"), Press(Enter), Rest(0.6), Ready, Card, Rest(2.0)]);
    steps.push(Shot("mission"));
    // The mouse at a side of the screen shows the rest of them.
    steps.extend([Mouse(Some(RIGHT)), Rest(0.6), Shot("missions-moving"), Rest(1.5), Shot("missions-to-the-right")]);
    steps.push(Mouse(None));
    for _ in 1..STOPS {
        steps.extend([Press(ArrowRight), Rest(0.6), Ready, Card, Rest(2.0), Page]);
    }
    steps.push(Press(Escape));
    steps.extend([Rest(0.6), Ready]);
    steps.extend(settings(3, false));
    steps.extend([Press(ArrowUp), Rest(0.3)].into_iter().chain(online()));
    steps.extend([Press(ArrowUp), Rest(0.3), Press(Enter), Rest(2.2), Shot("free-play"), Press(ArrowDown), Rest(0.4)]);
    // All the way round and back to the first: right after a place was picked, the camera is where the picture is from.
    for _ in Place::ALL {
        steps.extend([Press(ArrowRight), Rest(0.6), Ready, Card, Rest(1.0), Page]);
    }
    steps.extend([Press(Enter), Rest(1.0), Shot("places"), Mouse(Some(RIGHT)), Rest(1.0), Shot("places-moving")]);
    steps.extend([Mouse(None), Press(Escape), Rest(0.4), Press(ArrowDown), Rest(0.4)]);
    // What else there is to pick for each kind of fight, and one of the aces.
    let down = |rows: usize, key: KeyCode| (0..rows).flat_map(move |_| [Press(key), Rest(0.2)]);
    let options = |names: [&'static str; 2]| {
        let there = [Rest(0.3), Shot(names[0])].into_iter().chain(down(2, ArrowDown)).chain([Press(Enter), Rest(1.0)]);
        there.chain([Shot(names[1])])
    };
    steps.extend(options(["duel-picked", "duel-options"]));
    steps.extend([Press(ArrowRight), Rest(0.4), Shot("ace-picked"), Press(ArrowLeft), Rest(0.2)]);
    for names in [["battle-picked", "battle-options"], ["practice-picked", "practice-options"]] {
        steps.extend([Press(Escape), Rest(0.4)].into_iter().chain(down(2, ArrowUp)).chain([Press(ArrowRight)]));
        steps.extend(options(names));
    }
    steps.extend([Press(Escape), Rest(0.4)].into_iter().chain(down(2, ArrowUp)).chain([Press(ArrowRight), Rest(0.4)]));
    steps.extend([Shot("free-roam-picked"), Press(ArrowDown), Rest(0.2), Press(Enter), Rest(2.0), Shot("mechs")]);
    steps.extend([Press(Escape), Rest(0.4)].into_iter().chain(down(3, ArrowUp)));
    // A short run and a launch, and then the camera leaves the mech and backs away over the rooftops.
    steps.extend([
        Press(Enter),
        Rest(1.4),
        Shot("free-roam"),
        Hold(KeyW),
        Rest(1.0),
        Hold(KeyE),
        Rest(1.0),
        Free(KeyE),
        Rest(1.6),
    ]);
    steps.extend([Free(KeyW), Press(KeyP), Hold(KeyS), Hold(Space), Rest(1.0), Shot("free-camera"), Free(Space), Press(KeyH)]);
    steps.extend([Rest(1.2), Shot("nothing-but-the-picture"), Free(KeyS), Hold(KeyD), Rest(1.2), Free(KeyD), Press(KeyH)]);
    steps.extend([Press(KeyP), Rest(0.4), Press(Escape), Rest(1.0), Shot("pause")]);
    steps.extend([Press(Tab), Rest(0.6), Ready, Rest(2.0), Shot("mechs-from-the-pause")]);
    steps.extend([Press(Tab), Rest(1.0), Shot("hangar"), Press(Tab), Rest(0.8), Shot("back-from-the-hangar")]);
    steps
}

/// Every stop of the campaign.
fn campaign() -> Vec<Step> {
    let mut steps = vec![Ready, Rest(1.0), Press(ArrowDown), Rest(1.0), Shot("title"), Press(Enter), Rest(0.6), Ready, Rest(2.0)];
    // And the mechs, which are picked from there.
    steps.extend([
        Page,
        Press(ArrowDown),
        Rest(0.3),
        Press(ArrowRight),
        Rest(0.3),
        Press(Enter),
        Rest(2.0),
        Shot("mechs"),
        Press(ArrowDown),
        Rest(2.0),
    ]);
    steps.extend([Shot("mechs-next"), Press(Escape), Rest(0.6), Press(ArrowUp), Rest(0.6), Ready]);
    steps.extend((1..STOPS).flat_map(|_| [Press(ArrowRight), Rest(0.6), Ready, Rest(2.0), Page, Card]));
    steps
}

/// From its row on the title through the pages of a fight with somebody at another copy, and back.
fn online() -> Vec<Step> {
    let mut steps = vec![Press(Enter), Rest(2.0), Shot("online"), Press(ArrowDown), Rest(0.2), Press(ArrowDown), Rest(0.2)];
    steps.extend([Press(Enter), Rest(0.2), Type("Somebody"), Rest(0.6), Shot("online-name"), Press(Enter), Rest(0.2)]);
    // From the name on to the fight, and back up to the host.
    steps.extend([Press(ArrowDown), Rest(0.2), Press(ArrowDown), Rest(0.2), Press(ArrowRight), Rest(0.6), Shot("online-battle")]);
    steps.extend((0..4).flat_map(|_| [Press(ArrowUp), Rest(0.2)]));
    steps.extend([Press(Enter), Rest(1.0), Shot("online-host"), Press(Escape), Rest(0.4), Press(ArrowDown), Rest(0.2)]);
    // Nobody ever waits at this address, as it is kept for examples.
    steps.extend([Press(Enter), Rest(0.6), Type("192.0.2.7"), Rest(0.6), Shot("online-join"), Press(Enter), Rest(8.0)]);
    steps.extend([Shot("online-no-answer"), Press(Escape), Rest(0.4), Press(Escape), Rest(0.8)]);
    steps
}

/// So many rows down on the title to the settings, through their pages, and back. `pad` is whether the buttons of a gamepad
/// are named, which nobody can change.
fn settings(down: usize, pad: bool) -> Vec<Step> {
    let mut steps: Vec<_> = (0..down).flat_map(|_| [Press(ArrowDown), Rest(0.5)]).collect();
    steps.extend([Press(Enter), Rest(1.0), Shot("settings")]);
    // The choice of graphics, and the lines that go with it. Everything is prepared anew for it.
    steps.extend((0..PICTURE).flat_map(|_| [Press(ArrowDown), Rest(0.1)]));
    steps.extend([Press(ArrowLeft), Rest(0.2), Press(ArrowLeft), Rest(0.6), Shot("settings-low"), Ready, Card]);
    steps.extend([Press(ArrowRight), Rest(0.2), Press(ArrowRight), Rest(0.6)]);
    steps.extend((0..PICTURE).flat_map(|_| [Press(ArrowUp), Rest(0.1)]));
    steps.extend([Press(ArrowUp), Rest(0.2), Press(ArrowUp), Rest(0.6), Shot("settings-keys"), Press(Enter), Rest(1.0)]);
    if pad {
        steps.extend([Shot("controller"), Press(Escape), Rest(0.6), Press(Escape), Rest(0.8)]);
        return steps;
    }
    steps.extend([Press(ArrowRight), Rest(0.6), Shot("keys"), Press(Enter), Rest(0.6), Shot("key-asked"), Press(KeyH)]);
    steps.extend([Rest(0.6), Shot("key-taken"), Press(ArrowUp), Rest(0.2), Press(ArrowLeft), Rest(0.2), Press(Enter), Rest(0.6)]);
    steps.extend([Shot("keys-as-new"), Press(Escape), Rest(0.6), Press(Escape), Rest(0.8)]);
    steps
}

/// Every page of the hangar, and a few things changed on the way.
fn hangar() -> Vec<Step> {
    // By the page with the mechs.
    let mut steps = vec![Ready, Rest(1.0), Press(Tab), Rest(1.0), Press(Tab)];
    let down = |rows: usize| (0..rows).flat_map(|_| [Press(ArrowDown), Rest(0.1)]);
    // One of the finished mechs, a part for it, and a weapon out of one group, each also with all the numbers.
    steps.extend([Rest(1.0), Shot("hangar")]);
    steps.extend(down(2).chain([Rest(1.4), Shot("hangar-finished"), Press(Enter), Rest(0.2)]));
    steps.extend(down(4).chain([Press(ArrowRight), Rest(0.1)]).chain(down(9)).chain([Rest(1.4), Shot("hangar-legs")]));
    steps.extend([Press(KeyF), Rest(0.2), Shot("hangar-legs-numbers"), Press(KeyF), Press(Escape), Rest(0.2)]);
    steps.extend(down(2).chain([Press(ArrowRight), Rest(0.1)]).chain(down(5)).chain([Rest(1.4), Shot("hangar-weapon")]));
    steps.extend([Press(KeyT), Rest(1.4), Shot("hangar-guns"), Press(KeyF), Rest(0.2), Shot("hangar-guns-numbers")]);
    steps.extend([Press(KeyF), Press(Escape), Rest(0.2), Press(ArrowLeft), Rest(0.4)]);
    // Halves, seen before they are picked, and then a part by itself.
    steps.extend(down(5).chain([Press(ArrowRight), Rest(0.1)]).chain(down(4)).chain([
        Rest(1.0),
        Shot("hangar-pattern"),
        Press(Enter),
    ]));
    let next = |rows: usize| [Rest(0.2)].into_iter().chain(down(rows)).chain([Press(ArrowRight), Rest(0.1)]);
    steps.extend(next(5).chain(down(3)).chain([Rest(1.6), Shot("hangar-flames"), Press(Enter)]));
    steps.extend(next(1).chain(down(10)).chain([Rest(1.4), Shot("hangar-shots"), Press(Enter)]));
    steps.extend(next(3).chain(down(3)));
    steps.extend([Press(Enter), Rest(0.2)].into_iter().chain(down(1)).chain([Press(ArrowRight), Rest(0.1)]));
    steps.extend(down(4).chain([Rest(1.0), Shot("hangar-part")]));

    // On to the marks. What is about to be picked is on the mech already.
    let page = || [Press(Escape), Rest(0.1), Press(ArrowLeft), Rest(0.2)];
    steps.extend(page());
    steps.extend([Press(ArrowRight), Rest(0.1)].into_iter().chain(down(5)).chain([
        Rest(1.4),
        Shot("hangar-number"),
        Press(Enter),
    ]));
    steps.extend(next(2).chain(down(2)).chain([Rest(1.4), Shot("hangar-name"), Press(Enter)]));
    steps.extend(next(1).chain(down(13)).chain([Rest(1.4), Shot("hangar-emblem"), Press(Enter)]));
    steps.extend(next(1).chain(down(2)).chain([Rest(1.4), Shot("hangar-emblem-on-chest"), Press(Enter)]));
    steps.extend(next(1).chain(down(19)).chain([Rest(1.4), Shot("hangar-ink"), Press(Escape)]));
    steps.extend(down(1).chain([Rest(1.4), Shot("hangar-victories"), Press(ArrowLeft), Rest(0.2)]));
    // On to what it wears.
    steps.extend([Press(ArrowRight), Rest(0.1)]);
    steps.extend(down(2).chain([Rest(1.4), Shot("hangar-crest"), Press(Enter)]));
    for (name, kind) in [
        ("hangar-antennas", 3),
        ("hangar-plates", 1),
        ("hangar-cables", 2),
        ("hangar-fins", 2),
        ("hangar-skirts", 3),
        ("hangar-cloak", 2),
        ("hangar-cloth", 4),
    ] {
        steps.extend(next(1).chain(down(kind)).chain([Rest(1.4), Shot(name), Press(Enter)]));
    }
    steps.extend([Rest(0.2), Press(ArrowLeft), Rest(0.2)]);
    // And to the poses.
    for name in ["pose-aim", "pose-landed", "pose-boost", "pose-launch", "pose-hover", "pose-flight"] {
        steps.extend([Press(ArrowRight), Rest(0.1)].into_iter().chain(down(1)).chain([Rest(2.2), Shot(name), Press(Enter)]));
        steps.push(Rest(0.1));
    }
    steps
}

/// By the list of replays into one, with all that can be done in there, and out of it again. Then the pause of a duel, which offers
/// the same.
fn replay() -> Vec<Step> {
    let mut steps = vec![Ready, Rest(1.0)];
    steps.extend((0..4).flat_map(|_| [Press(ArrowDown), Rest(0.3)]).chain([Rest(0.7), Shot("title"), Press(Enter)]));
    steps.extend([Rest(1.5), Shot("replays"), Press(Enter), Begun, Turn(90.0, 6.0), Rest(4.0), Shot("around")]);
    // To where somebody goes down, and slower and slower until it stands still.
    steps.extend([
        Hold(ShiftLeft),
        Press(ArrowRight),
        Rest(0.1),
        Free(ShiftLeft),
        Rest(2.0),
        Shot("before-it"),
        Press(ArrowDown),
    ]);
    steps.extend([
        Rest(0.6),
        Press(ArrowDown),
        Rest(3.0),
        Shot("slowly"),
        Press(Space),
        Turn(260.0, 0.0),
        Rest(2.5),
        Shot("paused"),
    ]);
    steps.extend([Turn(0.0, 0.0), Hold(KeyS), Hold(KeyE), Rest(1.5), Free(KeyE), Free(KeyS), Rest(0.7), Shot("free")]);
    steps.extend([
        Press(Space),
        Press(ArrowUp),
        Rest(0.2),
        Press(ArrowUp),
        Rest(2.0),
        Press(ArrowRight),
        Rest(1.5),
        Shot("later"),
    ]);
    // To the next mech, and to what the player saw.
    steps.extend([
        Press(KeyT),
        Rest(3.5),
        Shot("around-the-other"),
        Press(Tab),
        Rest(3.5),
        Shot("as-flown"),
        Press(KeyK),
        Rest(0.6),
    ]);
    steps.extend([Shot("kept"), Press(KeyH), Rest(0.6), Shot("bare"), Press(KeyH), Rest(0.4), Press(Escape), Rest(1.0)]);
    steps.extend([Shot("replay-pause"), Press(ArrowUp), Rest(0.4), Press(Enter)]);
    steps.extend([Rest(1.0), Ready, Rest(1.0), Shot("replays-again"), Go(Place::Colony, Fight::Duel), Begun, Rest(3.0)]);
    steps.extend([Press(Escape), Rest(1.0)].into_iter().chain((0..4).flat_map(|_| [Press(ArrowDown), Rest(0.2)])));
    steps.extend([Rest(0.4), Shot("pause"), Press(Enter), Begun, Rest(1.5), Shot("its-replay")]);
    steps
}

/// Back into a survival run, through the fight that it is at to what there is to take along, on with that, and down in the
/// next one. Then the way into another.
fn survival() -> Vec<Step> {
    let mut steps = vec![Ready, Rest(1.0), Press(ArrowDown), Rest(0.6), Shot("title"), Press(Enter), Rest(0.6), Ready, Rest(2.0)];
    steps.extend([Shot("run-on"), Press(Enter), Begun, Rest(3.0), Shot("fight"), Press(Escape), Rest(1.0), Shot("pause")]);
    steps.extend([Press(Escape), Rest(1.0), Win, Rest(1.5), Shot("fight-won"), Rest(2.6), Ready, Rest(2.0), Shot("offers")]);
    steps.extend([Press(ArrowRight), Rest(0.6), Shot("offer-in-use"), Press(Enter), Begun, Rest(3.0), Shot("next-fight")]);
    steps.extend([Lose, Rest(1.5), Shot("fight-lost"), Rest(2.6), Ready, Rest(2.0), Shot("run-over")]);
    steps.extend([Press(Enter), Rest(0.6), Ready, Rest(2.0), Shot("run"), Press(ArrowDown), Rest(0.3), Press(Enter)]);
    steps.extend([Rest(2.0), Shot("mechs"), Press(ArrowDown), Rest(0.3), Press(Enter), Rest(2.0), Shot("run-again")]);
    steps
}

/// From every fight to every other. Every third time it goes by the title, as a player does.
fn fights(only: Option<(Place, Fight)>) -> Vec<Step> {
    let duels = Place::ALL.map(|place| (place, Fight::Duel));
    let missions = MissionKind::ALL.map(|kind| (kind.place(), Fight::Mission(kind)));
    let all: Vec<_> = missions.into_iter().chain([(Place::Colony, Fight::BATTLE)]).chain(duels).collect();
    // There and back from each to all that come after it.
    let pairs = all.iter().enumerate().flat_map(|(at, one)| all[at + 1..].iter().map(move |other| [*one, *other]));
    let pairs = pairs.filter(|pair| only.is_none_or(|only| pair.contains(&only))).flatten();
    let mut steps = vec![Ready];
    for (count, (place, fight)) in pairs.enumerate() {
        steps.extend([Go(place, fight), Begun, Rest(0.6), Wreck, Rest(0.6), Page]);
        if count % 3 == 2 {
            steps.extend([Leave, Ready]);
        }
    }
    steps
}

#[derive(Resource)]
struct Tour {
    steps: std::vec::IntoIter<Step>,
    now: Option<Step>,
    /// Seconds spent on this step.
    spent: f32,
    pressed: Option<KeyCode>,
    /// How the mouse moves, in points a second.
    turns: Vec2,
    frame: u32,
}

pub fn plugin(app: &mut App) {
    if app.world().resource::<Options>().tour.is_some() {
        let options = app.world().resource::<Options>();
        let steps = match options.flight {
            Some((place, fight)) => {
                let mut steps = vec![Ready, Go(place, fight), Begun, Rest(2.6), Shot("arrived")];
                if options.pad {
                    steps.extend([Press(KeyCode::F1), Rest(0.6), Shot("buttons"), Press(KeyCode::F1)]);
                    steps.extend([Press(Escape), Rest(1.0), Shot("pause")]);
                } else if fight == Fight::Lesson {
                    // And how it ends, for whoever skips all of it.
                    steps.extend([Press(Escape), Rest(1.0), Shot("lesson-pause"), Press(Escape), Rest(1.0)]);
                    steps.extend((0..8).flat_map(|_| [Press(KeyCode::KeyN), Rest(0.2)]).chain([Rest(1.0), Shot("flown")]));
                }
                steps
            }
            None if options.won.is_some() => {
                let (place, fight) = options.won.expect("just looked at");
                let mut steps = vec![Ready, Go(place, fight), Begun, Rest(3.0), Win, Told, Rest(5.0), Shot("ended")];
                steps.extend([Press(Enter), Rest(0.7), Shot("won-early"), Rest(2.0), Shot("won"), Press(Enter)]);
                steps.extend([Rest(0.8), Ready, Rest(2.0), Shot("after-it")]);
                steps
            }
            None if options.watch.is_some() => replay(),
            None if options.fight.run().is_some() => survival(),
            None if options.campaign => campaign(),
            None if options.hangar => hangar(),
            // Past the first flight, the campaign and free play.
            None if options.settings => [Ready, Rest(1.0)].into_iter().chain(settings(4, options.pad)).collect(),
            None if options.online_pages => {
                let down = (0..3).flat_map(|_| [Press(ArrowDown), Rest(0.2)]);
                [Ready, Rest(1.0)].into_iter().chain(down).chain(online()).collect()
            }
            None => steps(),
        };
        let mut steps = if options.fights { fights(options.flight) } else { steps }.into_iter();
        app.insert_resource(Tour { now: steps.next(), steps, spent: 0.0, pressed: None, turns: Vec2::ZERO, frame: 0 })
            .add_systems(First, pace)
            .add_systems(PreUpdate, turn.after(InputSystems))
            .add_systems(PreUpdate, walk.after(InputSystems).before(crate::menu::Working).before(crate::mission::again));
    }
}

fn turn(time: Res<Time<Real>>, tour: Res<Tour>, mut motion: ResMut<AccumulatedMouseMotion>) {
    if tour.turns != Vec2::ZERO {
        motion.delta += tour.turns * time.delta_secs();
    }
}

/// The clock goes by frames and not by how long they take, except that a place may take its time.
fn pace(options: Res<Options>, menu: Res<Menu>, sim: Res<Sim>, mut clock: ResMut<TimeUpdateStrategy>) {
    let step = match (menu.is_waiting() && sim.place() == menu.place, options.film) {
        (true, _) => 0.005,
        (false, true) => 1.0 / 30.0,
        (false, false) => 0.05,
    };
    *clock = TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(step));
}

fn walk(
    mut commands: Commands,
    (options, flight): (Res<Options>, Res<Flight>),
    time: Res<Time<Real>>,
    mut menu: ResMut<Menu>,
    mut sim: ResMut<Sim>,
    mut happened: MessageWriter<Happened>,
    mut offscreen: Option<ResMut<Offscreen>>,
    picture: Res<Picture>,
    saving: Query<(), With<Capturing>>,
    mut camera: Single<&mut Camera, With<ChaseCamera>>,
    (mut keys, mut typed): (ResMut<ButtonInput<KeyCode>>, MessageWriter<KeyboardInput>),
    mut tour: ResMut<Tour>,
    mut exit: MessageWriter<AppExit>,
) {
    let Some(folder) = &options.tour else { return };
    let screen = || offscreen.as_ref().map_or_else(Screenshot::primary_window, |to| Screenshot::image(to.image.clone()));
    let mut save = |shot: Screenshot, name: String| {
        commands.spawn(shot).observe(save_to_disk(folder.join(name)));
    };
    if options.film && tour.now.is_some() && !menu.is_waiting() {
        save(screen(), format!("frame-{:05}.png", tour.frame));
        tour.frame += 1;
    }
    // Only what is saved has to be drawn, which is far quicker without a graphics card.
    let seen = flight.is_up() || options.film || menu.is_waiting() || matches!(tour.now, Some(Ready | Shot(_) | Card | Page));
    if !flight.is_up() && camera.is_active != seen {
        camera.is_active = seen;
    }
    if let Some(key) = tour.pressed.take() {
        keys.release(key);
    }
    tour.spent += time.delta_secs();
    let done = match &tour.now {
        None => {
            // What was asked for last is still on its way to the disk.
            if saving.is_empty() && tour.spent > 1.0 {
                exit.write(AppExit::Success);
            }
            return;
        }
        Some(Press(key)) => {
            keys.press(*key);
            tour.pressed = Some(*key);
            true
        }
        Some(Type(text)) => {
            typed.write_batch(text.chars().map(|letter| KeyboardInput {
                key_code: KeyCode::Unidentified(NativeKeyCode::Unidentified),
                logical_key: Key::Character(letter.to_string().into()),
                state: ButtonState::Pressed,
                text: Some(letter.to_string().into()),
                repeat: false,
                window: Entity::PLACEHOLDER,
            }));
            true
        }
        Some(Hold(key)) => {
            keys.press(*key);
            true
        }
        Some(Free(key)) => {
            keys.release(*key);
            true
        }
        Some(Mouse(at)) => {
            if let Some(to) = &mut offscreen {
                to.mouse = at.map(|at| at * to.size.as_vec2());
            }
            true
        }
        Some(Turn(right, down)) => {
            tour.turns = Vec2::new(*right, *down);
            true
        }
        Some(Rest(seconds)) => tour.spent >= *seconds,
        Some(Ready) => menu.is_live(),
        Some(Shot(name)) => {
            // The screen can be saved only once a frame, and a film has this one already.
            if !options.film {
                save(screen(), format!("{name}.png"));
            }
            true
        }
        Some(Page) => {
            if !options.film {
                let name = match menu.page() {
                    None => format!("fight-{}.png", sim.place().name()),
                    Some(menu::Page::Mission) => format!("campaign-{}.png", menu.fight.name()),
                    Some(_) => format!("free-play-{}.png", sim.place().name()),
                };
                save(screen(), name);
            }
            true
        }
        Some(Go(place, fight)) => {
            info!("tour: to the {} in the {}", fight.name(), place.name());
            menu.launch(*place, *fight);
            true
        }
        Some(Begun) => menu.is_away(),
        Some(Wreck) => {
            let world = &mut sim.world;
            for (prop, (state, what)) in world.props.iter_mut().zip(world.arena.props()).enumerate() {
                if !state.broken && !what.kind.holds() {
                    state.broken = true;
                    let kind = EventKind::PropBroken { prop, at: what.solid.middle(), way: Vec3Fp::ZERO, cut: false };
                    happened.write(Happened(Event { mech: 0, kind }));
                }
            }
            // Whoever is there already loses an arm.
            let (told, way) = (world.events.len(), Vec3Fp::ZERO);
            for mech in 1..world.mechs.len() {
                world.take_arm(mech, Slot::LeftHand, way);
            }
            happened.write_batch(world.events[told..].iter().copied().map(Happened));
            true
        }
        Some(Lose) => {
            sim.world.end_the_fight(Outcome::Lost);
            true
        }
        Some(Win) if sim.fight().run().is_some() => {
            sim.world.end_the_fight(Outcome::Won);
            true
        }
        Some(Win) => {
            let tick = sim.world.tick;
            if let Some(mission) = &mut sim.world.mission {
                (mission.outcome, mission.ended) = (Some(Outcome::Won), tick);
            } else {
                happened.write(Happened(Event { mech: 1, kind: EventKind::Withdrew { by: 0 } }));
            }
            true
        }
        Some(Told) => sim.world.mission.is_none() || mission::told(&sim),
        Some(Leave) => {
            menu.leave();
            true
        }
        Some(Card) => {
            save(Screenshot::image(picture.0.clone()), format!("place-{}.png", sim.place().name()));
            true
        }
    };
    if done {
        info!("tour: {} steps left", tour.steps.len());
        tour.now = tour.steps.next();
        tour.spent = 0.0;
    }
}
