//! Listens to the simulation and says how heated the fight is.

use super::player::{MusicLevel, OPENS};
use super::score::Theme;
use mech_sim::{Event, EventKind, Fp, Outcome, Rival, Vec3Fp, Vow, World};

/// Nearer than this, in metres, somebody is close enough for a fight to be in the air.
const NEAR: f32 = 1_100.0;
/// How long what happens stays with it, in seconds.
const STAYS: f32 = 7.0;
/// Slower than this counts for nothing and faster for no more, in metres a second.
const SPEEDS: (f32, f32) = (130.0, 420.0);

/// Conducts for one mech.
pub struct Conductor {
    me: usize,
    /// What has just been happening to it, and what it has done.
    stir: f32,
    /// How bold that was.
    thrill: f32,
    heat: f32,
    /// How many goals have been reached.
    turns: u32,
    /// Whether a rival's song has opened.
    open: bool,
}

fn float(value: Fp) -> f32 {
    value.to_num()
}

impl Conductor {
    pub fn new(me: usize) -> Self {
        Self { me, stir: 0.0, thrill: 0.0, heat: 0.0, turns: 0, open: false }
    }

    /// Takes in one thing that happened.
    pub fn hear(&mut self, world: &World, event: &Event) {
        if let EventKind::GoalReached { .. } = event.kind {
            self.turns += 1;
        }
        let mine = event.mech == self.me;
        let hurt = |damage: Fp| 0.16 + (float(damage) / 500.0).min(0.6);
        let (stir, thrill) = match event.kind {
            EventKind::Hit { damage, by, .. } | EventKind::Blasted { damage, by } if mine || by == self.me => {
                (hurt(damage), 0.012)
            }
            EventKind::Launched { .. } if mine => (0.1, 0.0),
            // Somebody of the other side who opens fire nearby is the start of it, whether it hits or not.
            EventKind::Launched { at, .. } if world.side(event.mech) != world.side(self.me) => {
                (0.12 * (1.0 - self.away(world, at) / NEAR).max(0.0), 0.0)
            }
            EventKind::NearMiss { close, .. } if mine => (0.25, 0.04 + 0.1 * float(close)),
            EventKind::Afterburner { charge } if mine => (0.0, 0.25 * float(charge)),
            EventKind::Clash { with, .. } | EventKind::HeadOn { with, .. } if mine || with == self.me => (0.8, 0.5),
            EventKind::SmashedThrough { other: with, .. } | EventKind::BlownApart { from: with, .. }
                if mine || with == self.me =>
            {
                (0.8, 0.5)
            }
            EventKind::Blocked { by, .. } if mine || by == self.me => (0.6, 0.3),
            EventKind::Rammed { other, .. } | EventKind::Grabbed { other, .. } | EventKind::Smashed { other, .. }
                if mine || other == self.me =>
            {
                (0.8, 0.5)
            }
            EventKind::Reprisal | EventKind::Core { .. } if mine => (0.5, 0.5),
            EventKind::Destroyed { by } if by == self.me => (0.4, 0.25),
            _ => return,
        };
        self.stir = (self.stir + stir).min(2.2);
        self.thrill = (self.thrill + thrill).min(1.3);
    }

    fn away(&self, world: &World, at: Vec3Fp) -> f32 {
        float((at - world.mechs[self.me].middle()).length())
    }

    /// How it is now, `seconds` after the last time.
    pub fn level(&mut self, world: &World, seconds: f32) -> MusicLevel {
        let fades = (-seconds / STAYS).exp();
        self.stir *= fades;
        self.thrill *= fades;
        let me = &world.mechs[self.me];
        let ended = world.mission.as_ref().and_then(|mission| mission.outcome).map(|outcome| outcome == Outcome::Won);
        let speed = ((float(me.velocity.length()) - SPEEDS.0) / (SPEEDS.1 - SPEEDS.0)).clamp(0.0, 1.0);
        let foes = world.units().filter(|(unit, there)| there.alive && world.side(*unit) != world.side(self.me));
        let nearest = foes.map(|(_, there)| self.away(world, there.middle())).fold(f32::INFINITY, f32::min);
        let looms = if nearest.is_finite() { (1.0 - (nearest - NEAR) / NEAR).clamp(0.5, 1.0) } else { 0.0 };

        // Flying fast is worth something with nobody there, too.
        let air = looms.max(0.9 * speed);
        let fight = (self.stir / 0.7).min(1.0);
        let armor = |mech: usize| float(world.mechs[mech].armor) / float(world.tuning_of(mech).armor_max).max(1.0);
        let worn = |mech: usize| ((0.45 - armor(mech)) / 0.3).clamp(0.0, 1.0);
        // It is nearly over, for one of them.
        let duel = world.mechs.len() == 2 || world.aces().next().is_some();
        let other = (0..world.mechs.len())
            .filter(|mech| {
                *mech != self.me && world.mechs[*mech].alive() && (world.rival(*mech).is_some() || world.mechs.len() == 2)
            })
            .map(worn)
            .fold(0.0, f32::max);
        let last = worn(self.me).max(if duel { other } else { 0.0 });
        let nerve = float(me.nerve.charge).min(1.0);
        let bold = 0.35 * speed + 0.45 * last + 0.15 * nerve + 0.55 * self.thrill;
        let heat = if !me.alive() { 0.8 * air } else { air + fight * (1.0 + bold.min(1.0)) };
        // It takes a moment to warm up, and longer to cool.
        let toward = if heat > self.heat { 0.25 } else { 2.5 };
        self.heat += (heat - self.heat) * (1.0 - (-seconds / toward).exp());
        // Whoever is beaten has the last bars of their own song. After a friend's it is the player who has the last word.
        let foe = |rival: &Rival| world.side(rival.mech) != world.side(self.me);
        let rival = world.aces().next().filter(|rival| ended != Some(true) || foe(rival));
        let theme = rival.map_or(Theme::StandDown, |rival| Theme::of(rival.ace));
        let heat = match rival {
            Some(rival) => self.sings(world, rival),
            None => self.heat,
        };
        MusicLevel { theme, heat, ended, turns: self.turns, ..MusicLevel::default() }
    }

    /// A rival has a song, and that is wound up until they have lost half of their armor. Then it opens, and stays so for
    /// as long as both of them stand. With a friend it winds up all the way, unless a mission knows better.
    fn sings(&mut self, world: &World, rival: &Rival) -> f32 {
        let mech = &world.mechs[rival.mech];
        if mech.alive() {
            let half = float(mech.armor) < 0.5 * float(world.tuning_of(rival.mech).armor_max);
            let sworn = world.vow(rival.mech).is_none_or(|vow| vow == Vow::Sealed);
            self.open = world.side(rival.mech) != world.side(self.me) && (half || !sworn);
            // It doesn't close again while they fight.
            if self.open && world.mechs[self.me].alive() {
                return self.heat.max(OPENS);
            }
        }
        // Once it has died away it is over, whatever else goes on.
        self.open &= self.heat >= OPENS;
        if self.open { self.heat } else { self.heat.min(OPENS - 0.1) }
    }

    /// Another fight begins, and nothing of the last one counts.
    pub fn reset(&mut self) {
        *self = Self::new(self.me);
    }
}
