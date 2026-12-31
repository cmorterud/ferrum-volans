//! Watching a fight again. While it is fought, `tape` writes down what everybody does; here the simulation goes through all of
//! that once more, and everything that draws it draws it as it would any fight. What the player does meanwhile is to look on:
//! `booth` has the cameras and the keys, `bar` what is at the foot of the screen, and `shelf` those that were kept.
//!
//! Before the first picture it goes through the whole fight once, unseen. That says whether this build makes the same fight
//! of it at all, where somebody went down, and leaves a copy of the world every few seconds. To jump somewhere is then to
//! take the nearest copy and go on from there.

pub mod bar;
pub mod booth;
pub mod shelf;
pub mod tape;

use crate::combat::{self, Combat};
use crate::sim::Sim;
use crate::{Options, controls, kept};
use bevy::app::{RunFixedMainLoop, RunFixedMainLoopSystems};
use bevy::prelude::*;
use booth::Booth;
use mech_sim::{Event, EventKind, TICKS_PER_SECOND, Tuning, World};
use std::sync::Arc;
use std::time::Duration;
use tape::{Recorder, SUMS, Tape};
use web_time::Instant;

const SECOND: u32 = TICKS_PER_SECOND as u32;
/// How many ticks are between two copies of the world, and the most copies there are: a long fight has them further apart.
const APART: u32 = 2 * SECOND;
const COPIES: u32 = 400;
/// The least that has to be the same fight for it to be worth showing.
const WORTH: u32 = 5 * SECOND;
/// So long before the moment that it jumps to it begins to follow the shots again, so that each has its trail by then.
const WARMS: u32 = 2 * SECOND;
/// Seconds that what is drawn moves on after a jump while the fight stands still, for every mech to get into its pose.
const SETTLES: f32 = 0.3;
/// How long a frame may spend on going through a fight before it is shown.
const AT_ONCE: Duration = Duration::from_millis(20);
/// How fast it goes, and which of these is the pace it was fought at.
pub const PACES: [f32; 6] = [0.125, 0.25, 0.5, 1.0, 2.0, 4.0];
const NORMAL: usize = 3;

/// It went on at another moment of the fight, or in another fight. Whatever is drawn from what happened, and not from how
/// the world is, starts afresh: with this, which happened before then and still shows. Each with how many seconds ago.
#[derive(Message, Clone, Default)]
pub struct Leapt(pub Vec<(Event, f32)>);

/// A fight that is watched again, in a [`Sim`] of its own.
pub struct Plays {
    pub tape: Arc<Tape>,
    /// Goes ahead through the whole of it, until it is through.
    reads: Option<Box<Sim>>,
    /// The world at every so many ticks.
    copies: Vec<World>,
    apart: u32,
    /// What leaves something behind that only what happened tells of, and when.
    lasts: Vec<(u32, Event)>,
    /// Who of the full mechs went down, and when.
    pub downs: Vec<(u32, usize)>,
    /// The last tick there is, or the last in which it is still the fight that it was.
    pub until: u32,
    /// Whether it is the same fight to the end.
    pub whole: bool,
    pub stands: bool,
    pace: usize,
    settles: f32,
    /// The rules that the next fight goes by, which are the player's and not those of this one.
    own: Tuning,
}

impl Plays {
    pub fn pace(&self) -> f32 {
        PACES[self.pace]
    }

    pub fn faster(&mut self, steps: i32) {
        self.pace = (self.pace as i32 + steps).clamp(0, PACES.len() as i32 - 1) as usize;
    }

    pub fn is_read(&self) -> bool {
        self.reads.is_none()
    }

    pub fn own(&self) -> Tuning {
        self.own
    }

    pub fn own_mut(&mut self) -> &mut Tuning {
        &mut self.own
    }

    /// Whether there is anything of it to see in this build.
    pub fn is_worth_it(&self) -> bool {
        self.whole || self.until >= WORTH
    }

    /// The next moment that somebody went down, or the one before: a little earlier than that, to see how.
    pub fn next_down(&self, now: u32, on: bool) -> Option<u32> {
        let mut all = self.downs.iter().map(|(at, _)| at.saturating_sub(3 * SECOND));
        // The one that is on right now isn't the one before.
        if on { all.find(|at| *at > now + SECOND / 2) } else { all.rfind(|at| *at + SECOND < now) }
    }

    /// Goes on reading for so long. Says whether it is through.
    fn read_on(&mut self, most: Duration) -> bool {
        let began = Instant::now();
        while let Some(mut sim) = self.reads.take() {
            let tick = sim.world.tick;
            if tick.is_multiple_of(self.apart) {
                self.copies.push(sim.world.clone());
            }
            if tick >= self.tape.ticks {
                self.until = tick;
                break;
            }
            self.tape.tick(&mut sim);
            if !self.tape.agrees(&sim.world) {
                // Anywhere since the last time that it was looked at.
                (self.until, self.whole) = ((sim.world.tick - 1) / SUMS * SUMS, false);
                self.lasts.retain(|(at, _)| *at <= self.until);
                self.downs.retain(|(at, _)| *at <= self.until);
                break;
            }
            for event in &sim.world.events {
                match event.kind {
                    EventKind::WallBroken { .. } | EventKind::WallFalls { .. } => self.lasts.push((tick + 1, *event)),
                    EventKind::Destroyed { .. } if sim.world.is_mech(event.mech) => self.downs.push((tick + 1, event.mech)),
                    _ => {}
                }
            }
            self.reads = Some(sim);
            if tick.is_multiple_of(16) && began.elapsed() > most {
                return false;
            }
        }
        true
    }

    /// All that happened up to then and still shows.
    pub fn past(&self, tick: u32) -> Leapt {
        let until = self.lasts.partition_point(|(at, _)| *at <= tick);
        Leapt(self.lasts[..until].iter().map(|(at, event)| (*event, (tick - at) as f32 / SECOND as f32)).collect())
    }
}

/// What watching is to the simulation.
impl Sim {
    /// This fight, to be watched. `own` are the rules that other fights go by. Nothing if this build can't even begin it.
    pub fn watching_again(tape: Arc<Tape>, own: Tuning) -> Option<Self> {
        let mut sim = tape.begin()?;
        let plays = Plays {
            reads: Some(Box::new(tape.begin()?)),
            copies: Vec::new(),
            apart: APART.max(tape.ticks / COPIES),
            lasts: Vec::new(),
            downs: Vec::new(),
            until: 0,
            whole: true,
            stands: false,
            pace: NORMAL,
            settles: 0.0,
            own,
            tape,
        };
        sim.plays = Some(Box::new(plays));
        Some(sim)
    }

    pub fn is_replay(&self) -> bool {
        self.plays.is_some()
    }

    /// Whether it has gone through all of a fight that is watched again, if this is one.
    pub fn is_read(&self) -> bool {
        self.plays.as_ref().is_none_or(|plays| plays.is_read())
    }

    /// Whether it looks as it did to whoever fought it, if the camera is where theirs was (`as_flown`).
    pub fn feels_flown(&self, as_flown: bool) -> bool {
        as_flown && self.plays.as_ref().is_none_or(|plays| !plays.stands && plays.pace == NORMAL)
    }

    /// One tick of it. At its end it stands still.
    pub(crate) fn play_on(&mut self) {
        let Some(mut plays) = self.plays.take() else { return };
        // Nobody knows yet where it ends until it is read.
        plays.stands |= plays.is_read() && self.world.tick >= plays.until;
        if plays.stands || !plays.is_read() {
            self.stand_still();
        } else {
            self.remember();
            plays.tape.tick(self);
        }
        self.plays = Some(plays);
    }

    /// Goes to this moment of it. `each` sees every tick on the last bit of the way there.
    fn leap(&mut self, to: u32, mut each: impl FnMut(&World)) -> Leapt {
        let Some(mut plays) = self.plays.take() else { return default() };
        let (to, ended) = (to.min(plays.until), self.world.tick >= plays.until);
        let warm = to.saturating_sub(WARMS);
        let Some(copy) = plays.copies.get((warm / plays.apart) as usize).or(plays.copies.last()) else {
            self.plays = Some(plays);
            return default();
        };
        self.world = copy.clone();
        while self.world.tick < to {
            self.remember();
            plays.tape.tick(self);
            if self.world.tick > warm {
                each(&self.world);
            }
        }
        if to == 0 {
            self.remember();
        }
        self.world.events.clear();
        plays.settles = SETTLES;
        // Whoever goes back from its end wants to see it, and whoever had it stand still to look at something does not.
        plays.stands &= !ended || to >= plays.until;
        let past = plays.past(to);
        self.plays = Some(plays);
        past
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Recorder>()
        .add_message::<Leapt>()
        .add_systems(PreUpdate, read)
        .add_systems(
            RunFixedMainLoop,
            carry_on.in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop).after(booth::work).after(controls::read),
        )
        .add_plugins((booth::plugin, bar::plugin, shelf::plugin));
    if app.world().resource::<Options>().keep.is_some() {
        app.add_systems(Last, keep);
    }
}

/// A run condition.
pub fn is_on(sim: Res<Sim>) -> bool {
    sim.is_replay()
}

/// Goes through a fight before it is shown, a little in every frame.
fn read(mut sim: ResMut<Sim>) {
    if !sim.is_read()
        && let Some(plays) = &mut sim.plays
        && plays.read_on(AT_ONCE)
    {
        let (until, all) = (plays.until, plays.tape.ticks);
        if plays.whole {
            info!("a replay of {all} ticks, {} went down in it", plays.downs.len());
        } else {
            warn!("a replay of {all} ticks is another fight from tick {until} on: another build made it");
        }
    }
}

/// Jumps to where the viewer wants to be, and lets the clock go as fast as they want it to, or not at all.
fn carry_on(
    real: Res<Time<Real>>,
    mut time: ResMut<Time<Virtual>>,
    mut sim: ResMut<Sim>,
    mut booth: ResMut<Booth>,
    mut combat: Option<ResMut<Combat>>,
    mut leapt: MessageWriter<Leapt>,
    mut was: Local<bool>,
) {
    if !sim.is_replay() {
        if std::mem::take(&mut *was) {
            time.set_relative_speed(1.0);
            if let Some(combat) = &mut combat {
                combat.forget();
            }
        }
        booth.wants = None;
        return;
    }
    if !sim.is_read() {
        return;
    }
    if !std::mem::replace(&mut *was, true) {
        // Nothing of the last fight stays.
        booth.wants.get_or_insert(sim.world.tick);
    }
    if let Some(to) = booth.wants.take() {
        let mut combat = combat.as_deref_mut();
        if let Some(combat) = &mut combat {
            combat.forget();
        }
        let past = sim.leap(to, |world| {
            if let Some(combat) = &mut combat {
                combat::note(world, combat);
            }
        });
        leapt.write(past);
    }
    let Some(plays) = &mut sim.plays else { return };
    time.set_relative_speed(if plays.stands { 1.0 } else { plays.pace() });
    if plays.stands {
        plays.settles -= real.delta_secs();
        if plays.settles <= 0.0 {
            time.pause();
        }
    }
}

/// For a scripted run with `--keep`: what was fought in it goes into that file.
fn keep(mut exit: MessageReader<AppExit>, recorder: Res<Recorder>, options: Res<Options>) {
    if exit.read().next().is_none() {
        return;
    }
    let (Some(file), Some(tape)) = (&options.keep, recorder.last()) else { return };
    match kept::write(file, &tape.write()) {
        Ok(()) => println!("replay: {} ticks in {}", tape.ticks, file.display()),
        Err(why) => eprintln!("could not save {}: {why}", file.display()),
    }
}

/// For a scripted run with `--watch`: the fight in this file, read to its end.
pub fn opened(file: &std::path::Path, own: Tuning) -> Result<Sim, String> {
    let text = kept::read(file).map_err(|why| why.to_string())?;
    let mut sim = Sim::watching_again(Arc::new(Tape::read(&text)?), own).ok_or(OTHER)?;
    let plays = sim.plays.as_mut().expect("it was just made");
    plays.read_on(Duration::MAX);
    println!("replay: {} of {} ticks are the fight that it was", plays.until, plays.tape.ticks);
    if plays.is_worth_it() { Ok(sim) } else { Err(OTHER.into()) }
}

/// What the player is told about a fight that this build would make another one of.
pub const OTHER: &str = "Another version of the game made this replay, and in this one the fight would go differently";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Fight;
    use mech_sim::{Fp, Place};
    use tape::tests::{a_fight, a_short_fight, fought};

    fn watched(tape: Tape) -> Sim {
        let mut sim = Sim::watching_again(Arc::new(tape), Tuning::default()).unwrap();
        // The clock may go meanwhile.
        sim.play_on();
        assert!(!sim.is_read() && sim.world.tick == 0 && !sim.plays.as_ref().unwrap().stands);
        assert!(sim.plays.as_mut().unwrap().read_on(Duration::MAX) && sim.is_read());
        sim
    }

    #[test]
    fn a_jump_leads_to_exactly_what_was_there() {
        let mut then = Vec::new();
        let ticks = 50 * SECOND;
        let tape = fought(a_short_fight(), ticks, |world| then.push((world.checksum(), world.ruins.holes.len())));
        let mut sim = watched(tape);
        let plays = sim.plays.as_ref().unwrap();
        assert!(plays.whole && plays.until == ticks && !plays.downs.is_empty(), "somebody is beaten in it");
        for to in [900, 30, 1, 2_999, 1_800, 1_801, ticks, 119, 120, 121, 240, 5 * ticks] {
            let mut seen = 0;
            let Leapt(past) = sim.leap(to, |_| seen += 1);
            let to = to.min(ticks);
            assert_eq!(sim.world.tick, to);
            assert_eq!(sim.world.checksum(), then[to as usize - 1].0, "{to}");
            assert_eq!(seen, to.min(WARMS), "every shot has its trail by then");
            assert!(past.iter().all(|(_, ago)| *ago >= 0.0));
            // And it goes on from there as it did.
            if to < ticks {
                sim.play_on();
                assert_eq!(sim.world.checksum(), then[to as usize].0, "after {to}");
            }
        }
        sim.leap(0, |_| {});
        assert!(sim.world.tick == 0 && sim.world.events.is_empty());
    }

    #[test]
    fn it_stands_still_at_its_end_and_goes_on_from_wherever_somebody_jumps_to() {
        let mut sim = watched(fought(a_fight(Place::Colony, Fight::Duel), 300, |_| {}));
        for _ in 0..400 {
            sim.play_on();
        }
        assert!(sim.world.tick == 300 && sim.plays.as_ref().unwrap().stands && sim.world.events.is_empty());
        sim.leap(100, |_| {});
        assert!(!sim.plays.as_ref().unwrap().stands);
        sim.plays.as_mut().unwrap().stands = true;
        sim.leap(50, |_| {});
        sim.play_on();
        assert!(sim.plays.as_ref().unwrap().stands && sim.world.tick == 50, "whoever stopped it looks round in peace");
    }

    /// A build in which something works differently, which no number of the rules tells of.
    #[test]
    fn a_fight_of_another_build_ends_where_it_would_become_another_one() {
        let tape = fought(a_fight(Place::Colony, Fight::Duel), 20 * SECOND, |_| {});
        let mut sim = Sim::watching_again(Arc::new(tape), Tuning::default()).unwrap();
        let plays = sim.plays.as_mut().unwrap();
        while plays.reads.as_ref().unwrap().world.tick < 700 {
            plays.read_on(Duration::ZERO);
        }
        plays.reads.as_mut().unwrap().world.mechs[1].armor -= Fp::ONE;
        assert!(plays.read_on(Duration::MAX));
        assert!(!plays.whole && plays.is_worth_it());
        assert_eq!(plays.until / SECOND, plays.until.div_ceil(SECOND));
        assert!((600..=720).contains(&plays.until), "{}", plays.until);
        // From the very beginning.
        let mut sim = Sim::watching_again(plays.tape.clone(), Tuning::default()).unwrap();
        let plays = sim.plays.as_mut().unwrap();
        plays.reads.as_mut().unwrap().world.mechs[1].armor -= Fp::ONE;
        assert!(plays.read_on(Duration::MAX) && !plays.whole && !plays.is_worth_it());
    }

    #[test]
    fn nothing_about_the_next_fight_changes_the_one_that_is_watched() {
        let mut sim = watched(fought(a_fight(Place::Colony, Fight::Duel), 300, |_| {}));
        let (level, rules) = (sim.level(), sim.world.tuning);
        sim.set_level(mech_sim::Level::Easy);
        sim.reward(false);
        sim.rules().limb_on = Fp::ONE;
        sim.restart();
        sim.fly_in();
        assert!(!sim.refit(&[default(), default()]) && sim.is_replay());
        assert_eq!((sim.level(), sim.world.tuning), (level, rules));
        assert!(sim.own_tuning().limb_on == Fp::ONE && !sim.own_tuning().rewards_nerve());
    }
}
