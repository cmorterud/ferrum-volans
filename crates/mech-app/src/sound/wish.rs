//! What a mission asks of the music. By itself it only knows how hard a fight is. A mission knows more than that: that
//! nobody may be woken yet, or that a tower comes down in four seconds.

use crate::radio::Scene;
use mech_sim::{Outcome, TICKS_PER_SECOND, World};
use mech_sound::music::{MusicLevel, Theme};

/// Seconds that a blow which nobody saw coming is still one for.
const JUST: f32 = 0.1;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wish {
    /// How heated it is at least and at most: 0 is calm, 1 is on edge, 2 a fight and 3 as hard as one gets.
    least: f32,
    most: f32,
    /// Seconds until something comes down that all of it leads up to.
    strikes: Option<f32>,
    /// What is played, if it isn't the music of whoever is there.
    theme: Option<Theme>,
    /// What will be before long. It takes a while to work out.
    soon: Option<Theme>,
}

impl Wish {
    /// As the fight goes.
    pub const NONE: Self = Self { least: 0.0, most: 3.0, strikes: None, theme: None, soon: None };

    pub fn least(self, heat: f32) -> Self {
        Self { least: heat, ..self }
    }

    pub fn most(self, heat: f32) -> Self {
        Self { most: heat, ..self }
    }

    /// This, whoever is there.
    pub fn plays(self, theme: Theme) -> Self {
        Self { theme: Some(theme), ..self }
    }

    /// This is what will be played next.
    pub fn soon(self, theme: Theme) -> Self {
        Self { soon: Some(theme), ..self }
    }

    /// What has to be there for it besides the music of whoever is.
    pub fn needs(&self) -> Option<Theme> {
        self.theme.or(self.soon)
    }

    /// Something as large as a hill comes down in so many seconds, and all of it leads up to that. Less than nothing is
    /// how long ago it was. If there is more than one, it is the next that counts.
    pub fn strikes(self, seconds: f32) -> Self {
        let next = |other: f32| other <= seconds;
        if seconds < -JUST || self.strikes.is_some_and(next) { self } else { Self { strikes: Some(seconds), ..self } }
    }

    /// The same in ticks, if that is to come.
    pub fn strikes_in(self, ticks: Option<i64>) -> Self {
        ticks.map_or(self, |ticks| self.strikes(ticks as f32 / TICKS_PER_SECOND as f32))
    }

    /// The same for what happened in this tick, or will.
    pub fn strikes_at(self, world: &World, tick: Option<u32>) -> Self {
        self.strikes_in(tick.map(|tick| i64::from(tick) - i64::from(world.tick)))
    }

    /// Does what it wishes for to the music.
    pub fn change(self, level: MusicLevel) -> MusicLevel {
        let heat = level.heat.clamp(self.least, self.most.max(self.least));
        MusicLevel { theme: self.theme.unwrap_or(level.theme), heat, strikes: self.strikes, ..level }
    }
}

/// What is wished for now, by the mission and by whoever is about to land in front of the player.
pub fn of(world: &World) -> Wish {
    let scene = Scene::of(world);
    // Nobody waits for anything once it is lost.
    if scene.as_ref().is_some_and(|scene| scene.mission.outcome == Some(Outcome::Lost)) {
        return Wish::NONE;
    }
    let wish = scene.map_or(Wish::NONE, |scene| crate::mission::music(&scene));
    world.aces().fold(wish, |wish, rival| wish.strikes_in(world.comes_in(rival.mech).map(i64::from)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::radio::tests::{CAST, watch};
    use crate::sim::PLAYER;
    use bevy::prelude::default;
    use mech_sim::{EventKind, MissionKind};
    use mech_sound::music::{Conductor, ONE_BLOW};
    use std::fmt::Write;

    const TICK: f32 = 1.0 / TICKS_PER_SECOND as f32;

    /// What the music was asked for in one flight by the scripted pilot, tick by tick, and what happened meanwhile.
    struct Heard {
        won: bool,
        /// Seconds until it was decided.
        ends: f32,
        levels: Vec<MusicLevel>,
        /// When each blow came, in seconds.
        blows: Vec<f32>,
        /// How often one was promised that never came.
        broken: usize,
        told: String,
    }

    fn listen(kind: MissionKind, ace: mech_sim::Ace, seed: u32) -> Heard {
        let mut conductor = Conductor::new(PLAYER);
        let mut heard = Heard { won: false, ends: 0.0, levels: Vec::new(), blows: Vec::new(), broken: 0, told: String::new() };
        let (mut last, mut lies) = (MusicLevel::default(), 0);
        watch(kind, ace, seed, |sim| {
            let world = &sim.world;
            world.events.iter().for_each(|event| conductor.hear(world, event));
            let level = of(world).change(conductor.level(world, TICK));
            let now = world.tick as f32 * TICK;
            let mission = world.mission.as_ref().unwrap();
            let mut say = |what: String| writeln!(heard.told, "  {now:>6.1} s  heat {:.1}  {what}", level.heat).unwrap();
            if level.has_struck(&last) {
                // Two in a row are one.
                if heard.blows.last().is_none_or(|blow| now - blow > ONE_BLOW) {
                    say("STRIKES".into());
                    heard.blows.push(now);
                }
            } else if let Some(left) = last.strikes.filter(|was| *was > 0.0 && level.strikes.is_none_or(|left| left > was + 0.2))
            {
                heard.broken += 1;
                say(format!("no blow after all, {left:.1} s before it"));
            }
            if level.turns != last.turns {
                say(format!("goal {} is reached", mission.goal));
            }
            if level.theme != last.theme {
                say(format!("theme of {:?}", level.theme));
            }
            if level.ended != last.ended {
                say(format!("over: {:?}", mission.outcome));
                (heard.won, heard.ends) = (level.ended == Some(true), now);
            }
            if world.events.iter().any(|event| matches!(event.kind, EventKind::SparBroke { .. })) {
                say("a leg breaks".into());
            }
            let lie = world.giant.iter().flat_map(|giant| &giant.spars).filter(|spar| spar.fell).count();
            if lie != std::mem::replace(&mut lies, lie) {
                say("a leg lies there".into());
            }
            let sings = |level: &MusicLevel| level.theme != Theme::StandDown && level.heat >= 2.4;
            if sings(&level) != sings(&last) {
                say(format!("the song {}", if sings(&level) { "opens" } else { "winds up again" }));
            }
            if world.tick.is_multiple_of(5 * TICKS_PER_SECOND as u32) {
                let share =
                    |mech: usize| world.mechs[mech].armor.to_num::<f32>() / world.tuning_of(mech).armor_max.to_num::<f32>();
                let rival = world.aces().next().map(|rival| format!("rival's armor {:.0}%", 100.0 * share(rival.mech)));
                say(rival.unwrap_or_default());
            }
            heard.levels.push(level);
            last = level;
        });
        heard
    }

    /// `MISSION=landfall SEED=3 cargo test -p mech-app what_the_music_does -- --ignored --nocapture`
    #[test]
    #[ignore = "a tool: it writes down what the music does in a mission that the scripted pilot flies, and when"]
    fn what_the_music_does() {
        let asked = std::env::var("MISSION").ok();
        let seed = std::env::var("SEED").map_or(3, |seed| seed.parse().expect("a number"));
        std::thread::scope(|scope| {
            for (kind, ace) in CAST.into_iter().filter(|(kind, _)| asked.as_ref().is_none_or(|asked| asked == kind.name())) {
                scope.spawn(move || print!("\n{}\n{}", kind.name(), listen(kind, ace, seed).told));
            }
        });
    }

    #[test]
    fn every_mission_has_its_silence_its_storm_and_its_last_word() {
        std::thread::scope(|scope| {
            for (kind, ace) in CAST {
                scope.spawn(move || {
                    let name = kind.name();
                    let won = (3..9).map(|seed| listen(kind, ace, seed)).find(|heard| heard.won);
                    let heard = won.unwrap_or_else(|| panic!("{name}: the pilot is meant to win one of these"));
                    let Heard { ends, levels, blows, .. } = &heard;
                    assert_eq!(heard.broken, 0, "{name}: it led up to nothing\n{}", heard.told);
                    // If everything comes down with a blow, none of it does.
                    assert!((2..=9).contains(&blows.len()), "{name}: {blows:?}");
                    let share = |fits: fn(f32) -> bool| {
                        let flown = &levels[..(ends / TICK) as usize];
                        flown.iter().filter(|level| fits(level.heat)).count() as f32 / flown.len() as f32
                    };
                    let (still, storm) = (share(|heat| heat <= 1.0), share(|heat| heat > 2.7));
                    assert!((0.0..0.6).contains(&still) && (0.02..0.7).contains(&storm), "{name}: {still} {storm}");
                    // All that still comes down once it is won has done so before there is nothing more to see.
                    assert!(levels.last().is_some_and(|level| level.strikes.is_none()), "{name}");
                });
            }
        });
    }

    #[test]
    fn whoever_has_lost_waits_for_nothing() {
        use crate::sim::{Fight, Sim};
        for (kind, ace) in CAST {
            let mut world = Sim::new(kind.place(), Fight::Mission(kind), default(), &[default(); 2]).against(Some(ace), 0).world;
            let mission = world.mission.as_mut().unwrap();
            (mission.outcome, mission.ended) = (Some(Outcome::Lost), world.tick);
            assert_eq!(of(&world), Wish::NONE, "{}", kind.name());
        }
    }

    #[test]
    fn the_next_blow_is_the_one_that_counts() {
        let next = |all: &[f32]| all.iter().fold(Wish::NONE, |wish, seconds| wish.strikes(*seconds)).strikes;
        assert_eq!(next(&[4.0, 1.5, 9.0]), Some(1.5));
        assert_eq!(next(&[-2.0, 9.0, -0.5]), Some(9.0));
        assert_eq!(next(&[3.0, -0.02]), Some(-0.02));
        assert_eq!(next(&[-2.0]), None);
    }
}
