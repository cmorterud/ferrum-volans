//! Which music there is, and what it is meant to be like: calm in the menu, and as heated as the fight in one.

use crate::Draw;
use crate::Options;
use crate::controls::Controls;
use crate::editor::Editor;
use crate::menu::{Menu, on_stage};
use crate::sim::{Happened, PLAYER, Sim};
use crate::voyage::Flight;
use bevy::prelude::*;
use mech_sim::Outcome;
use mech_sound::music::{Conductor, MusicLevel, Suite, Theme};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::sync::{Arc, Mutex};

/// How many themes are kept, the player's own among them. Each takes about 45 MB.
const KEPT: usize = 3;
/// How heated the way to a fight is.
const ON_THE_WAY: f32 = 0.8;

#[derive(Resource)]
pub struct Score {
    /// Whether there is anything to play it on.
    heard: bool,
    conductor: Conductor,
    level: MusicLevel,
    wanted: Theme,
    /// The tick it last listened to, to tell when a fight starts over.
    tick: u32,
    /// What has been worked out, the one that was wanted last at the end.
    ready: Vec<Arc<Suite>>,
    /// Worked out and not handed over yet.
    fresh: Option<Arc<Suite>>,
    /// What a thread of its own is working out.
    making: Option<Making>,
}

struct Making(Theme, Mutex<Receiver<Suite>>);

impl Score {
    pub fn new(heard: bool) -> Self {
        Self {
            heard,
            conductor: Conductor::new(PLAYER),
            level: MusicLevel::default(),
            wanted: Theme::default(),
            tick: 0,
            ready: Vec::new(),
            fresh: None,
            making: None,
        }
    }

    pub fn level(&self) -> MusicLevel {
        self.level
    }

    /// Music that the speakers don't have yet, once.
    pub fn next(&mut self) -> Option<Arc<Suite>> {
        self.fresh.take()
    }

    /// Sees to it that this theme is there soon.
    fn want(&mut self, theme: Theme, wait: bool) {
        let before = std::mem::replace(&mut self.wanted, theme);
        if let Some(at) = self.ready.iter().position(|suite| suite.theme == theme) {
            // Last in line to be thrown out, and the speakers may have thrown it out already.
            self.ready[at..].rotate_left(1);
            if before != theme {
                self.fresh = self.ready.last().cloned();
            }
        } else if self.making.is_none() {
            let (done, making) = channel();
            std::thread::spawn(move || done.send(Suite::new(theme)));
            self.making = Some(Making(theme, Mutex::new(making)));
        }
        let Some(Making(theme, making)) = &self.making else { return };
        let making = making.lock().expect("nobody else has it");
        let made = if wait { making.recv().map_err(|_| TryRecvError::Disconnected) } else { making.try_recv() };
        match made {
            Ok(suite) => {
                info!("music for {theme:?} is ready");
                let suite = Arc::new(suite);
                self.ready.push(suite.clone());
                self.fresh = Some(suite);
            }
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => warn!("no music for {theme:?}: working it out failed"),
        }
        drop(making);
        self.making = None;
        // What the speakers still have waits its turn, so that it is freed here and not in their thread.
        while self.ready.len() > KEPT
            && let Some(at) = self.ready.iter().position(|suite| suite.theme != Theme::default() && Arc::strong_count(suite) == 1)
        {
            self.ready.remove(at);
        }
    }
}

pub fn plugin(app: &mut App) {
    app.add_systems(Update, conduct.in_set(Draw::Hud));
}

pub fn conduct(
    mut score: ResMut<Score>,
    mut happened: MessageReader<Happened>,
    sim: Res<Sim>,
    time: Res<Time>,
    controls: Res<Controls>,
    (menu, editor, flight): (Res<Menu>, Res<Editor>, Res<Flight>),
    options: Res<Options>,
) {
    if !score.heard {
        happened.clear();
        return;
    }
    // Whoever is on the way is known before they are there.
    let theirs = sim.to_come().map(|(ace, _)| Theme::of(ace)).filter(|theme| *theme != Theme::default());
    let has = |score: &Score, theme| score.ready.iter().any(|suite| suite.theme == theme);
    let wish = super::wish::of(&sim.world);
    // The player's own first, then theirs, then what the mission has in mind.
    let all = [Some(Theme::default()), theirs, wish.needs()];
    let first = all.iter().flatten().find(|theme| !has(&score, **theme)).or(all.iter().flatten().last());
    let first = first.copied().unwrap_or_default();
    // A film has it from the first picture on.
    let wait = options.scripted() && !has(&score, first);
    score.want(first, wait);

    let paused = !controls.playing && menu.is_open();
    // The clock may stop in the very moment that decides it.
    let ended = sim.world.mission.as_ref().and_then(|mission| mission.outcome).map(|outcome| outcome == Outcome::Won);
    if sim.world.tick < score.tick {
        score.conductor.reset();
    }
    score.tick = sim.world.tick;
    if flight.engine().is_some() {
        happened.clear();
        let theme = sim.ace().map_or(Theme::default(), |rival| Theme::of(rival.ace));
        score.level = MusicLevel { theme, heat: ON_THE_WAY, ..default() };
    } else if on_stage(menu, editor) {
        happened.clear();
        score.conductor.reset();
        score.level = MusicLevel::default();
    } else if controls.playing {
        for Happened(event) in happened.read() {
            score.conductor.hear(&sim.world, event);
        }
        let level = score.conductor.level(&sim.world, time.delta_secs());
        score.level = wish.change(level);
    } else {
        happened.clear();
        score.level = MusicLevel { ended, behind: f32::from(u8::from(paused && ended.is_none())), ..score.level };
    }
}
