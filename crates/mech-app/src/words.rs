//! The words over a fight, and when it keeps quiet.
//!
//! There are two reasons for a word: something has to be done now, or a key won't do what it should. Everything else can be
//! told without reading. The flames show a launch and engines that run hot, the corners open as a lock slips, the bar fills
//! as a launch charges, marks round the middle stand for missiles, and all of it can be heard. So before a new word goes in
//! here, ask what the pilot would do about it.

use crate::Draw;
use crate::grab;
use crate::joust;
use crate::mission;
use crate::sim::{PLAYER, Sim};
use crate::topple;
use bevy::prelude::*;
use mech_sim::{Slot, Steep, Strikes, Stroke, Surge, Threat, Weapon};

/// It can be turned off by mistake, so whoever draws this says with which key it comes back.
pub const BOOST_OFF: &str = "BOOST OFF";

/// How a line keeps still, in seconds: how long there has to be a reason before it says anything, how long it stays at
/// least, and how long after the reason is gone. A word that is gone sooner can't be read and only flickers.
struct Pace {
    after: f32,
    least: f32,
    rests: f32,
}

/// Danger is told at once.
const WARNS: Pace = Pace { after: 0.0, least: 0.35, rests: 0.15 };
const TELLS: Pace = Pace { after: 0.1, least: 0.8, rests: 0.25 };
/// Somebody who flies past overhead is out of reach only for a moment.
const EXPLAINS: Pace = Pace { after: 0.5, least: 0.8, rests: 0.3 };

/// One place on the screen that something is said in.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Line {
    /// Nothing for most of a fight.
    pub words: &'static str,
    /// Seconds that there has been a reason for other words, and that these still stay for.
    wanted: f32,
    left: f32,
}

impl Line {
    /// Another `seconds` have gone by, and these words have a reason now.
    fn pass(&mut self, words: &'static str, pace: &Pace, seconds: f32) {
        self.left -= seconds;
        if words == self.words {
            self.wanted = 0.0;
            self.left = self.left.max(pace.rests);
        } else if words.is_empty() {
            self.wanted = 0.0;
            if self.left <= 0.0 {
                self.words = "";
            }
        } else {
            self.wanted += seconds;
            if self.wanted >= pace.after {
                *self = Self { words, wanted: 0.0, left: pace.least };
            }
        }
    }
}

/// What is said in this frame.
#[derive(Resource, Debug, Default)]
pub struct Words {
    /// Over the middle: what has become of the mech.
    pub state: Line,
    /// Under it: how to get out of the way of what comes, and whether to do it now.
    pub warning: Line,
    pub now: bool,
    /// At the lock: why the guns can't hit it.
    pub steep: Line,
}

impl Words {
    /// Whether nothing is said that matters more than a hint.
    pub fn quiet(&self) -> bool {
        self.state.words.is_empty() && self.warning.words.is_empty()
    }

    pub fn pass(&mut self, sim: &Sim, seconds: f32) {
        // The words about a move that is being decided on, or about who won, are enough.
        let over = sim.world.battle.as_ref().is_some_and(|battle| battle.winner.is_some());
        if over || sim.player().commit.poised || sim.world.tick == 0 {
            *self = default();
            return;
        }
        self.state.pass(state(sim), &TELLS, seconds);
        // Nobody can be thrown who is gone.
        if self.state.words == grab::THROWS && sim.player().grab.holds().is_none() {
            self.state = default();
        }
        let (warning, now) = warning(sim);
        self.warning.pass(warning, &WARNS, seconds);
        // It is too late to dodge what has just struck, and to get out of what is over.
        let grab = &sim.player().grab;
        if warning.is_empty() && (sim.player().stagger_ticks > 0 && !grab.busy() || grab.rest > 0 || grab.thrown()) {
            self.warning = default();
        }
        // It keeps its color for as long as it rests.
        self.now = if warning.is_empty() { self.now } else { now };
        self.steep.pass(too_steep(sim).unwrap_or_default(), &EXPLAINS, seconds);
        if self.now && !self.warning.words.is_empty() {
            self.steep = default();
        }
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Words>().add_systems(Update, decide.in_set(Draw::Hud));
}

/// Whatever draws words comes after it.
pub fn decide(time: Res<Time>, sim: Res<Sim>, mut words: ResMut<Words>) {
    words.pass(&sim, time.delta_secs());
}

fn state(sim: &Sim) -> &'static str {
    let mech = sim.player();
    if !mech.alive() {
        "DESTROYED"
    } else if sim.world.tuning.parries() && mech.blade.weight.bare > 0 {
        // Why neither button does anything for a moment.
        if mech.blade.missed() { "PARRIED TOO EARLY" } else { "THEY PARRIED YOU" }
    } else if mech.blade.broken() {
        "GUARD BROKEN: DASH OUT"
    } else if mech.blade.lit() && sim.world.open_to(PLAYER) {
        match sim.world.tuning.strikes() {
            Strikes::Parry => "THEY ARE OPEN: LUNGE",
            Strikes::Heavy => "THEY ARE OPEN: STRIKE",
            Strikes::Quick => "THEIR GUARD IS BROKEN: STRIKE",
        }
    } else if mech.blade.weight.bare > 0 {
        "CAUGHT: DASH OUT"
    } else if mech.blade.lit() && !mech.blade.gathers() && sim.world.gathers_at(PLAYER) {
        "HEAVY STRIKE: TAP FIRST"
    } else if mech.stagger_ticks > 0 && !mech.grab.busy() {
        "STAGGERED: DASH OUT"
    } else if let Some(hint) = grab::hint(mech) {
        hint
    } else if sim.at_the_edge() > 0.4 {
        "EDGE OF THE FIELD: TURN BACK"
    } else if sim.world.thin_ice_under(PLAYER).is_some_and(|worn| worn > 0.3) {
        "THIN ICE: KEEP MOVING"
    } else if mech.burnout {
        // No dash and no launch until enough of it is back.
        "OUT OF ENERGY"
    } else if !mech.boosting && !mech.hovering {
        BOOST_OFF
    } else {
        ""
    }
}

/// What to say if the player's guns can't point where they would have to, with something to do about it.
fn too_steep(sim: &Sim) -> Option<&'static str> {
    let mech = sim.player();
    let hands = [Slot::RightHand, Slot::LeftHand];
    let points = |slot: &Slot| mech.loadout.weapon(*slot).points();
    // Missiles don't mind, and a blade has no use for it. It only matters with something locked, or a trigger pulled at nothing.
    let pulled = || hands.iter().any(|slot| mech.weapons[slot.mount()].windup > 0);
    if !mech.alive() || !(mech.locked || pulled()) || mech.blade.open() || !hands.iter().any(points) || sim.world.has_great_shot()
    {
        return None;
    }
    Some(match (sim.world.out_of_aim(PLAYER)?, mech.grounded) {
        (Steep::High, _) => "TOO STEEP: BACK OFF OR CLIMB",
        (Steep::Low, true) => "TOO STEEP: JUMP",
        (Steep::Low, false) => "TOO STEEP: BACK OFF",
    })
}

/// How to get out of the way of what comes, and whether this is the moment for it. What only comes nearer has no word: a
/// missile has its mark, and a gun that glows for somebody is seen or colors the mark that points at it.
fn warning(sim: &Sim) -> (&'static str, bool) {
    // Only for somebody whom it would strike as they stand.
    let me = sim.player();
    let low = me.alive() && me.position.y < Surge::CLEAR;
    let surge = sim.world.arena.surge.filter(|_| low).and_then(|surge| surge.arrives(sim.world.tick, me.position, me.velocity));
    let alarm = sim.world.alarm(PLAYER);
    let sweeps = alarm.is_some_and(|alarm| alarm.now && alarm.weapon == Weapon::Fan);
    // A blow is told by what gets one out of its way.
    let reaped = sim.world.reaped_at(PLAYER);
    if let Some(cry) = mission::cries(&sim.world) {
        (cry, true)
    } else if let Some(grabbed) = joust::warning(&sim.world).or_else(|| grab::warning(&sim.world)) {
        grabbed
    } else if sim.world.could_parry(PLAYER) {
        // Somebody gathers for a lunge. Whoever presses as soon as they read it is in time.
        ("PARRY", true)
    } else if sim.world.reprisal_at(PLAYER) {
        ("REPRISAL: DODGE", true)
    } else if topple::warns(&sim.world) {
        ("DODGE", true)
    } else if let Some((stroke, true)) = reaped {
        (if stroke.is_jumped() { "JUMP" } else { "DODGE" }, true)
    } else if sim.world.threats(PLAYER).first().is_some_and(Threat::dodge_now) || alarm.is_some_and(|alarm| alarm.now && !sweeps)
    {
        ("DODGE", true)
    } else if sweeps || surge.is_some_and(|ticks| ticks < 40) {
        ("JUMP", true)
    } else if surge.is_some() {
        ("SURGE: GET OFF THE WATER", false)
    } else if let Some((stroke, _)) = reaped {
        let words = match stroke {
            Stroke::Sweep => "SWEEP: JUMP",
            Stroke::Cleave => "CLEAVE: GO SIDEWAYS",
            Stroke::Hook => "FIST: GO SIDEWAYS",
            Stroke::Slam => "SLAM: JUMP",
            Stroke::Stab => "KNIFE: GO SIDEWAYS",
            Stroke::Shear => "KNIVES: JUMP",
            Stroke::Thrust | Stroke::Charge => "LANCE: GO SIDEWAYS",
        };
        (words, false)
    } else if alarm.is_some_and(|alarm| alarm.weapon == Weapon::Quill) {
        // Whoever goes sideways goes with the fan.
        ("NEEDLES: DASH AHEAD OR BACK", false)
    } else {
        ("", false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Fight;
    use mech_sim::{Bot, Fp, Level, TICKS_PER_SECOND};
    use std::collections::BTreeMap;

    const TICK: f32 = 1.0 / TICKS_PER_SECOND as f32;

    /// How often each word came up in how many ticks of a fight on Normal, with a bot in the player's seat, and in how many
    /// of the ticks there was any.
    fn count(fight: Fight, seed: u32, ticks: u32) -> (BTreeMap<&'static str, (u32, u32)>, u32) {
        let mut tuning = crate::nerve::tuning(true);
        (tuning.commit_on, tuning.grab_on) = (Fp::ONE, Fp::ONE);
        let mut sim = Sim::new(default(), fight, tuning, &[default(); 2]).at(Level::Normal);
        let mut own = Bot::new(1_000 + seed * 7, sim.player().aim_yaw).with_blade(30);
        let (mut words, mut said, mut some) = (Words::default(), BTreeMap::new(), 0);
        for _ in 0..ticks {
            let mut inputs = vec![own.think(&sim.world, PLAYER)];
            inputs.extend(sim.bots.iter_mut().enumerate().map(|(index, bot)| bot.think(&sim.world, index + 1)));
            sim.world.step(&inputs);
            let lines = |words: &Words| [words.state, words.warning, words.steep].map(|line| line.words);
            let before = lines(&words);
            words.pass(&sim, TICK);
            for (was, is) in before.into_iter().zip(lines(&words)).filter(|(_, is)| !is.is_empty()) {
                let (times, long): &mut (u32, u32) = said.entry(is).or_default();
                *times += u32::from(was != is);
                *long += 1;
            }
            some += u32::from(lines(&words).iter().any(|words| !words.is_empty()));
        }
        (said, some)
    }

    /// `FIGHTS=24 cargo test -p mech-app words_a_minute -- --ignored --nocapture`
    #[test]
    #[ignore = "a tool: it lists what is said in a duel and in a battle, how often and for how long"]
    fn words_a_minute() {
        let fights = std::env::var("FIGHTS").map_or(8, |fights| fights.parse().expect("a number"));
        let (each, minute) = (3 * 60 * TICKS_PER_SECOND as u32, 60.0 * TICKS_PER_SECOND as f32);
        for fight in [Fight::Duel, Fight::BATTLE] {
            let all: Vec<_> = std::thread::scope(|scope| {
                let runs: Vec<_> = (0..fights).map(|seed| scope.spawn(move || count(fight, seed, each))).collect();
                runs.into_iter().map(|run| run.join().unwrap()).collect()
            });
            let whole = (each * fights) as f32;
            let mut said: BTreeMap<&str, (u32, u32)> = BTreeMap::new();
            for (word, (times, long)) in all.iter().flat_map(|(said, _)| said) {
                let sum = said.entry(word).or_default();
                *sum = (sum.0 + times, sum.1 + long);
            }
            let times: u32 = said.values().map(|(times, _)| times).sum();
            let some: u32 = all.iter().map(|(_, some)| some).sum();
            println!(
                "{}: {:.1} a minute, {:.0}% of the time",
                fight.name(),
                times as f32 / whole * minute,
                some as f32 / whole * 100.0
            );
            for (word, (times, long)) in said {
                let (often, share) = (times as f32 / whole * minute, long as f32 / whole * 100.0);
                println!("  {word:<30} {often:>5.2} a minute, {share:>4.1}%, {:.2} s each", long as f32 / times as f32 * TICK);
            }
        }
    }

    #[test]
    fn a_duel_is_fought_in_silence_but_for_what_calls_for_something() {
        let fights = 4;
        let ticks = 60 * TICKS_PER_SECOND as u32;
        let (mut times, mut some) = (0, 0);
        for seed in 0..fights {
            let (said, any) = count(Fight::Duel, seed, ticks);
            times += said.values().map(|(times, _)| times).sum::<u32>();
            some += any;
        }
        // It was 53 a minute, and close to half of the time.
        assert!(times <= 20 * fights, "{times} in {fights} minutes");
        assert!(some < ticks * fights / 5, "{some} ticks of {}", ticks * fights);
        assert!(times > 0, "a dodge still has its word");
    }

    #[test]
    fn a_word_neither_flickers_nor_comes_late() {
        let mut line = Line::default();
        let mut run = |words, pace: &Pace, ticks: u32| {
            (0..ticks).for_each(|_| line.pass(words, pace, TICK));
            line.words
        };
        assert_eq!(run("DODGE", &WARNS, 1), "DODGE", "at once");
        assert_eq!(run("", &WARNS, 20), "DODGE", "long enough to be read");
        assert_eq!(run("JUMP", &WARNS, 1), "JUMP", "what is pressing now comes first");
        assert_eq!(run("", &WARNS, 40), "");
        assert_eq!(run("TOO STEEP: JUMP", &EXPLAINS, 20), "");
        assert_eq!(run("", &EXPLAINS, 1), "");
        assert_eq!(run("TOO STEEP: JUMP", &EXPLAINS, 20), "", "it has to go on for a while");
        assert_eq!(run("TOO STEEP: JUMP", &EXPLAINS, 20), "TOO STEEP: JUMP");
        assert_eq!(run("TOO STEEP: JUMP", &EXPLAINS, 200), "TOO STEEP: JUMP", "and then it stays");
        assert_eq!(run("", &EXPLAINS, 30), "");
    }

    #[test]
    fn it_says_why_a_key_does_nothing_and_not_what_the_mech_shows() {
        let mut sim = Sim::new(default(), Fight::Duel, default(), &[default(); 2]);
        assert_eq!(state(&sim), "");
        let mech = &mut sim.world.mechs[PLAYER];
        (mech.charging, mech.gliding, mech.hovering, mech.sway) = (true, true, true, Fp::ONE);
        (mech.burn_ticks, mech.heat) = (20, Fp::ONE);
        assert_eq!(state(&sim), "", "all of this is seen and heard");
        sim.world.mechs[PLAYER].burnout = true;
        assert_eq!(state(&sim), "OUT OF ENERGY");
        let mech = &mut sim.world.mechs[PLAYER];
        (mech.burnout, mech.hovering, mech.boosting) = (false, false, false);
        assert_eq!(state(&sim), BOOST_OFF);
        sim.world.mechs[PLAYER].stagger_ticks = 9;
        assert_eq!(state(&sim), "STAGGERED: DASH OUT", "what is worse comes first");
    }
}
