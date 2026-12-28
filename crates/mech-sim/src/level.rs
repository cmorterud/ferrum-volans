//! How well a bot plays. A lower level fires nearly as much and hits less with it, so that the sky stays
//! as full of shots and there is more time between them that hurt.

use crate::math::{Fp, Vec3Fp, mul, ticks};
use crate::tuning::Tuning;
use crate::world::World;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Level {
    Easy,
    Normal,
    /// As good as a bot gets. Whoever isn't given a level, a player too, is on this one, which changes nothing.
    #[default]
    Hard,
}

/// What a level comes to for the bot.
pub(crate) struct Habits {
    /// Degrees a second that it turns its aim by.
    pub aim: Fp,
    /// Percent of what comes that it tries to dodge, and ticks that it is late with that.
    pub dodge: Fp,
    pub late: u16,
    /// Ticks that it waits with a weapon ready, on average, and at least between opening fire with two of them.
    pub wait: u16,
    pub gap: u16,
    /// Ticks that it attacks for and then holds its fire for. A lull of 0 is none.
    pub attack: u16,
    pub lull: u16,
    /// Ticks that it takes, on average, to think of the reprisal it has ready.
    pub nerve: u16,
    /// Percent as eager to draw its blade as it could be.
    pub blade: u16,
    /// Ticks that it lets a chance to strike with it go by, on average.
    pub hesitate: u16,
    /// Percent of the time that it goes round a guard and doesn't just strike at it.
    pub flank: u16,
    /// Percent of its strikes at a guard that are heavy ones, of the openings that it uses, and of the other one's heavy strikes that
    /// it ends.
    pub heaves: u16,
    pub sees: u16,
    pub stops: u16,
    /// Percent of the lunges that it sees coming that it parries.
    pub parries: u16,
    /// How well it reads somebody who only keeps clicking, in percent.
    pub reads: u16,
    /// Percent of its launches that are for grabbing somebody, and of the rings on it that it gets out by.
    pub grabs: u16,
    pub escapes: u16,
    /// Percent of the launches at it that it answers with its own, and by how many ticks its press is off in a lock.
    pub jousts: u16,
    pub off: u16,
    /// Percent of the times when something great would fall on its enemy that it brings it down.
    pub topples: u16,
}

impl Level {
    pub const ALL: [Self; 3] = [Self::Easy, Self::Normal, Self::Hard];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Easy => "easy",
            Self::Normal => "normal",
            Self::Hard => "hard",
        }
    }

    /// The one above, if there is one.
    pub fn next(self) -> Self {
        if self == Self::Easy { Self::Normal } else { Self::Hard }
    }

    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|level| level.name() == name)
    }

    pub(crate) fn habits(self, tuning: &Tuning) -> Habits {
        match self {
            Self::Easy => Habits {
                aim: tuning.easy_aim,
                dodge: tuning.easy_dodge,
                late: ticks(tuning.easy_late),
                wait: ticks(tuning.easy_wait),
                gap: ticks(tuning.easy_gap),
                attack: ticks(tuning.easy_attack),
                lull: ticks(tuning.easy_lull),
                nerve: ticks(tuning.easy_nerve),
                blade: tuning.easy_blade.to_num(),
                hesitate: ticks(tuning.easy_hesitate),
                flank: tuning.easy_flank.to_num(),
                heaves: tuning.easy_heavy.to_num(),
                sees: tuning.easy_sees.to_num(),
                stops: tuning.easy_stops.to_num(),
                parries: tuning.easy_parry.to_num(),
                reads: tuning.easy_reads.to_num(),
                grabs: tuning.easy_grabs.to_num(),
                escapes: tuning.easy_escapes.to_num(),
                jousts: tuning.easy_jousts.to_num(),
                off: ticks(tuning.easy_off),
                topples: tuning.easy_topples.to_num(),
            },
            Self::Normal => Habits {
                aim: tuning.normal_aim,
                dodge: tuning.normal_dodge,
                late: ticks(tuning.normal_late),
                wait: ticks(tuning.normal_wait),
                gap: ticks(tuning.normal_gap),
                attack: ticks(tuning.normal_attack),
                lull: ticks(tuning.normal_lull),
                nerve: ticks(tuning.normal_nerve),
                blade: tuning.normal_blade.to_num(),
                hesitate: ticks(tuning.normal_hesitate),
                flank: tuning.normal_flank.to_num(),
                heaves: tuning.normal_heavy.to_num(),
                sees: tuning.normal_sees.to_num(),
                stops: tuning.normal_stops.to_num(),
                parries: tuning.normal_parry.to_num(),
                reads: tuning.normal_reads.to_num(),
                grabs: tuning.normal_grabs.to_num(),
                escapes: tuning.normal_escapes.to_num(),
                jousts: tuning.normal_jousts.to_num(),
                off: ticks(tuning.normal_off),
                topples: tuning.normal_topples.to_num(),
            },
            Self::Hard => Habits {
                aim: tuning.bot_aim,
                dodge: tuning.bot_dodge,
                late: 0,
                wait: ticks(tuning.bot_wait),
                gap: 0,
                attack: 0,
                lull: 0,
                nerve: 0,
                blade: 100,
                hesitate: ticks(tuning.blade_hesitate),
                flank: tuning.blade_flank.to_num(),
                heaves: tuning.heavy_bot.to_num(),
                sees: tuning.heavy_sees.to_num(),
                stops: tuning.heavy_stops.to_num(),
                parries: tuning.parry_bot.to_num(),
                reads: tuning.parry_reads.to_num(),
                grabs: tuning.grab_bot.to_num(),
                escapes: tuning.grab_escapes.to_num(),
                jousts: tuning.joust_bot.to_num(),
                off: ticks(tuning.joust_off),
                topples: tuning.topple_bot.to_num(),
            },
        }
    }

    /// Degrees that a shot can go off its line, at a target that boosts at full speed.
    fn miss(self, tuning: &Tuning) -> Fp {
        match self {
            Self::Easy => tuning.easy_miss,
            Self::Normal => tuning.normal_miss,
            Self::Hard => Fp::ZERO,
        }
    }

    /// How much of a reprisal's damage one from a bot of this level does, as a share.
    fn rewards(self, tuning: &Tuning) -> Fp {
        match self {
            Self::Easy => tuning.easy_reprisal / 100,
            Self::Normal => tuning.normal_reprisal / 100,
            Self::Hard => Fp::ONE,
        }
    }
}

impl World {
    /// What share of its damage a reprisal of this mech does.
    pub(crate) fn rewarded(&self, mech: usize) -> Fp {
        self.pay(mech).rewards(&self.tuning)
    }

    /// The level that decides what speed and reprisals do for this mech.
    pub fn pay(&self, mech: usize) -> Level {
        self.rewards.get(mech).copied().flatten().unwrap_or(self.level(mech))
    }

    /// Has speed and reprisals do as much for this mech as for a bot of this level, however well it is played.
    pub fn set_rewards(&mut self, mech: usize, level: Level) {
        self.rewards.resize(self.mechs.len(), None);
        self.rewards[mech] = Some(level);
    }

    /// How well this mech is played, if by a bot.
    pub fn level(&self, mech: usize) -> Level {
        self.levels.get(mech).copied().unwrap_or_default()
    }

    /// Can be changed at any time.
    pub fn set_level(&mut self, mech: usize, level: Level) {
        self.levels.resize(self.mechs.len(), Level::default());
        self.levels[mech] = level;
    }

    /// How far a shot of this mech at something with this velocity can go off its line, in degrees. Whoever
    /// stands still is always hit, and whoever keeps moving hears it go by.
    pub(crate) fn misses_by(&self, mech: usize, velocity: Vec3Fp) -> Fp {
        let most = self.level(mech).miss(&self.tuning);
        if most == 0 {
            return Fp::ZERO;
        }
        mul(most, (velocity.length() / self.tuning.boost_speed.max(Fp::ONE)).min(Fp::ONE))
    }
}
