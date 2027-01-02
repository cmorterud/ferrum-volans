//! The sounds that play once, and how each is made.
//!
//! What makes them heavy is the same everywhere: a hard edge at the start, a body of noise that
//! darkens as it dies away, a low note that drops, and a tail that rolls on. All of it goes through a
//! soft limit, which is what gives an explosion its weight on small speakers.

use crate::BANK_RATE as RATE;
use crate::dsp::{Cut, Noise, Phase, Soft, hit, share, slide};
use std::f32::consts::TAU;

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Sound {
    /// A foot coming down, walking.
    Step,
    Jump,
    Landing,
    QuickBoost,
    /// The afterburner letting go.
    Launch,
    /// A mech running into something that doesn't give.
    Crash,
    /// The tank running dry, and enough of it filling again.
    Burnout,
    Recovered,
    /// A lock made, and somebody else's lock on you.
    LockedOn,
    LockedBy,
    /// A missile is on its way, one tick of it, and the moment to dodge.
    Incoming,
    Dodge,
    CannonCharge,
    Cannon,
    Missile,
    Plasma,
    /// One heavy round of a stream, one landing on something hard, and the barrels spinning up.
    Gun,
    Round,
    SpinUp,
    /// One great shell being fired, and its casing coming down.
    Shell,
    /// Armor being struck.
    Armor,
    /// A missile, a bolt or an orb going off.
    Blast,
    BigBlast,
    PlasmaBlast,
    /// A mech knocked off balance.
    Stagger,
    /// A mech destroyed.
    Destroyed,
    /// A fuel tank going up.
    FuelTank,
    /// Lightning, striking a mech.
    Thunder,
    /// Things breaking: sheet metal, a mast, a wall.
    Crumple,
    Snap,
    Rubble,
    PowerUp,
    /// The menu: going from one thing to the next, picking one, going back, and starting.
    Nudge,
    Pick,
    Back,
    Go,
    /// The forge: the bell before a pour, and the metal coming down.
    Bell,
    Pour,
    /// The surge: gathering under the cable, letting go, and what it does to armor or the air beside you.
    Gather,
    Discharge,
    Shock,
    /// Thin ice: a crack that runs away through it, and a plate of it giving way.
    IceCrack,
    IceBreak,
    /// A beam cannon letting go, what it burns boiling away, and the barrel venting after it.
    Ray,
    Sear,
    Vent,
    /// Something vast going by, loudest [`PASSING`] seconds in.
    Passing,
    /// A salvo of flares shot out one pair after another, and burning.
    Flares,
    /// Heavy plates swinging out of the way of two rotary cannons, which spin up.
    GatesOpen,
    /// And slamming shut.
    GatesClose,
    /// Fourteen slugs from one barrel.
    Scatter,
    /// One bullet, faster than its own noise.
    Report,
    /// A great shell coming down, lower and louder until it is there.
    Whistle,
    /// A shell opening in the air, and what was in it burning.
    Shower,
    /// A rail gun: air torn by a slug that is gone before it is heard.
    Rail,
    /// Lightning gathering, and leaping.
    Crackle,
    Bolt,
    /// A fan of beams, opening and closing.
    Fan,
    /// A core that is full, and the three of them let go: energy without end, every breech slamming shut at
    /// once, and armor blown off.
    CoreReady,
    Flood,
    Muster,
    Molt,
    /// A drone thrown out of its rack, and the gun of one.
    Release,
    Sting,
    /// A shield going up, what it sounds like when it swallows a shot, and
    /// all of it thrown back.
    Ward,
    Swallow,
    Wave,
    /// The firebrand: guns locked away and armor swinging open, the blade catching, a great cut through the
    /// air, armor parting under it, two of them meeting, and one going out too hot.
    Bared,
    Ignite,
    Slash,
    Rend,
    /// Time holds its breath before a finishing cut.
    Hush,
    /// The blade goes all the way through a mech.
    Sever,
    /// The halves let go of each other.
    Part,
    Clash,
    Gutter,
    /// A shot going by so near that it is felt.
    Whip,
    /// Enough of those: a heartbeat and a note that climbs. And what is let go for them.
    Nerve,
    Reprisal,
    /// One mech running down another.
    Ram,
    /// Somebody on the radio: the button going down, one syllable of what they say, of which nothing can be made out, and
    /// the button coming up.
    RadioOn,
    Murmur,
    RadioOff,
    /// Under the sea: a ring of sound going out and what comes back of it, a hull that groans under the weight of the water, and
    /// a great many bubbles on their way up.
    Sonar,
    Groan,
    Bubbles,
}

/// When whatever makes [`Sound::Passing`] is overhead, in seconds from the start of it.
pub const PASSING: f32 = 1.4;

/// How one kind of sound behaves in the mix.
pub(crate) struct Manner {
    /// How loud, next to the rest.
    pub level: f32,
    /// The least time between two, in seconds, and the most at once.
    pub gap: f32,
    pub most: usize,
    /// How hard it is to push out when everything is busy.
    pub weight: f32,
    /// How far everything else dips under it, and for how long.
    pub dips: Option<(f32, f32)>,
    /// Said to the player rather than heard in the arena: no echo, and nothing dips it.
    pub cue: bool,
    /// Belongs to the menu and not to the fight, so it is heard while the fight stands still.
    pub menu: bool,
}

const fn manner(level: f32, gap: f32, most: usize, weight: f32) -> Manner {
    Manner { level, gap, most, weight, dips: None, cue: false, menu: false }
}

const fn cue(level: f32, gap: f32) -> Manner {
    Manner { level, gap, most: 2, weight: 9.0, dips: None, cue: true, menu: false }
}

const fn great(level: f32, most: usize, dips: (f32, f32)) -> Manner {
    Manner { level, gap: 0.05, most, weight: 6.0, dips: Some(dips), cue: false, menu: false }
}

const fn menu(level: f32) -> Manner {
    Manner { menu: true, ..cue(level, 0.03) }
}

impl Sound {
    /// A slice, so that nobody has to count: two sounds added side by side don't conflict over a number.
    pub const ALL: &'static [Self] = &[
        Self::Step,
        Self::Jump,
        Self::Landing,
        Self::QuickBoost,
        Self::Launch,
        Self::Crash,
        Self::Burnout,
        Self::Recovered,
        Self::LockedOn,
        Self::LockedBy,
        Self::Incoming,
        Self::Dodge,
        Self::CannonCharge,
        Self::Cannon,
        Self::Missile,
        Self::Plasma,
        Self::Gun,
        Self::Round,
        Self::SpinUp,
        Self::Shell,
        Self::Armor,
        Self::Blast,
        Self::BigBlast,
        Self::PlasmaBlast,
        Self::Stagger,
        Self::Destroyed,
        Self::FuelTank,
        Self::Thunder,
        Self::Crumple,
        Self::Snap,
        Self::Rubble,
        Self::PowerUp,
        Self::Nudge,
        Self::Pick,
        Self::Back,
        Self::Go,
        Self::Bell,
        Self::Pour,
        Self::Gather,
        Self::Discharge,
        Self::Shock,
        Self::IceCrack,
        Self::IceBreak,
        Self::Ray,
        Self::Sear,
        Self::Vent,
        Self::Passing,
        Self::Flares,
        Self::GatesOpen,
        Self::GatesClose,
        Self::Scatter,
        Self::Report,
        Self::Whistle,
        Self::Shower,
        Self::Rail,
        Self::Crackle,
        Self::Bolt,
        Self::Fan,
        Self::CoreReady,
        Self::Flood,
        Self::Muster,
        Self::Molt,
        Self::Release,
        Self::Sting,
        Self::Ward,
        Self::Swallow,
        Self::Wave,
        Self::Bared,
        Self::Ignite,
        Self::Slash,
        Self::Rend,
        Self::Hush,
        Self::Sever,
        Self::Part,
        Self::Clash,
        Self::Gutter,
        Self::Whip,
        Self::Nerve,
        Self::Reprisal,
        Self::Ram,
        Self::RadioOn,
        Self::Murmur,
        Self::RadioOff,
        Self::Sonar,
        Self::Groan,
        Self::Bubbles,
    ];

    pub(crate) fn manner(self) -> Manner {
        match self {
            Self::Step => manner(0.34, 0.1, 3, 0.5),
            Self::Jump => manner(0.5, 0.08, 2, 1.0),
            Self::Landing => manner(0.8, 0.08, 3, 1.5),
            Self::QuickBoost => Manner { dips: Some((0.75, 0.12)), ..manner(0.95, 0.08, 3, 3.0) },
            Self::Launch => great(1.3, 2, (0.45, 0.7)),
            Self::Crash => manner(1.0, 0.1, 2, 2.0),
            Self::Burnout | Self::Recovered => cue(0.34, 0.2),
            Self::LockedOn => cue(0.26, 0.1),
            Self::LockedBy => cue(0.24, 0.3),
            Self::Incoming => cue(0.2, 0.05),
            Self::Dodge => cue(0.42, 0.2),
            Self::CannonCharge => manner(0.5, 0.05, 3, 2.5),
            Self::Cannon => Manner { dips: Some((0.6, 0.2)), ..manner(1.1, 0.05, 4, 4.0) },
            Self::Missile => manner(0.42, 0.028, 9, 1.0),
            Self::Plasma => manner(0.62, 0.05, 5, 1.5),
            Self::Gun => manner(0.72, 0.03, 8, 1.6),
            Self::Round => manner(0.42, 0.03, 6, 0.8),
            Self::SpinUp => manner(0.4, 0.1, 2, 1.5),
            Self::Shell => Manner { dips: Some((0.5, 0.25)), ..manner(1.2, 0.05, 3, 4.5) },
            Self::Ray => great(1.35, 2, (0.4, 0.6)),
            Self::Sear => manner(0.5, 0.07, 5, 1.2),
            Self::Vent => manner(0.4, 0.2, 2, 1.0),
            Self::Flares => manner(0.8, 0.2, 3, 2.4),
            Self::GatesOpen => manner(0.85, 0.1, 2, 2.6),
            Self::GatesClose => manner(0.8, 0.1, 2, 2.0),
            Self::Scatter => Manner { dips: Some((0.6, 0.2)), ..manner(1.15, 0.1, 3, 4.0) },
            Self::Report => Manner { dips: Some((0.65, 0.14)), ..manner(1.1, 0.05, 4, 4.0) },
            Self::Whistle => manner(0.5, 0.05, 5, 1.6),
            Self::Shower => manner(0.75, 0.1, 3, 2.2),
            Self::Rail => great(1.4, 2, (0.35, 0.5)),
            Self::Crackle => manner(0.55, 0.05, 3, 2.0),
            Self::Bolt => Manner { dips: Some((0.6, 0.2)), ..manner(1.1, 0.05, 3, 3.6) },
            Self::Fan => manner(0.85, 0.05, 3, 3.0),
            Self::CoreReady => cue(0.4, 0.5),
            Self::Flood => great(1.1, 2, (0.5, 0.5)),
            Self::Muster => great(1.0, 2, (0.6, 0.3)),
            Self::Molt => great(1.3, 2, (0.4, 0.5)),
            Self::Release => manner(0.5, 0.05, 4, 1.4),
            Self::Sting => manner(0.42, 0.05, 5, 0.9),
            Self::Ward => manner(0.7, 0.1, 2, 3.0),
            Self::Swallow => manner(0.6, 0.05, 5, 1.8),
            Self::Wave => great(1.3, 2, (0.4, 0.4)),
            Self::Bared => manner(0.9, 0.1, 2, 3.0),
            Self::Ignite => great(1.15, 2, (0.5, 0.35)),
            Self::Slash => Manner { dips: Some((0.7, 0.15)), ..manner(1.0, 0.08, 3, 3.4) },
            Self::Rend => great(1.4, 2, (0.3, 0.45)),
            Self::Hush => great(1.0, 1, (0.45, 0.8)),
            Self::Sever => great(1.7, 1, (0.2, 0.9)),
            Self::Part => great(0.85, 1, (0.6, 0.6)),
            Self::Clash => great(1.4, 2, (0.3, 0.6)),
            Self::Gutter => manner(0.7, 0.2, 2, 2.2),
            Self::Whip => manner(0.62, 0.05, 3, 3.0),
            Self::Nerve => cue(0.5, 0.5),
            Self::Reprisal => great(1.35, 2, (0.35, 0.6)),
            Self::Ram => great(1.35, 2, (0.4, 0.4)),
            Self::RadioOn => cue(0.2, 0.2),
            // It gives way to every other cue.
            Self::Murmur => Manner { weight: 2.0, ..cue(0.3, 0.05) },
            Self::RadioOff => cue(0.15, 0.2),
            Self::Sonar => great(0.95, 2, (0.6, 0.5)),
            Self::Groan => manner(1.0, 0.3, 2, 3.0),
            Self::Bubbles => manner(0.5, 0.05, 5, 0.9),
            Self::Armor => manner(0.55, 0.035, 5, 1.3),
            Self::Blast => manner(0.62, 0.03, 9, 1.2),
            Self::BigBlast => manner(0.95, 0.05, 4, 2.5),
            Self::PlasmaBlast => manner(0.5, 0.035, 6, 1.0),
            Self::Stagger => manner(0.85, 0.2, 2, 3.0),
            Self::Destroyed => great(1.45, 2, (0.3, 1.4)),
            Self::FuelTank => great(1.2, 4, (0.45, 0.6)),
            Self::Thunder => great(1.4, 2, (0.35, 1.0)),
            Self::Crumple => manner(0.6, 0.04, 6, 1.2),
            Self::Snap => manner(0.5, 0.05, 3, 1.0),
            Self::Rubble => manner(0.75, 0.06, 3, 1.4),
            Self::IceCrack => manner(0.6, 0.05, 4, 1.6),
            Self::IceBreak => manner(0.95, 0.09, 3, 2.2),
            Self::PowerUp => manner(0.5, 0.2, 2, 2.0),
            // Under the fight, never over it.
            Self::Passing => manner(0.4, 1.0, 1, 0.6),
            Self::Gather => manner(0.8, 1.0, 1, 5.0),
            Self::Discharge => great(1.2, 1, (0.5, 0.8)),
            Self::Shock => manner(0.9, 0.08, 3, 3.0),
            Self::Nudge => menu(0.2),
            Self::Pick | Self::Back => menu(0.34),
            Self::Go => menu(0.6),
            Self::Bell => manner(0.8, 1.0, 2, 5.0),
            Self::Pour => manner(1.2, 1.0, 2, 5.0),
        }
    }

    /// How many versions of it there are.
    fn versions(self) -> u32 {
        match self {
            Self::Murmur => 12,
            Self::Missile
            | Self::Gun
            | Self::Round
            | Self::Armor
            | Self::Blast
            | Self::Crumple
            | Self::Step
            | Self::IceCrack
            | Self::Sear
            | Self::Whip => 5,
            Self::Cannon
            | Self::Shell
            | Self::QuickBoost
            | Self::PlasmaBlast
            | Self::BigBlast
            | Self::FuelTank
            | Self::IceBreak
            | Self::Slash
            | Self::Groan
            | Self::Bubbles
            | Self::Rend => 3,
            Self::Landing | Self::Thunder | Self::Plasma | Self::Rubble | Self::Snap | Self::Destroyed | Self::Launch => 2,
            _ => 1,
        }
    }

    fn seconds(self) -> f32 {
        match self {
            Self::Step => 0.5,
            Self::Jump => 0.7,
            Self::Landing => 1.3,
            Self::QuickBoost => 1.1,
            Self::Launch => 3.4,
            Self::Crash => 1.8,
            Self::Burnout => 0.9,
            Self::Recovered => 0.5,
            Self::LockedOn => 0.22,
            Self::LockedBy => 0.34,
            Self::Incoming => 0.07,
            Self::Dodge => 0.3,
            Self::CannonCharge => 0.32,
            Self::Cannon => 2.2,
            Self::Missile => 1.0,
            Self::Plasma => 0.9,
            Self::Gun => 0.7,
            Self::Round => 0.6,
            Self::SpinUp => 0.5,
            Self::Shell => 2.4,
            Self::Ray => 3.0,
            Self::Sear => 0.6,
            Self::Vent => 2.2,
            Self::Flares => 3.2,
            Self::GatesOpen => 1.5,
            Self::GatesClose => 1.4,
            Self::Scatter => 2.0,
            Self::Report => 1.3,
            Self::Whistle => 1.7,
            Self::Shower => 1.8,
            Self::Rail => 2.8,
            Self::Crackle => 0.55,
            Self::Bolt => 1.7,
            Self::Fan => 2.4,
            Self::CoreReady => 0.9,
            Self::Flood => 2.4,
            Self::Muster => 1.4,
            Self::Molt => 2.2,
            Self::Release => 0.7,
            Self::Sting => 0.4,
            Self::Ward => 1.5,
            Self::Swallow => 0.6,
            Self::Whip => 0.4,
            Self::Nerve => 1.0,
            Self::Reprisal => 2.2,
            Self::Ram => 1.8,
            Self::RadioOn => 0.3,
            Self::Murmur => 0.24,
            Self::RadioOff => 0.26,
            Self::Sonar => 4.2,
            Self::Groan => 3.6,
            Self::Bubbles => 1.9,
            Self::Wave => 2.4,
            Self::Bared => 1.2,
            Self::Ignite => 2.0,
            Self::Slash => 1.0,
            Self::Rend => 1.9,
            Self::Hush => 1.3,
            Self::Sever => 2.6,
            Self::Part => 2.0,
            Self::Clash => 2.4,
            Self::Gutter => 2.0,
            Self::Armor => 0.9,
            Self::Blast => 1.6,
            Self::BigBlast => 2.4,
            Self::PlasmaBlast => 1.0,
            Self::Stagger => 1.4,
            Self::Destroyed => 5.0,
            Self::FuelTank => 3.4,
            Self::Thunder => 5.0,
            Self::Crumple => 1.3,
            Self::Snap => 1.1,
            Self::Rubble => 1.6,
            Self::PowerUp => 1.4,
            Self::Passing => 4.0,
            Self::Gather => 3.4,
            Self::Discharge => 3.2,
            Self::Shock => 1.0,
            Self::Nudge => 0.09,
            Self::Pick | Self::Back => 0.35,
            Self::Go => 1.3,
            Self::Bell => 3.4,
            Self::Pour => 6.5,
            Self::IceCrack => 1.3,
            Self::IceBreak => 2.6,
        }
    }

    /// One version of it, at [`RATE`].
    fn make(self, version: u32) -> Vec<f32> {
        let mut sheet = Sheet::new(self.seconds(), self as u32 * 101 + version * 17 + 3);
        // Each version a little higher or lower than the last.
        let tone = 1.0 + 0.07 * (version as f32 - (self.versions() - 1) as f32 / 2.0);
        match self {
            Self::Step => {
                sheet.drop(0.9, (92.0 * tone, 40.0, 0.03), (0.004, 0.075));
                sheet.rush(1.1, (1_600.0, 260.0, 0.05), (0.003, 0.055));
                sheet.ring(0.16, 210.0 * tone, 7, 0.07);
            }
            Self::Jump => {
                sheet.drop(0.6, (70.0, 48.0, 0.1), (0.01, 0.12));
                sheet.rush(1.0, (2_600.0, 500.0, 0.12), (0.008, 0.14));
                sheet.ring(0.1, 320.0, 5, 0.06);
            }
            Self::Landing => {
                sheet.drop(1.3, (105.0 * tone, 29.0, 0.06), (0.003, 0.2));
                sheet.rush(1.7, (2_800.0, 260.0, 0.09), (0.002, 0.15));
                sheet.ring(0.3, 135.0 * tone, 9, 0.2);
                sheet.rumble(0.7, 0.35);
                sheet.drive(1.8);
            }
            Self::QuickBoost => {
                sheet.crack(0.9, 0.006);
                sheet.drop(1.2, (135.0 * tone, 36.0, 0.05), (0.002, 0.16));
                sheet.rush(2.0, (4_600.0 * tone, 600.0, 0.13), (0.003, 0.18));
                sheet.rush(1.5, (520.0 * tone, 260.0, 0.2), (0.003, 0.16));
                sheet.rush(0.35, (1_500.0, 900.0, 0.3), (0.05, 0.3));
                sheet.drive(2.4);
            }
            Self::Launch => {
                // Everything it held back, at once, and then the roar of it going away.
                sheet.crack(1.0, 0.012);
                sheet.drop(1.7, (150.0 * tone, 26.0, 0.12), (0.002, 0.55));
                sheet.rush(2.2, (5_200.0, 800.0, 0.4), (0.004, 0.8));
                sheet.rush(1.7, (560.0, 280.0, 0.6), (0.005, 0.8));
                sheet.rush(0.9, (420.0, 170.0, 0.8), (0.03, 1.1));
                sheet.crackle(0.6, 260.0, 0.7);
                sheet.rumble(1.2, 1.1);
                sheet.drive(3.0);
                sheet.echo(0.26, 0.3);
            }
            Self::Crash => {
                sheet.crack(0.7, 0.01);
                sheet.drop(1.3, (120.0, 31.0, 0.07), (0.002, 0.25));
                sheet.rush(1.9, (4_000.0, 350.0, 0.14), (0.002, 0.22));
                sheet.ring(0.55, 98.0, 12, 0.4);
                sheet.crackle(0.5, 90.0, 0.4);
                sheet.drive(2.0);
            }
            Self::Burnout => {
                sheet.tone(0.7, |age| slide(age, 210.0, 46.0, 0.25), (0.01, 0.35), 0.5);
                sheet.rush(0.5, (1_400.0, 120.0, 0.2), (0.01, 0.2));
            }
            Self::Recovered => {
                sheet.tone(0.6, |age| slide(age, 90.0, 196.0, 0.09), (0.05, 0.2), 0.3);
            }
            Self::LockedOn => {
                sheet.note(0.8, 0.0, 740.0, 0.045);
                sheet.note(1.0, 0.07, 988.0, 0.06);
            }
            Self::LockedBy => {
                sheet.note(1.0, 0.0, 415.0, 0.06);
                sheet.note(1.0, 0.14, 392.0, 0.08);
            }
            Self::Incoming => sheet.note(1.0, 0.0, 880.0, 0.022),
            Self::Dodge => {
                sheet.note(1.0, 0.0, 1_175.0, 0.05);
                sheet.note(1.0, 0.075, 1_175.0, 0.05);
                sheet.note(1.0, 0.15, 1_175.0, 0.07);
            }
            Self::CannonCharge => {
                // Drawn in and held: it rises until the shot cuts it off.
                sheet.tone(0.8, |age| 70.0 + 900.0 * (age / 0.3).powi(3), (0.2, 9.0), 1.1);
                sheet.rush(0.6, (300.0, 4_500.0, 0.2), (0.22, 9.0));
            }
            Self::Cannon => {
                sheet.crack(1.0, 0.008);
                // The bolt: a hard electric tone falling through the floor.
                sheet.tone(1.3, |age| slide(age, 620.0 * tone, 42.0, 0.055), (0.002, 0.2), 2.6);
                sheet.drop(1.5, (125.0 * tone, 28.0, 0.09), (0.002, 0.4));
                sheet.rush(1.9, (5_500.0, 420.0, 0.15), (0.002, 0.3));
                sheet.rush(1.4, (540.0, 250.0, 0.3), (0.003, 0.3));
                sheet.crackle(0.35, 140.0, 0.3);
                sheet.rumble(0.9, 0.7);
                sheet.drive(2.8);
                sheet.echo(0.21, 0.32);
            }
            Self::Missile => {
                sheet.drop(1.1, (115.0 * tone, 52.0, 0.03), (0.002, 0.06));
                sheet.crack(0.4, 0.004);
                sheet.rise(1.2, (450.0, 2_900.0 * tone, 0.12), (0.03, 0.22));
                sheet.drive(1.5);
            }
            Self::Plasma => {
                sheet.tone(1.0, |age| slide(age, 340.0 * tone, 68.0, 0.09), (0.006, 0.22), 1.6);
                sheet.drop(0.9, (88.0, 40.0, 0.08), (0.004, 0.2));
                sheet.rush(0.6, (2_200.0, 300.0, 0.15), (0.01, 0.2));
                sheet.drive(1.6);
            }
            Self::Gun => {
                sheet.crack(1.1, 0.005);
                sheet.drop(1.4, (165.0 * tone, 44.0, 0.028), (0.0015, 0.09));
                sheet.rush(1.9, (4_300.0 * tone, 450.0, 0.05), (0.0015, 0.08));
                sheet.rush(1.5, (560.0 * tone, 300.0, 0.08), (0.0015, 0.075));
                sheet.ring(0.12, 420.0 * tone, 5, 0.05);
                sheet.rumble(0.4, 0.2);
                sheet.drive(2.6);
            }
            Self::Round => {
                sheet.crack(0.9, 0.004);
                sheet.drop(0.9, (150.0 * tone, 55.0, 0.025), (0.0015, 0.06));
                sheet.rush(1.4, (3_000.0 * tone, 350.0, 0.05), (0.0015, 0.08));
                sheet.crackle(0.9, 90.0, 0.15);
                sheet.drive(1.8);
            }
            Self::SpinUp => {
                // The barrels, faster and faster past the same point.
                sheet.tone(0.7, |age| 45.0 + 190.0 * (age / 0.35).min(1.2), (0.12, 0.6), 1.7);
                sheet.rise(0.5, (300.0, 1_800.0, 0.2), (0.15, 0.4));
            }
            Self::Shell => {
                sheet.crack(1.2, 0.01);
                sheet.drop(1.9, (140.0 * tone, 25.0, 0.07), (0.0015, 0.38));
                sheet.rush(2.1, (4_600.0 * tone, 380.0, 0.13), (0.0015, 0.24));
                sheet.rush(1.8, (600.0, 230.0, 0.3), (0.003, 0.32));
                sheet.rumble(1.0, 0.7);
                sheet.drive(3.2);
                sheet.echo(0.23, 0.32);
                // A casing as big as a barrel, landing and rolling.
                for (after, level) in [(0.62, 0.26), (0.86, 0.13), (0.99, 0.07)] {
                    let mut casing = Sheet::new(0.7, 900 + version);
                    casing.ring(1.0, 410.0 * tone, 9, 0.22);
                    casing.crack(0.5, 0.003);
                    casing.drive(1.0);
                    sheet.lay(&casing, after, level);
                }
            }
            Self::Ray => {
                // Only the blow of it. The beam goes on by itself (ray.rs).
                sheet.crack(1.1, 0.014);
                sheet.tone(1.1, |age| slide(age, 900.0, 38.0, 0.09), (0.002, 0.3), 3.0);
                sheet.drop(1.9, (135.0, 23.0, 0.14), (0.002, 0.7));
                sheet.rush(2.0, (6_000.0, 300.0, 0.25), (0.003, 0.5));
                sheet.rumble(1.2, 0.9);
                sheet.drive(3.0);
                sheet.echo(0.24, 0.32);
            }
            Self::Sear => {
                sheet.crack(0.5, 0.006);
                sheet.rush(1.3, (5_200.0 * tone, 1_300.0, 0.15), (0.01, 0.16));
                sheet.drop(0.8, (120.0 * tone, 52.0, 0.05), (0.003, 0.1));
                sheet.crackle(1.2, 240.0, 0.2);
                sheet.drive(1.7);
            }
            Self::Flares => {
                for pair in 0..6 {
                    let after = pair as f32 * 0.07;
                    let mut shot = Sheet::new(self.seconds() - after, self as u32 * 7 + pair);
                    shot.crack(0.9, 0.005);
                    shot.drop(1.0, (210.0 + 14.0 * pair as f32, 70.0, 0.04), (0.002, 0.09));
                    shot.rush(0.8, (7_500.0, 900.0, 0.16), (0.004, 0.17));
                    sheet.lay(&shot, after, 0.8);
                }
                // Magnesium hissing away behind you.
                sheet.rush(0.42, (6_200.0, 2_600.0, 1.8), (0.25, 1.1));
                sheet.crackle(0.45, 90.0, 1.5);
                sheet.drive(1.4);
            }
            Self::Scatter => {
                // A wide, flat boom with an edge on it, and the pump that brings up the next one.
                sheet.crack(1.3, 0.008);
                sheet.drop(1.7, (170.0 * tone, 30.0, 0.05), (0.0015, 0.26));
                sheet.rush(2.3, (7_200.0 * tone, 520.0, 0.09), (0.0015, 0.17));
                sheet.rush(1.4, (900.0, 260.0, 0.22), (0.003, 0.25));
                sheet.rumble(0.7, 0.5);
                sheet.drive(3.0);
                for (after, pitch) in [(0.62, 210.0), (0.86, 260.0)] {
                    let mut pump = Sheet::new(0.4, 3_100 + pitch as u32);
                    pump.crack(0.5, 0.004);
                    pump.drop(0.5, (150.0, 70.0, 0.04), (0.002, 0.07));
                    pump.ring(0.3, pitch, 6, 0.09);
                    sheet.lay(&pump, after, 0.6);
                }
            }
            Self::Report => {
                // The snap of the bullet, the thump of the charge right behind it, and the street that throws both back.
                sheet.crack(3.2, 0.0035);
                sheet.tone(0.8, |age| slide(age, 1_900.0 * tone, 95.0, 0.012), (0.0008, 0.045), 2.0);
                sheet.drop(1.5, (210.0 * tone, 42.0, 0.03), (0.001, 0.12));
                sheet.rush(3.0, (13_000.0 * tone, 1_500.0, 0.06), (0.0006, 0.06));
                sheet.rush(1.2, (760.0 * tone, 260.0, 0.12), (0.002, 0.13));
                sheet.rumble(0.6, 0.35);
                sheet.drive(2.9);
                sheet.echo(0.19, 0.24);
                // The bolt: back, and home.
                for (after, pitch) in [(0.13, 520.0), (0.22, 390.0)] {
                    let mut bolt = Sheet::new(0.3, 2_700 + pitch as u32);
                    bolt.crack(0.6, 0.002);
                    bolt.ring(0.35, pitch, 7, 0.05);
                    sheet.lay(&bolt, after, 0.42);
                }
            }
            Self::Whistle => {
                let fall = |age: f32| 1_750.0 * tone - 1_150.0 * tone * (age / 1.6).min(1.0).powf(1.4);
                sheet.tone(0.5, fall, (1.5, 0.05), 0.25);
                sheet.tone(0.22, |age| fall(age) * 1.503, (1.55, 0.05), 0.25);
                sheet.rush(0.45, (2_600.0, 700.0, 1.5), (1.5, 0.06));
            }
            Self::Shower => {
                sheet.crack(1.1, 0.006);
                sheet.drop(1.2, (190.0 * tone, 60.0, 0.05), (0.002, 0.14));
                sheet.rush(1.2, (6_800.0, 1_100.0, 0.2), (0.002, 0.2));
                // What burns on the way down.
                sheet.crackle(1.0, 170.0, 0.9);
                sheet.rise(0.5, (3_200.0, 1_200.0, 0.8), (0.12, 0.7));
                sheet.drive(1.8);
            }
            Self::Rail => {
                // A crack like a whip as wide as a street, metal ringing under it, and a floor that drops away.
                sheet.crack(2.2, 0.003);
                sheet.tone(1.2, |age| slide(age, 2_300.0, 70.0, 0.022), (0.001, 0.1), 2.4);
                sheet.drop(2.0, (210.0, 27.0, 0.05), (0.0015, 0.36));
                sheet.rush(2.0, (9_500.0, 700.0, 0.07), (0.001, 0.14));
                sheet.ring(0.5, 118.0, 11, 0.6);
                sheet.rumble(1.3, 0.9);
                // The air falls back in behind it.
                sheet.rise(0.7, (4_200.0, 500.0, 0.6), (0.14, 0.5));
                let mut bolt = Sheet::new(0.7, 4_410);
                bolt.crack(0.8, 0.004);
                bolt.drop(0.8, (160.0, 60.0, 0.04), (0.002, 0.1));
                bolt.ring(0.45, 240.0, 7, 0.14);
                sheet.lay(&bolt, 1.05, 0.55);
                sheet.drive(2.6);
                sheet.echo(0.31, 0.3);
            }
            Self::Crackle => {
                sheet.crackle(1.6, 260.0, 0.45);
                sheet.tone(0.35, |age| 180.0 + 900.0 * (age / 0.45).min(1.0).powi(2), (0.3, 0.05), 2.2);
                sheet.rise(0.5, (1_800.0, 6_000.0, 0.45), (0.35, 0.05));
                sheet.drive(2.0);
            }
            Self::Bolt => {
                sheet.crack(1.8, 0.004);
                sheet.crackle(1.9, 380.0, 0.22);
                sheet.rush(2.0, (8_800.0, 900.0, 0.08), (0.001, 0.13));
                sheet.drop(1.3, (140.0, 40.0, 0.06), (0.002, 0.22));
                sheet.tone(0.6, |age| slide(age, 1_300.0, 120.0, 0.05), (0.001, 0.12), 2.8);
                sheet.rumble(0.9, 0.7);
                sheet.drive(2.6);
            }
            Self::Bared => {
                // What it holds sears away, and one plate after another swings out with a gasp.
                sheet.crackle(1.3, 340.0, 0.3);
                for (after, note) in [(0.05, 141.0), (0.21, 172.0), (0.29, 196.0), (0.37, 233.0)] {
                    let mut plate = Sheet::new(0.6, note as u32);
                    plate.crack(0.8, 0.003);
                    plate.drop(0.8, (note, 46.0, 0.04), (0.002, 0.09));
                    plate.ring(0.4, note * 1.6, 8, 0.12);
                    sheet.lay(&plate, after, 0.8);
                }
                sheet.rise(1.1, (500.0, 6_000.0, 0.45), (0.3, 0.2));
                sheet.drive(1.9);
            }
            Self::Ignite => {
                // It catches with a thump, and two notes that don't quite agree settle into a hum.
                sheet.crack(1.0, 0.008);
                sheet.drop(1.5, (150.0, 38.0, 0.07), (0.002, 0.3));
                sheet.rush(1.4, (7_000.0, 700.0, 0.25), (0.004, 0.3));
                sheet.tone(0.7, |age| slide(age, 460.0, 98.0, 0.09), (0.004, 0.6), 2.4);
                sheet.tone(0.5, |age| slide(age, 690.0, 149.0, 0.11), (0.004, 0.5), 1.8);
                sheet.crackle(0.5, 90.0, 0.3);
                sheet.drive(2.1);
            }
            Self::Slash => {
                // Air tears open along the edge: up, past the ear, and gone.
                let near = |age: f32| (-((age - 0.13) / 0.09).powi(2)).exp();
                let mut soft = Soft::default();
                sheet.layer(|age, noise| {
                    3.0 * soft.run(noise.next(), share((900.0 + 5_200.0 * near(age)) * tone, RATE)) * near(age)
                });
                sheet.tone(0.8, |age| tone * (105.0 + 190.0 * near(age)), (0.05, 0.3), 2.6);
                sheet.tone(0.4, |age| tone * (158.0 + 300.0 * near(age)), (0.05, 0.24), 2.0);
                sheet.drive(2.2);
            }
            Self::Rend => {
                // A blow like a shell's, and then metal boiling away.
                sheet.crack(1.2, 0.01);
                sheet.drop(1.9, (170.0 * tone, 33.0, 0.07), (0.002, 0.34));
                sheet.rush(1.6, (8_000.0 * tone, 900.0, 0.3), (0.003, 0.34));
                sheet.ring(0.6, 143.0 * tone, 10, 0.4);
                sheet.tone(0.6, |age| slide(age, 1_300.0 * tone, 210.0, 0.12), (0.002, 0.24), 3.0);
                sheet.crackle(1.1, 260.0, 0.45);
                sheet.drive(2.6);
            }
            Self::Hush => {
                // Everything is drawn in toward the edge: a low blow, and then air that rises until the blade comes.
                sheet.drop(1.6, (96.0, 26.0, 0.16), (0.004, 0.5));
                let mut soft = Soft::default();
                sheet.layer(|age, noise| {
                    let full = (age / 0.6).min(1.0).powi(3) * (1.0 - ((age - 0.6) / 0.1).clamp(0.0, 1.0));
                    2.6 * soft.run(noise.next(), share(300.0 + 4_800.0 * full, RATE)) * full
                });
                sheet.tone(0.35, |age| 62.0 + 40.0 * age, (0.3, 0.5), 1.2);
                sheet.drive(1.4);
            }
            Self::Sever => {
                // One clean stroke, that sings on in the metal it went through.
                let near = |age: f32| (-((age - 0.25) / 0.1).powi(2)).exp();
                let mut soft = Soft::default();
                sheet.layer(|age, noise| 3.4 * soft.run(noise.next(), share(1_100.0 + 7_500.0 * near(age), RATE)) * near(age));
                let after = |age: f32| (age - 0.23).max(0.0);
                let mut phase = Phase::default();
                sheet.layer(|age, _| {
                    let struck = if age < 0.23 { 0.0 } else { hit(after(age), 0.003, 0.5) };
                    2.1 * phase.sine(slide(after(age), 150.0, 29.0, 0.09), RATE) * struck
                });
                for (note, level) in [(1_244.0, 0.17), (1_891.0, 0.13), (2_793.0, 0.09), (4_310.0, 0.06)] {
                    let mut phase = Phase::default();
                    sheet.layer(
                        |age, _| if age < 0.23 { 0.0 } else { level * phase.sine(note, RATE) * hit(after(age), 0.002, 0.45) },
                    );
                }
                sheet.drive(2.0);
            }
            Self::Part => {
                // Hot metal gives, groans, and drips.
                sheet.tone(0.8, |age| 88.0 - 26.0 * age + 7.0 * (age * 21.0).sin(), (0.05, 0.7), 3.4);
                sheet.tone(0.4, |age| 203.0 - 70.0 * age + 15.0 * (age * 13.0).sin(), (0.08, 0.5), 2.8);
                sheet.rush(0.9, (2_600.0, 500.0, 0.5), (0.02, 0.5));
                sheet.crackle(1.3, 170.0, 0.7);
                sheet.ring(0.3, 118.0, 7, 0.5);
                sheet.drive(1.8);
            }
            Self::Clash => {
                // Neither gives way: a bright chord that beats against itself, over a blow.
                sheet.crack(1.3, 0.008);
                sheet.drop(1.7, (210.0, 41.0, 0.06), (0.002, 0.3));
                for (note, level) in [(311.0, 0.5), (329.0, 0.5), (698.0, 0.34), (741.0, 0.3), (1_480.0, 0.16)] {
                    sheet.tone(level, |age| note * (1.0 + 0.1 * (-age * 9.0).exp()), (0.002, 0.5), 2.2);
                }
                sheet.rush(1.3, (9_000.0, 1_400.0, 0.4), (0.002, 0.4));
                sheet.crackle(1.4, 320.0, 0.5);
                sheet.drive(2.3);
            }
            Self::Gutter => {
                // The light sinks away and the armor breathes out.
                sheet.tone(0.7, |age| slide(age, 150.0, 34.0, 0.25), (0.004, 0.4), 2.4);
                sheet.crack(0.6, 0.006);
                sheet.rush(1.3, (5_200.0, 900.0, 0.8), (0.05, 0.7));
                sheet.crackle(0.5, 60.0, 0.6);
                sheet.drive(1.6);
            }
            Self::Fan => {
                // A glow, then a chord of thin notes that spreads apart and comes together again.
                let open = |age: f32| (((age - 0.35) / 1.7).clamp(0.0, 1.0) * std::f32::consts::PI).sin();
                let swell = |age: f32| (age / 0.35).min(1.0).powi(2) * (1.0 - ((age - 2.0) / 0.25).clamp(0.0, 1.0));
                sheet.rise(0.5, (900.0, 5_200.0, 0.3), (0.3, 0.12));
                for (note, spread) in [(196.0, -0.16), (293.0, -0.05), (440.0, 0.07), (660.0, 0.19)] {
                    let mut phase = Phase::default();
                    sheet.layer(|age, _| 0.34 * swell(age) * phase.sine(note * (1.0 + spread * open(age)), RATE));
                }
                let mut soft = Soft::default();
                sheet.layer(|age, noise| {
                    let hiss = soft.run(noise.next(), share(1_500.0 + 3_500.0 * open(age), RATE));
                    1.5 * hiss * if age < 0.35 { 0.1 } else { swell(age) }
                });
                sheet.drive(2.2);
            }
            Self::CoreReady => {
                // Three notes that climb.
                for (after, note) in [(0.0, 523.0), (0.11, 784.0), (0.22, 1_175.0)] {
                    let mut chime = Sheet::new(0.6, note as u32);
                    chime.tone(0.6, |_| note, (0.004, 0.16), 0.6);
                    chime.tone(0.2, |_| note * 2.0, (0.004, 0.08), 0.4);
                    sheet.lay(&chime, after, 0.8);
                }
            }
            Self::Flood => {
                sheet.crack(0.9, 0.006);
                sheet.drop(1.6, (120.0, 34.0, 0.08), (0.003, 0.4));
                sheet.tone(0.9, |age| 55.0 + 330.0 * (age / 0.7).min(1.0).powf(0.6), (0.2, 0.7), 1.6);
                sheet.tone(0.5, |age| 82.0 + 497.0 * (age / 0.7).min(1.0).powf(0.6), (0.25, 0.6), 1.2);
                sheet.rise(1.4, (500.0, 6_500.0, 0.5), (0.25, 0.6));
                sheet.drive(1.9);
            }
            Self::Muster => {
                // One breech after another, faster than can be counted, and a last heavy one.
                for (step, after) in [0.0, 0.07, 0.13, 0.18, 0.22, 0.3].into_iter().enumerate() {
                    let mut breech = Sheet::new(0.7, 5_200 + step as u32);
                    breech.crack(0.9, 0.004);
                    breech.drop(0.9, (170.0 - 14.0 * step as f32, 44.0, 0.04), (0.002, 0.12));
                    breech.ring(0.5, 210.0 - 21.0 * step as f32, 8, 0.2);
                    sheet.lay(&breech, after, if step == 5 { 1.2 } else { 0.7 });
                }
                sheet.rise(0.5, (700.0, 3_800.0, 0.3), (0.2, 0.2));
                sheet.drive(1.9);
            }
            Self::Molt => {
                sheet.explosion(0.8, tone);
                sheet.crackle(1.3, 210.0, 0.3);
                for (after, note) in [(0.03, 128.0), (0.09, 171.0), (0.2, 96.0), (0.42, 143.0), (0.66, 188.0)] {
                    let mut plate = Sheet::new(1.1, note as u32);
                    plate.crack(0.6, 0.004);
                    plate.ring(0.8, note, 10, 0.34);
                    sheet.lay(&plate, after, 0.7 * (1.0 - after));
                }
                sheet.drive(1.8);
            }
            Self::Release => {
                // A latch, and a small engine that screams away.
                sheet.crack(0.8, 0.003);
                sheet.drop(0.5, (190.0, 80.0, 0.03), (0.002, 0.06));
                sheet.tone(0.35, |age| 420.0 + 1_500.0 * (age / 0.5).min(1.0).powf(0.7), (0.03, 0.22), 2.0);
                sheet.rush(1.1, (2_600.0, 5_200.0, 0.2), (0.02, 0.2));
                sheet.drive(1.7);
            }
            Self::Sting => {
                sheet.crack(1.0, 0.002);
                sheet.tone(0.8, |age| slide(age, 1_700.0, 330.0, 0.03), (0.001, 0.05), 2.2);
                sheet.drop(0.6, (260.0, 110.0, 0.02), (0.001, 0.05));
                sheet.drive(1.9);
            }
            Self::Ward => {
                // Two leaves part, and then a low chord stands in the air and dies away.
                sheet.crack(0.7, 0.004);
                sheet.drop(0.9, (150.0, 48.0, 0.05), (0.002, 0.16));
                sheet.rise(0.6, (400.0, 3_600.0, 0.3), (0.2, 0.16));
                let stands = |age: f32| (age / 0.12).min(1.0) * ((1.45 - age) / 1.1).clamp(0.0, 1.0);
                for (note, loud) in [(73.0, 0.34), (110.0, 0.26), (147.0, 0.2), (221.0, 0.12)] {
                    let mut phase = Phase::default();
                    let beat = move |age: f32| 1.0 + 0.25 * (age * note * 0.05 * std::f32::consts::TAU).sin();
                    sheet.layer(|age, _| loud * stands(age) * beat(age) * phase.sine(note * (1.0 + 0.05 * age), RATE));
                }
                sheet.drive(1.9);
            }
            Self::Swallow => {
                // Backwards: it swells and is cut off.
                sheet.rise(0.9, (700.0, 2_600.0, 0.16), (0.13, 0.03));
                sheet.tone(0.9, |age| 300.0 - 210.0 * (age / 0.3).min(1.0), (0.05, 0.16), 1.6);
                sheet.drop(0.8, (120.0, 46.0, 0.06), (0.03, 0.14));
                sheet.drive(1.8);
            }
            Self::Wave => {
                sheet.crack(1.2, 0.006);
                sheet.drop(2.2, (150.0, 25.0, 0.09), (0.002, 0.5));
                sheet.tone(0.8, |age| slide(age, 620.0, 55.0, 0.1), (0.002, 0.3), 2.2);
                sheet.rush(1.8, (6_000.0, 380.0, 0.22), (0.004, 0.35));
                sheet.rumble(1.2, 1.0);
                sheet.drive(2.3);
                sheet.echo(0.27, 0.28);
            }
            Self::Whip => {
                // It is past before it is heard: a snap, and air that closes behind it, lower and lower.
                sheet.crack(0.5, 0.002);
                sheet.rush(1.5, (7_500.0 * tone, 900.0, 0.09), (0.012, 0.09));
                sheet.tone(0.5, |age| slide(age, 1_250.0 * tone, 290.0, 0.06), (0.008, 0.08), 0.9);
                sheet.drive(1.5);
            }
            Self::Nerve => {
                // Two beats of a heart, and over them a fifth that opens to an octave.
                for (after, loud) in [(0.0, 1.0), (0.17, 0.8)] {
                    let mut beat = Sheet::new(0.4, 6_100 + (after * 100.0) as u32);
                    beat.drop(1.4, (130.0, 52.0, 0.04), (0.003, 0.1));
                    sheet.lay(&beat, after, loud);
                }
                for (after, pitch) in [(0.05, 392.0), (0.13, 587.0), (0.22, 784.0)] {
                    sheet.note(0.4, after, pitch, 0.3);
                }
            }
            Self::Reprisal => {
                // Everything is drawn in for as long as the spears take to come, and then they tear loose in one run.
                sheet.tone(0.7, |age| 70.0 + 620.0 * (age / 0.3).min(1.0).powi(2), (0.24, 0.12), 2.0);
                sheet.rise(1.0, (600.0, 7_000.0, 0.16), (0.26, 0.08));
                let mut burst = Sheet::new(1.8, 6_200);
                burst.crack(1.2, 0.006);
                burst.drop(2.0, (140.0, 27.0, 0.08), (0.002, 0.45));
                burst.rush(1.6, (6_500.0, 420.0, 0.2), (0.003, 0.3));
                burst.rumble(0.9, 0.8);
                sheet.lay(&burst, 0.3, 1.3);
                for step in 0..12_u8 {
                    let mut spear = Sheet::new(0.4, 6_210 + u32::from(step));
                    let high = 900.0 + 90.0 * f32::from(step);
                    spear.crack(0.6, 0.002);
                    spear.tone(0.6, |age| slide(age, high * 2.0, high * 0.3, 0.05), (0.001, 0.07), 1.8);
                    sheet.lay(&spear, 0.3 + 0.0333 * f32::from(step), 0.55);
                }
                sheet.drive(2.1);
                sheet.echo(0.23, 0.25);
            }
            Self::Ram => {
                // Two of them, seventeen metres tall each, and neither gives way.
                sheet.crack(1.3, 0.008);
                sheet.drop(2.4, (95.0, 24.0, 0.07), (0.002, 0.4));
                sheet.ring(1.1, 58.0, 12, 0.5);
                sheet.ring(0.6, 143.0, 9, 0.25);
                sheet.rush(1.1, (3_200.0, 300.0, 0.1), (0.002, 0.2));
                sheet.crackle(1.1, 170.0, 0.35);
                sheet.drive(2.4);
                sheet.echo(0.19, 0.25);
            }
            Self::RadioOn => {
                // A knock, the band opening, and a short tone that says somebody is there.
                sheet.crack(0.5, 0.003);
                sheet.rush(0.5, (3_000.0, 1_600.0, 0.1), (0.004, 0.06));
                sheet.note(0.32, 0.05, 1_060.0, 0.035);
                sheet.over_the_air();
            }
            Self::Murmur => {
                sheet.syllable(version);
                sheet.over_the_air();
            }
            Self::RadioOff => {
                sheet.rush(0.8, (2_600.0, 1_400.0, 0.08), (0.003, 0.045));
                sheet.layer(|age, noise| 0.3 * noise.next() * hit(age - 0.07, 0.001, 0.01));
                sheet.over_the_air();
            }
            Self::Sonar => {
                // One clean note that hardly falls, and the sea gives it back again and again, each time duller.
                let strike = |sheet: &mut Sheet, after: f32, level: f32, pitch: f32, decay: f32| {
                    sheet.layer(|age, _| {
                        let age = age - after;
                        let turn = (pitch * age - 9.0 * age * age) * TAU;
                        level * (turn.sin() + 0.22 * (turn * 2.01).sin() * (-age * 9.0).exp()) * hit(age, 0.006, decay)
                    });
                };
                strike(&mut sheet, 0.0, 0.9, 742.0, 0.5);
                strike(&mut sheet, 0.02, 0.3, 745.5, 1.1);
                strike(&mut sheet, 0.62, 0.3, 737.0, 0.55);
                strike(&mut sheet, 1.35, 0.17, 731.0, 0.7);
                strike(&mut sheet, 2.3, 0.08, 727.0, 0.8);
                sheet.drop(0.5, (70.0, 44.0, 0.1), (0.004, 0.16));
            }
            Self::Groan => {
                // Long plates give way a little at a time: a low note that bends, and another that rubs against it.
                let low = 46.0 * tone;
                sheet.tone(0.9, |age| low * (1.0 + 0.24 * (age * 1.7).sin() - 0.06 * age), (0.35, 1.3), 1.6);
                sheet.tone(0.55, |age| low * 2.37 * (1.0 - 0.1 * (age * 2.3 + 1.0).sin()), (0.6, 0.9), 2.2);
                sheet.rise(0.35, (420.0, 170.0, 1.4), (0.4, 1.1));
                sheet.crackle(0.35, 26.0, 1.6);
                sheet.rumble(0.6, 1.5);
                sheet.drive(1.7);
                sheet.echo(0.23, 0.4);
            }
            Self::Bubbles => {
                // Each of them is a short note that climbs as it shrinks. There are fewer and fewer.
                for nth in 0..46 {
                    let share = nth as f32 / 46.0;
                    let after = 1.45 * share * share + sheet.noise.between(0.0, 0.07);
                    let pitch = sheet.noise.between(190.0, 860.0) * tone;
                    let (level, long) = (sheet.noise.between(0.1, 0.34) * (1.0 - 0.7 * share), sheet.noise.between(0.018, 0.05));
                    sheet.layer(|age, _| {
                        let age = age - after;
                        let turn = pitch * (age + 2.6 * age * age) * TAU;
                        level * turn.sin() * hit(age, 0.003, long)
                    });
                }
                sheet.rush(0.5, (900.0, 320.0, 0.5), (0.03, 0.4));
            }
            Self::GatesOpen => {
                // Two bolts knock back, the plates groan out and thud against their stops, and the drums are up.
                sheet.crack(0.9, 0.005);
                sheet.ring(0.5, 96.0, 9, 0.35);
                sheet.drop(1.1, (120.0, 48.0, 0.06), (0.002, 0.16));
                sheet.rush(0.8, (900.0, 2_400.0, 0.35), (0.08, 0.18));
                let mut stop = Sheet::new(1.0, 2_310);
                stop.crack(0.8, 0.005);
                stop.drop(1.3, (92.0, 36.0, 0.05), (0.002, 0.2));
                stop.ring(0.45, 71.0, 8, 0.3);
                sheet.lay(&stop, 0.4, 1.0);
                sheet.tone(0.6, |age| 38.0 + 240.0 * (age / 0.75).min(1.15).powi(2), (0.35, 0.5), 1.8);
                sheet.tone(0.4, |age| 41.0 + 251.0 * (age / 0.75).min(1.15).powi(2), (0.35, 0.5), 1.8);
                sheet.drive(1.7);
            }
            Self::GatesClose => {
                sheet.rise(0.5, (1_300.0, 260.0, 0.4), (0.05, 0.3));
                sheet.tone(0.35, |age| 230.0 - 190.0 * (age / 0.7).min(1.0), (0.02, 0.4), 1.6);
                let mut slam = Sheet::new(0.9, 2_311);
                slam.crack(1.0, 0.006);
                slam.drop(1.6, (110.0, 34.0, 0.05), (0.002, 0.24));
                slam.ring(0.55, 82.0, 10, 0.32);
                sheet.lay(&slam, 0.46, 1.1);
                sheet.drive(1.7);
            }
            Self::Vent => {
                // Steam under pressure, and the housing ticking as it cools.
                sheet.crack(0.5, 0.004);
                sheet.rush(1.1, (7_000.0, 1_500.0, 0.6), (0.03, 0.5));
                sheet.ring(0.2, 260.0, 7, 0.12);
                sheet.crackle(0.35, 16.0, 1.2);
            }
            Self::Armor => {
                sheet.crack(0.6, 0.004);
                sheet.ring(0.8, 165.0 * tone, 11, 0.24);
                sheet.drop(1.0, (130.0 * tone, 46.0, 0.03), (0.002, 0.1));
                sheet.rush(0.6, (3_200.0, 400.0, 0.05), (0.002, 0.07));
                sheet.drive(1.7);
            }
            Self::Blast => sheet.explosion(0.55, tone),
            Self::BigBlast => sheet.explosion(1.0, tone),
            Self::PlasmaBlast => {
                sheet.tone(0.8, |age| slide(age, 260.0 * tone, 50.0, 0.06), (0.002, 0.14), 2.2);
                sheet.drop(0.9, (110.0, 42.0, 0.05), (0.002, 0.14));
                sheet.rush(1.0, (3_800.0, 300.0, 0.1), (0.002, 0.15));
                sheet.drive(1.8);
            }
            Self::Stagger => {
                sheet.ring(0.9, 74.0, 13, 0.5);
                sheet.tone(0.7, |age| slide(age, 150.0, 52.0, 0.3), (0.01, 0.4), 1.8);
                sheet.crackle(0.8, 120.0, 0.45);
                sheet.drop(1.0, (100.0, 34.0, 0.08), (0.003, 0.25));
                sheet.drive(2.2);
            }
            Self::Destroyed => {
                sheet.explosion(2.0, tone);
                sheet.ring(0.35, 61.0, 14, 0.9);
                sheet.crackle(0.8, 110.0, 1.6);
                // What was left in its racks, going off after it.
                for (after, size) in [(0.24, 0.6), (0.47, 0.8), (0.86, 0.5)] {
                    let mut late = Sheet::new(self.seconds() - after, self as u32 * 7 + (after * 100.0) as u32 + version);
                    late.explosion(size, tone * 1.1);
                    sheet.lay(&late, after, 0.55);
                }
                sheet.drive(1.4);
            }
            Self::FuelTank => {
                sheet.explosion(1.45, tone);
                // Fuel catching: the boom opens up for a moment before it goes.
                sheet.rise(1.4, (180.0, 1_300.0, 0.12), (0.09, 0.5));
                sheet.ring(0.2, 118.0 * tone, 9, 0.3);
                sheet.drive(1.3);
            }
            Self::Thunder => {
                // Torn air: a few cracks close on each other, then the clap, and the roll that goes on after it.
                sheet.crackle(1.6, 420.0, 0.09);
                sheet.explosion(1.6, tone * 1.15);
                for (after, size) in [(0.05, 0.4), (0.12, 0.7), (0.31, 0.9)] {
                    let mut again = Sheet::new(self.seconds() - after, 1_300 + (after * 100.0) as u32 + version * 17);
                    again.explosion(size, tone * 1.3);
                    sheet.lay(&again, after, 0.6);
                }
                sheet.rumble(1.5, 1.7);
                sheet.drive(1.5);
                sheet.echo(0.43, 0.35);
            }
            Self::Crumple => {
                sheet.crack(0.5, 0.006);
                sheet.drop(0.9, (105.0 * tone, 45.0, 0.04), (0.002, 0.12));
                sheet.ring(0.5, 142.0 * tone, 13, 0.16);
                sheet.ring(0.3, 233.0 * tone, 9, 0.1);
                sheet.rush(0.9, (3_400.0 * tone, 350.0, 0.12), (0.003, 0.16));
                sheet.crackle(0.9, 75.0, 0.35);
                sheet.drive(1.8);
            }
            Self::Snap => {
                sheet.crack(1.0, 0.004);
                sheet.ring(0.8, 190.0 * tone, 8, 0.32);
                sheet.drop(0.6, (120.0, 60.0, 0.03), (0.002, 0.08));
                sheet.crackle(0.3, 40.0, 0.3);
                sheet.drive(1.4);
            }
            Self::Bell => {
                // Three strokes on something as big as a mech.
                for after in [0.0, 0.85, 1.7] {
                    let mut stroke = Sheet::new(self.seconds() - after, 733);
                    stroke.crack(0.5, 0.004);
                    stroke.ring(1.0, 196.0, 8, 0.75);
                    stroke.ring(0.5, 98.0, 4, 1.1);
                    sheet.lay(&stroke, after, 0.8);
                }
                sheet.drive(1.3);
            }
            Self::Pour => {
                // It strikes the pool, and then roars for as long as it falls.
                sheet.crack(0.5, 0.012);
                sheet.drop(1.4, (90.0, 25.0, 0.2), (0.01, 0.7));
                sheet.rush(1.6, (2_600.0, 700.0, 0.8), (0.05, 2.6));
                sheet.rush(1.2, (420.0, 260.0, 2.0), (0.12, 3.2));
                sheet.rise(0.7, (900.0, 500.0, 2.0), (0.3, 2.8));
                sheet.crackle(0.7, 240.0, 3.0);
                sheet.rumble(1.2, 3.0);
                sheet.drive(1.9);
            }
            Self::Rubble => {
                sheet.crack(0.5, 0.008);
                sheet.drop(1.2, (98.0 * tone, 33.0, 0.05), (0.002, 0.18));
                sheet.rush(1.3, (1_900.0, 180.0, 0.2), (0.003, 0.25));
                sheet.crackle(1.3, 170.0, 0.45);
                sheet.rumble(0.6, 0.4);
                sheet.drive(1.9);
            }
            Self::PowerUp => {
                sheet.tone(0.8, |age| slide(age, 38.0, 110.0, 0.4), (0.3, 0.6), 0.8);
                sheet.rise(0.5, (120.0, 1_100.0, 0.5), (0.4, 0.4));
                sheet.drop(0.7, (80.0, 45.0, 0.1), (0.01, 0.2));
            }
            Self::Passing => {
                // It swells as it comes, goes over with a thud, and draws its roar away with it.
                let swell = |age: f32| (age / PASSING).min(1.0).powi(2) + 0.2 * (age / 0.05).min(1.0);
                let mut soft = Soft::default();
                sheet.layer(|age, noise| {
                    let cutoff = 160.0 + 900.0 * swell(age);
                    let gone = if age > PASSING { (-(age - PASSING) / 0.5).exp() } else { 1.0 };
                    2.0 * swell(age) * gone * soft.run(noise.next(), share(cutoff, RATE))
                });
                let mut over = Sheet::new(2.6, 1_300);
                over.drop(1.2, (74.0, 30.0, 0.3), (0.05, 0.5));
                over.rush(1.1, (700.0, 120.0, 0.6), (0.04, 0.6));
                sheet.lay(&over, 1.36, 0.8);
                sheet.drive(1.5);
            }
            Self::Gather => {
                // Three seconds of current looking for a way down: it climbs, and buzzes harder as it does.
                sheet.tone(0.8, |age| 48.0 + 60.0 * (age / 3.0).powi(2), (2.6, 0.12), 1.4);
                sheet.tone(0.5, |age| 96.0 + 420.0 * (age / 3.0).powi(3), (2.8, 0.1), 2.6);
                sheet.rise(0.5, (200.0, 3_600.0, 2.2), (2.7, 0.12));
                for step in 0..12 {
                    // Sparks, closer and closer together.
                    let mut spark = Sheet::new(0.2, 700 + step);
                    spark.crack(1.0, 0.003);
                    spark.crackle(0.8, 160.0, 0.08);
                    sheet.lay(&spark, 3.0 * (1.0 - (1.0 - step as f32 / 12.0).powi(2)), 0.15 + 0.02 * step as f32);
                }
            }
            Self::Discharge => {
                sheet.crack(1.2, 0.014);
                sheet.tone(1.0, |age| slide(age, 900.0, 40.0, 0.09), (0.002, 0.4), 2.8);
                sheet.drop(1.9, (130.0, 23.0, 0.12), (0.002, 0.7));
                sheet.rush(1.8, (6_000.0, 500.0, 0.3), (0.003, 0.5));
                sheet.crackle(1.1, 220.0, 1.2);
                sheet.rumble(1.3, 1.3);
                sheet.drive(2.6);
                sheet.echo(0.31, 0.34);
            }
            Self::Shock => {
                sheet.crack(1.0, 0.006);
                sheet.tone(0.9, |age| slide(age, 420.0, 90.0, 0.2), (0.002, 0.25), 3.0);
                sheet.crackle(1.4, 260.0, 0.4);
                sheet.rush(0.8, (6_500.0, 1_200.0, 0.2), (0.002, 0.2));
                sheet.drive(2.0);
            }
            // Machinery rather than beeps: a relay, a latch closing and opening, and a clamp letting go.
            Self::Nudge => {
                sheet.crack(0.5, 0.002);
                sheet.ring(0.35, 640.0, 3, 0.02);
            }
            Self::Pick => {
                sheet.crack(0.6, 0.003);
                sheet.drop(0.9, (170.0, 72.0, 0.03), (0.002, 0.08));
                sheet.ring(0.3, 310.0, 5, 0.07);
            }
            Self::Back => {
                sheet.crack(0.4, 0.003);
                sheet.drop(0.8, (105.0, 60.0, 0.04), (0.003, 0.09));
                sheet.ring(0.2, 205.0, 5, 0.06);
            }
            Self::Go => {
                sheet.crack(0.7, 0.004);
                sheet.drop(1.1, (150.0, 44.0, 0.05), (0.002, 0.2));
                sheet.ring(0.35, 128.0, 9, 0.3);
                sheet.rise(0.6, (140.0, 1_500.0, 0.35), (0.25, 0.4));
                sheet.drive(1.4);
            }
            // A sheet of ice carries high notes faster than low ones, so a crack far along it is heard as a chirp
            // that falls.
            Self::IceCrack => {
                sheet.crack(0.9, 0.003);
                sheet.tone(0.75, |age| slide(age, 2_900.0 * tone, 150.0, 0.035), (0.001, 0.2), 0.5);
                sheet.ring(0.3, 1_150.0 * tone, 7, 0.06);
                sheet.drop(0.6, (130.0, 52.0, 0.03), (0.002, 0.1));
                sheet.crackle(0.45, 70.0, 0.25);
                sheet.drive(1.3);
                sheet.echo(0.15, 0.42);
            }
            Self::IceBreak => {
                sheet.crack(1.0, 0.007);
                sheet.tone(0.6, |age| slide(age, 1_900.0 * tone, 62.0, 0.06), (0.001, 0.4), 0.8);
                sheet.drop(1.4, (105.0 * tone, 29.0, 0.07), (0.002, 0.32));
                sheet.rush(1.4, (4_200.0, 300.0, 0.22), (0.003, 0.3));
                sheet.ring(0.35, 860.0 * tone, 11, 0.14);
                sheet.crackle(1.3, 210.0, 0.7);
                sheet.rumble(0.9, 0.7);
                sheet.drive(2.0);
                sheet.echo(0.19, 0.38);
            }
        }
        if !self.manner().cue {
            sheet.open_up();
        }
        sheet.finish()
    }
}

/// A sound being put together, layer over layer.
struct Sheet {
    samples: Vec<f32>,
    noise: Noise,
}

/// Where a layer's pitch or brightness starts, where it goes, and in about how many seconds.
type Slide = (f32, f32, f32);
/// How many seconds a layer takes to come up, and to die away.
type Shape = (f32, f32);

impl Sheet {
    fn new(seconds: f32, seed: u32) -> Self {
        Self { samples: vec![0.0; (seconds * RATE) as usize], noise: Noise::new(seed) }
    }

    fn layer(&mut self, mut make: impl FnMut(f32, &mut Noise) -> f32) {
        for (index, sample) in self.samples.iter_mut().enumerate() {
            *sample += make(index as f32 / RATE, &mut self.noise);
        }
    }

    /// The hard edge at the start.
    fn crack(&mut self, level: f32, seconds: f32) {
        let (mut cut, mut soft) = (Cut::default(), Soft::default());
        self.layer(|age, noise| {
            let sharp = soft.run(cut.run(noise.next(), share(900.0, RATE)), share(6_500.0, RATE));
            level * 2.2 * sharp * hit(age, 0.0004, seconds)
        });
    }

    /// A low note that drops: the punch.
    fn drop(&mut self, level: f32, (from, to, seconds): Slide, (attack, decay): Shape) {
        let mut phase = Phase::default();
        self.layer(|age, _| level * phase.sine(slide(age, from, to, seconds), RATE) * hit(age, attack, decay));
    }

    /// Noise that darkens, or brightens, as it goes.
    fn rush(&mut self, level: f32, (from, to, seconds): Slide, (attack, decay): Shape) {
        let mut soft = Soft::default();
        self.layer(|age, noise| {
            let cutoff = slide(age, from, to, seconds);
            // Darker noise is quieter, so it is brought back up.
            let even = (9_000.0 / cutoff.max(60.0)).sqrt().min(6.0);
            level * 0.62 * even * soft.run(noise.next(), share(cutoff, RATE)) * hit(age, attack, decay)
        });
    }

    /// The same, rough like a motor burning.
    fn rise(&mut self, level: f32, slide: Slide, (attack, decay): Shape) {
        let (mut soft, mut rough) = (Soft::default(), Soft::default());
        self.layer(|age, noise| {
            let cutoff = crate::dsp::slide(age, slide.0, slide.1, slide.2);
            let even = (9_000.0 / cutoff.max(60.0)).sqrt().min(6.0);
            let flutter = 1.0 + 9.0 * rough.run(noise.next(), share(45.0, RATE));
            level * 0.62 * even * flutter * soft.run(noise.next(), share(cutoff, RATE)) * hit(age, attack, decay)
        });
    }

    /// Deep noise that rolls on.
    fn rumble(&mut self, level: f32, decay: f32) {
        let (mut soft, mut wander) = (Soft::default(), Soft::default());
        self.layer(|age, noise| {
            let roll = 1.0 + 14.0 * wander.run(noise.next(), share(5.0, RATE));
            level * 7.5 * roll * soft.run(noise.next(), share(75.0, RATE)) * hit(age, 0.05, decay)
        });
    }

    /// Bits coming down: many small knocks, fewer and fewer.
    fn crackle(&mut self, level: f32, a_second: f32, decay: f32) {
        let (mut left, mut soft, mut tint) = (0.0_f32, Soft::default(), 0.3);
        self.layer(|age, noise| {
            let chance = a_second / RATE * (-age / decay).exp();
            if noise.between(0.0, 1.0) < chance {
                left = noise.between(0.3, 1.0) * (-age / (2.0 * decay)).exp();
                tint = noise.between(0.04, 0.2);
            }
            left *= 0.998;
            level * 2.6 * soft.run(noise.next() * left, tint) * (age / 0.02).min(1.0)
        });
    }

    /// Struck metal: notes that don't agree with each other, the higher ones gone first.
    fn ring(&mut self, level: f32, lowest: f32, notes: u32, decay: f32) {
        for note in 0..notes {
            // Stretched further apart than a string's, as a plate's are.
            let pitch = lowest * (1.0 + note as f32 * 0.71).powf(1.18) * self.noise.between(0.94, 1.06);
            let (quiet, short) = (1.0 / (1.0 + note as f32 * 0.35), decay / (1.0 + note as f32 * 0.22));
            let start = self.noise.between(0.0, 1.0);
            let mut phase = Phase(start);
            self.layer(|age, _| level * 0.42 * quiet * phase.sine(pitch, RATE) * hit(age, 0.0015, short));
        }
    }

    /// An electric tone: a sine that is pushed about by another, less as it dies away.
    fn tone(&mut self, level: f32, pitch: impl Fn(f32) -> f32, (attack, decay): Shape, edge: f32) {
        let (mut carrier, mut other) = (Phase::default(), Phase::default());
        self.layer(|age, _| {
            let (pitch, shape) = (pitch(age), hit(age, attack, decay));
            let push = other.sine(pitch * 1.41, RATE) * edge * 0.16 * shape.sqrt();
            level * 0.8 * carrier.bent(pitch, push, RATE) * shape
        });
    }

    /// One clean note of a cue.
    fn note(&mut self, level: f32, after: f32, pitch: f32, decay: f32) {
        self.layer(|age, _| {
            let age = age - after;
            let turn = pitch * age * TAU;
            level * (turn.sin() + 0.3 * (turn * 2.0).sin() + 0.12 * (turn * 3.0).sin()) * hit(age, 0.004, decay)
        });
    }

    /// `size` 1 is a cannon bolt going off.
    fn explosion(&mut self, size: f32, tone: f32) {
        let long = size.sqrt();
        self.crack(0.9, 0.007 * long);
        self.drop(1.5, (118.0 * tone / long, 27.0, 0.07 * long), (0.002, 0.27 * size));
        self.rush(2.4, (4_800.0 * tone / long, 380.0, 0.13 * long), (0.002, 0.27 * long));
        self.rush(1.7, (620.0 / long, 240.0, 0.45), (0.006, 0.42 * size));
        self.crackle(0.6, 130.0, 0.35 * size);
        self.rumble(0.9, 0.6 * size);
        self.drive(2.6);
        self.echo(0.17 * long, 0.28);
    }

    /// Something that a mouth might have said: a consonant, and a voice that goes from one vowel to another.
    fn syllable(&mut self, version: u32) {
        /// Where a throat rings, for one vowel each.
        const VOWELS: [[f32; 3]; 6] = [
            [730.0, 1_090.0, 2_440.0],
            [530.0, 1_840.0, 2_480.0],
            [390.0, 1_990.0, 2_550.0],
            [570.0, 840.0, 2_410.0],
            [640.0, 1_190.0, 2_390.0],
            [440.0, 1_020.0, 2_240.0],
        ];
        /// How loud each of the three is, and how long it rings on.
        const RINGS: [(f32, f32); 3] = [(1.0, 80.0), (0.7, 110.0), (0.35, 170.0)];
        let at = version as usize;
        let (from, to) = (VOWELS[at % 6], VOWELS[(at * 5 + 2) % 6]);
        // Seconds of a consonant, and how sharp that is.
        let (first, sharp) = [(0.012, 0.9), (0.05, 0.3), (0.02, 0.0), (0.035, 0.5)][at % 4];
        let voiced = 0.12 + 0.012 * (at % 5) as f32;
        let mut rings = [(0.0_f32, 0.0_f32); 3];
        let (mut turn, mut cut) = (0.0_f32, Cut::default());
        self.layer(|age, noise| {
            let hiss = cut.run(noise.next(), share(1_500.0, RATE)) * sharp * hit(age, 0.002, first);
            let pitch = 122.0 * (1.0 - 0.4 * age) * (1.0 + 0.012 * noise.next());
            turn = (turn + pitch / RATE).fract();
            // The cords snap shut and open slowly.
            let cords = (1.0 - turn).powi(3) - 0.25 + 0.05 * noise.next();
            let aloud = ((age - 0.6 * first) / 0.018).clamp(0.0, 1.0) * ((voiced + 0.07 - age) / 0.07).clamp(0.0, 1.0);
            let part = (age / (voiced + 0.05)).min(1.0);
            let mut said = 0.7 * hiss;
            for (index, ((loud, wide), ring)) in RINGS.into_iter().zip(&mut rings).enumerate() {
                let pitch = from[index] + (to[index] - from[index]) * part;
                let holds = (-std::f32::consts::PI * wide / RATE).exp();
                let next = (1.0 - holds) * cords * aloud * 6.0 + 2.0 * holds * (TAU * pitch / RATE).cos() * ring.0
                    - holds * holds * ring.1;
                *ring = (next, ring.0);
                said += loud * next;
            }
            said
        });
    }

    /// Leaves of it what a bad radio does: the middle, too loud for it, with some of the noise between stations.
    fn over_the_air(&mut self) {
        let (mut low, mut lower, mut high) = (Cut::default(), Cut::default(), Soft::default());
        for sample in &mut self.samples {
            *sample = high.run(lower.run(low.run(*sample, share(420.0, RATE)), share(420.0, RATE)), share(3_600.0, RATE));
        }
        self.drive(2.6);
        let (mut cut, mut soft, long) = (Cut::default(), Soft::default(), self.samples.len() as f32 / RATE);
        self.layer(|age, noise| {
            let air = soft.run(cut.run(noise.next(), share(900.0, RATE)), share(3_000.0, RATE));
            0.16 * air * (1.0 - age / long)
        });
    }

    /// Pushes it into a soft limit, which thickens it.
    fn drive(&mut self, hard: f32) {
        let most = self.samples.iter().fold(0.0_f32, |most, sample| most.max(sample.abs())).max(1e-6);
        for sample in &mut self.samples {
            *sample = (*sample / most * hard).tanh();
        }
    }

    /// Brings out what is above the punch. That is where weight is heard on speakers too small for
    /// the lowest notes, and it keeps a blast from sounding like one through a wall.
    fn open_up(&mut self) {
        let (mut body, mut bite) = (Cut::default(), Cut::default());
        for sample in &mut self.samples {
            let above = body.run(*sample, share(260.0, RATE));
            *sample += 1.1 * above + 0.35 * bite.run(above, share(1_700.0, RATE));
        }
    }

    /// The same again from the buildings, darker each time.
    fn echo(&mut self, after: f32, level: f32) {
        let gap = (after * RATE) as usize;
        let mut soft = Soft::default();
        for index in gap..self.samples.len() {
            self.samples[index] += level * soft.run(self.samples[index - gap], share(900.0, RATE)) * 1.6;
        }
    }

    fn lay(&mut self, other: &Self, after: f32, level: f32) {
        let start = (after * RATE) as usize;
        for (sample, add) in self.samples[start..].iter_mut().zip(&other.samples) {
            *sample += level * add;
        }
    }

    /// Takes out what no speaker plays, brings it to the same loudness as every other, and ends it softly.
    fn finish(mut self) -> Vec<f32> {
        let mut cut = Cut::default();
        for sample in &mut self.samples {
            *sample = cut.run(*sample, share(22.0, RATE));
        }
        let window = (0.05 * RATE) as usize;
        let power = |part: &[f32]| (part.iter().map(|sample| sample * sample).sum::<f32>() / window as f32).sqrt();
        let loudest = self.samples.chunks(window).map(power).fold(1e-6, f32::max);
        let peak = self.samples.iter().fold(1e-6_f32, |most, sample| most.max(sample.abs()));
        let gain = (0.36 / loudest).min(0.98 / peak);
        let count = self.samples.len();
        let (rise, fall) = (0.0006 * RATE, 0.06 * RATE);
        for (index, sample) in self.samples.iter_mut().enumerate() {
            let ends = (index as f32 / rise).min((count - 1 - index) as f32 / fall).min(1.0);
            *sample *= gain * ends;
        }
        self.samples
    }
}

/// Every sound that plays once, in all its versions.
pub struct Bank {
    clips: Vec<Vec<Vec<f32>>>,
}

impl Bank {
    /// Takes a moment: do it on a thread of its own.
    pub fn new() -> Self {
        let make = |sound: Sound| (0..sound.versions()).map(|version| sound.make(version)).collect();
        Self { clips: Sound::ALL.iter().copied().map(make).collect() }
    }

    /// The versions of each sound, as they were worked out elsewhere.
    pub(crate) fn of(clips: Vec<Vec<Vec<f32>>>) -> Self {
        Self { clips }
    }

    /// The versions of one sound.
    pub fn versions(&self, sound: Sound) -> &[Vec<f32>] {
        &self.clips[sound as usize]
    }
}

impl Default for Bank {
    fn default() -> Self {
        Self::new()
    }
}
