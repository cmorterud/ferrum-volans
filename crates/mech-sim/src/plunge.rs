//! The last duel: two mechs that fall out of orbit, and the air that burns more and more the further down they are.
//!
//! How far down that is follows the fight and not a clock: what the rival has lost, and only slowly the time. It has
//! two halves. In the first both have all that they carry. Then the heat burns the guns off both of them, and there
//! are only blades. When the rival has next to nothing left the two are thrown apart and come at each other once more,
//! and that ends it. After it the fire is over, and the last order comes. What the player does about that is up to
//! them.
//!
//! In between are moments in which nobody has the stick and nobody can be hurt. They are part of the simulation, so
//! that whoever watches them sees where the two really are.

use crate::arena::Arena;
use crate::blade::{Stance, Strike};
use crate::combat::Weapon;
use crate::math::{Fp, Vec2Fp, Vec3Fp, angle_of, fp_int, mul, per_tick, ticks, yaw_of};
use crate::mech::{Buttons, Input};
use crate::mission::Objective;
use crate::places::karman::{self, MIDDLE};
use crate::quills::Quill;
use crate::space::{push, steer};
use crate::tuning::Tuning;
use crate::units::Size;
use crate::world::{Checksum, EventKind, World};
use crate::{Outcome, Slot};
use std::sync::Arc;

/// What it has come to.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Act {
    /// They come toward each other, and nobody shoots yet.
    Opens,
    /// With everything they have.
    Guns,
    /// The heat takes the guns.
    Turns,
    Blades,
    /// Thrown apart, and then at each other once more.
    Pass,
    /// It is over, and so is the fire before long.
    Falls,
    /// The last order has come, and waits for an answer.
    Order,
    /// It has one.
    Done,
}

/// What becomes of the last order.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Choice {
    PowerDown,
    FlyOn,
}

/// How the fall is going.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plunge {
    pub act: Act,
    /// Ticks since it began.
    pub ticks: u32,
    /// How much the air burns, from 0 to 1.
    pub heat: Fp,
    /// So far from the middle the fire leaves room.
    pub room: Fp,
    /// How many stages of the wreckage are gone.
    pub gone: usize,
    /// How long the player has held the key of each answer, in ticks.
    pub held: [u16; 2],
    pub choice: Option<Choice>,
    /// How many times they went past each other without the player striking.
    pub missed: u32,
    /// The player has struck, and it will go in.
    pub struck: bool,
    /// Ticks until a strike that came too early is over.
    early: u16,
    /// What the player's hands were on.
    down: Buttons,
    /// Where the two were when this act began, and the line that they come at each other on.
    from: [Vec3Fp; 2],
    line: Vec3Fp,
    /// The place with less and less in it. None of these ever changes.
    places: Arc<[Arc<Arena>]>,
}

/// How long each of the moments lasts that nobody has the stick in, in ticks.
pub const OPENS: u32 = 330;
pub const TURNS: u32 = 330;
/// The fire goes out in the first seconds of this one, and the rest is for what is said in the quiet after it.
pub const FALLS: u32 = 1170;
const COOLS: u32 = 330;
/// So many ticks into the turn the last of the wreckage goes, and then the guns.
pub const WRECKAGE_GOES: u32 = 24;
pub const GUNS_GO: u32 = 135;
/// They are thrown apart for so long, and then it takes them so long to meet.
pub const PARTS: u32 = 120;
pub const RUSHES: u32 = 100;
/// How long a key is held for an answer.
pub const HOLDS: u16 = 75;
/// How far from the middle each is as the first part begins, as the guns are gone, and before they meet again.
const FACES: Fp = fp_int(190);
const TURNED: Fp = fp_int(66);
const APART: Fp = fp_int(235);
/// And as they meet: past each other's shoulder.
const MEETS: Fp = fp_int(7);
const SHOULDER: Fp = fp_int(9);
/// A strike this long before it counts has to be over before there is another.
const EARLY: u16 = 32;
/// Ticks into a moment that nobody has the stick in from which it can be left out.
const SEEN: u32 = 40;
/// How hot it is as each act begins that is fought in.
const HEAT: [Fp; 4] = [Fp::lit("0.06"), Fp::lit("0.5"), Fp::lit("0.66"), Fp::lit("0.95")];
/// How much room there is without any fire, and with all of it.
const ROOM: (Fp, Fp) = (fp_int(490), fp_int(250));
/// So far outside of that the push back in is as hard as it gets, and it burns.
const SKIN: Fp = fp_int(60);
/// Ticks from one bite of the fire to the next.
const BITE: u32 = 6;
/// The rival is out of it for good.
const FOR_GOOD: u16 = 600;

/// From 0 to 1 and back to standing still.
fn ease(share: Fp) -> Fp {
    let share = share.clamp(Fp::ZERO, Fp::ONE);
    mul(mul(share, share), fp_int(3) - share * 2)
}

fn share(ticks: u32, of: u32) -> Fp {
    (Fp::from_num(ticks.min(of)) / Fp::from_num(of.max(1))).min(Fp::ONE)
}

fn between(from: Vec3Fp, to: Vec3Fp, share: Fp) -> Vec3Fp {
    from + (to - from).scaled(share)
}

impl Plunge {
    pub(crate) fn new() -> Self {
        Self {
            act: Act::Opens,
            ticks: 0,
            heat: HEAT[0],
            room: ROOM.0,
            gone: 0,
            held: [0; 2],
            choice: None,
            missed: 0,
            struck: false,
            early: 0,
            down: Buttons::default(),
            from: [karman::START, karman::RIVAL],
            line: Vec3Fp { z: Fp::ONE, ..Vec3Fp::ZERO },
            places: (0..=karman::STAGES).map(|gone| Arc::new(karman::arena(gone))).collect(),
        }
    }

    /// Whether nobody has the stick.
    pub fn leads(&self) -> bool {
        !matches!(self.act, Act::Guns | Act::Blades)
    }

    /// Whether there is nothing left to fight with but blades.
    pub fn is_bare(&self) -> bool {
        self.act > Act::Turns || self.act == Act::Turns && self.ticks >= GUNS_GO
    }

    /// How far they are with coming at each other, from 0 to 1, once they do.
    pub fn rushes(&self) -> Option<Fp> {
        (self.act == Act::Pass && self.ticks >= PARTS).then(|| share(self.ticks - PARTS, RUSHES))
    }

    /// Whether a strike would go in now.
    pub fn is_the_moment(&self, tuning: &Tuning) -> bool {
        self.act == Act::Pass && !self.struck && self.ticks + u32::from(ticks(tuning.pass_window)) >= PARTS + RUSHES
    }

    /// The place as it was at first, with all of its wreckage.
    pub fn whole(&self) -> &Arena {
        &self.places[0]
    }

    /// Which of the wrecks in that are still there.
    pub fn standing(&self) -> impl Iterator<Item = bool> {
        let left = &self.places[self.gone].hulks;
        self.whole().hulks.iter().map(|hulk| left.iter().any(|one| one.middle == hulk.middle))
    }

    /// Which way the player is from the rival, in the moments that nobody has the stick in.
    pub fn line(&self) -> Vec3Fp {
        self.line
    }

    /// Whoever has seen it can go on to where there is something to do.
    fn skip(&mut self) {
        let to = match self.act {
            Act::Opens if self.ticks > SEEN => OPENS - 1,
            // What happens on the way has to happen.
            Act::Turns if self.ticks > SEEN => {
                if self.ticks < GUNS_GO {
                    GUNS_GO - 1
                } else {
                    TURNS - 1
                }
            }
            // Whoever has just struck may still be at that key.
            Act::Falls if self.ticks > 3 * SEEN => FALLS - 1,
            _ => return,
        };
        self.ticks = self.ticks.max(to);
    }

    fn begin(&mut self, act: Act, from: [Vec3Fp; 2]) {
        (self.act, self.ticks, self.from) = (act, 0, from);
        (self.struck, self.early) = (false, 0);
        let gap = (from[0] - from[1]).flat();
        let line = if gap.length() < 1 { Vec2Fp::new(Fp::ZERO, Fp::ONE) } else { gap.normalized() };
        self.line = Vec3Fp::ZERO.with_flat(line);
    }

    /// Where the two are at this moment of an act that nobody has the stick in. After the last blow nobody is anywhere.
    fn places_of_the_two(&self) -> Option<[Vec3Fp; 2]> {
        let both = |away: Fp| [MIDDLE + self.line.scaled(away), MIDDLE - self.line.scaled(away)];
        let low = Vec3Fp::up(fp_int(8));
        let toward = |away: Fp, share: Fp| {
            let to = both(away);
            [0, 1].map(|who| between(self.from[who], to[who] - low, share))
        };
        match self.act {
            Act::Opens => Some(toward(FACES, ease(share(self.ticks, OPENS)))),
            Act::Turns => Some(toward(TURNED, ease(share(self.ticks, GUNS_GO)))),
            Act::Pass if self.ticks < PARTS => {
                // Fast at first: they are thrown.
                let left = Fp::ONE - share(self.ticks, PARTS);
                Some(toward(APART, Fp::ONE - mul(mul(left, left), left)))
            }
            Act::Pass => {
                let on = share(self.ticks - PARTS, RUSHES);
                let away = APART - mul(APART - MEETS, mul(on, on));
                let side = Vec3Fp::new(-self.line.z, Fp::ZERO, self.line.x).scaled(mul(SHOULDER, on));
                let [me, other] = both(away);
                Some([me + side - low, other - side - low])
            }
            _ => None,
        }
    }

    pub(crate) fn add_to(&self, sum: &mut Checksum) {
        let Self { act, ticks, heat, room, gone, held, choice, missed, struck, early, down, from, line, places: _ } = self;
        sum.add((*act as i64) << 40 | i64::from(*ticks) << 8 | *gone as i64);
        sum.add(i64::from(held[0]) << 32 | i64::from(held[1]) << 16 | i64::from(*early));
        sum.add(choice.map_or(0, |choice| choice as i64 + 1) << 48 | i64::from(*missed) << 1 | i64::from(*struck));
        sum.add(i64::from(down.0));
        sum.fp(*heat);
        sum.fp(*room);
        from.iter().chain([line]).for_each(|at| sum.vec3(*at));
    }
}

impl World {
    /// How the fall is going, if this is the duel in it.
    pub fn plunge(&self) -> Option<&Plunge> {
        self.mission.as_ref()?.plunge.as_ref()
    }

    /// How hard the rival fights with a blade by now, from 0 to 3.
    pub(crate) fn fury(&self) -> usize {
        let left = self.plunge().filter(|plunge| plunge.act == Act::Blades).and_then(|_| self.duel_with());
        left.map_or(0, |(_, armor)| {
            if armor > Fp::lit("0.36") {
                0
            } else if armor > Fp::lit("0.22") {
                1
            } else {
                2
            }
        })
    }

    /// While nobody has the stick, what the two do instead of what they were told to.
    pub(crate) fn take_the_sticks(&mut self, inputs: &[Input]) -> Option<Vec<Input>> {
        let window = self.tuning.pass_window;
        let plunge = self.mission.as_mut()?.plunge.as_mut()?;
        let (now, was) = (inputs[0].buttons, plunge.down);
        plunge.down = now;
        if !plunge.leads() {
            return None;
        }
        let strikes = |buttons: Buttons| buttons.has(Buttons::RIGHT_HAND) || buttons.has(Buttons::SHOULDERS);
        if plunge.act == Act::Pass && plunge.ticks >= PARTS && !plunge.struck {
            let pressed = strikes(now) && !strikes(was);
            if pressed && plunge.early == 0 {
                let counts = plunge.ticks + u32::from(ticks(window)) >= PARTS + RUSHES;
                (plunge.struck, plunge.early) = (counts, if counts { 0 } else { EARLY });
            }
        }
        plunge.early = plunge.early.saturating_sub(1);
        if now.has(Buttons::JUMP) && !was.has(Buttons::JUMP) {
            plunge.skip();
        }
        if plunge.act == Act::Order {
            for (held, button) in plunge.held.iter_mut().zip([Buttons::BLADE, Buttons::AFTERBURNER]) {
                *held = if now.has(button) { *held + 1 } else { held.saturating_sub(4) };
            }
            let answers = [Choice::PowerDown, Choice::FlyOn];
            plunge.choice = answers.into_iter().zip(plunge.held).find(|(_, held)| *held >= HOLDS).map(|(choice, _)| choice);
        }
        let alone = plunge.act >= Act::Falls;
        let calm = |(me, input): (usize, &Input)| {
            if alone {
                return Input { yaw: input.yaw, pitch: input.pitch, ..Input::default() };
            }
            let way = self.mechs[1 - me].position - self.mechs[me].position;
            Input { yaw: yaw_of(way.flat()), pitch: angle_of(way.flat().length(), way.y) as i16, ..Input::default() }
        };
        Some(inputs.iter().enumerate().map(calm).collect())
    }

    /// One tick of the fall. `before` is where everybody was.
    pub(crate) fn plunge_on(&mut self, inputs: &[Input], before: &[Vec3Fp]) {
        /// Sixty times this still fits.
        const FURTHEST: Fp = fp_int(500);
        let Some(mut plunge) = self.mission.as_mut().and_then(|mission| mission.plunge.take()) else { return };
        plunge.ticks += 1;
        self.next_act(&mut plunge);
        self.heat_up(&mut plunge);
        match plunge.act {
            Act::Blades => self.level_out(inputs),
            Act::Falls | Act::Order | Act::Done => self.coast(&plunge),
            _ => {}
        }
        if let Some(places) = plunge.places_of_the_two() {
            for (index, at) in places.into_iter().enumerate() {
                let mech = &mut self.mechs[index];
                // Whatever they were doing, they are taken along. Whoever skips a scene gets to its end in one tick, from however
                // far out, and a speed for all of that way is more than a number holds.
                mech.velocity = (at - before[index]).clamped(FURTHEST).scaled(fp_int(60)).clamped(fp_int(400));
                mech.position = at;
                (mech.grounded, mech.burn_ticks, mech.landing_ticks) = (false, 0, 0);
            }
        }
        if plunge.act == Act::Pass && plunge.ticks >= PARTS {
            self.raise_the_blades(&plunge);
        }
        if plunge.act >= Act::Falls
            && let Some(rival) = self.mechs.get_mut(1)
        {
            rival.down_ticks = FOR_GOOD;
        }
        let (act, room, meet) = (plunge.act, plunge.room, plunge.act == Act::Pass && plunge.ticks >= PARTS + RUSHES);
        self.mission.as_mut().expect("it was there").plunge = Some(plunge);
        // What a blow or a burn comes to depends on how far the fall is, so that has to be known again by now.
        if matches!(act, Act::Guns | Act::Blades) {
            self.hem_in(room);
        }
        if meet {
            self.come_together();
        }
    }

    /// The next act, if this one is over.
    fn next_act(&mut self, plunge: &mut Plunge) {
        let goal = self.mission.as_ref().map_or(0, |mission| mission.goal);
        let next = match plunge.act {
            Act::Opens if plunge.ticks >= OPENS => Act::Guns,
            Act::Guns if goal > 0 => Act::Turns,
            Act::Turns if plunge.ticks >= TURNS => Act::Blades,
            Act::Blades if goal > 1 => Act::Pass,
            Act::Pass if goal > 2 => Act::Falls,
            Act::Falls if plunge.ticks >= FALLS => Act::Order,
            Act::Order if plunge.choice.is_some() => Act::Done,
            _ => plunge.act,
        };
        if next != plunge.act {
            plunge.begin(next, [0, 1].map(|who| self.mechs[who].position));
            if matches!(next, Act::Turns | Act::Pass) {
                self.let_go_of_everything();
            }
        }
        let gone = match plunge.act {
            Act::Opens => 0,
            Act::Guns => usize::from(self.mechs[1].armor * 4 < self.rig(1).body.armor_max * 3),
            Act::Turns if plunge.ticks < WRECKAGE_GOES => plunge.gone.max(1),
            Act::Turns if plunge.ticks < GUNS_GO => 2,
            _ => karman::STAGES,
        };
        if gone > plunge.gone {
            plunge.gone = gone;
            self.arena = plunge.places[gone].clone();
        }
        if plunge.act == Act::Turns && plunge.ticks == GUNS_GO {
            self.light_the_blades();
            let whole = self.rigs[0].body;
            let me = &mut self.mechs[0];
            me.armor = (me.armor + self.tuning.plunge_mends).min(whole.armor_max);
            self.mechs.iter_mut().for_each(|mech| (mech.energy, mech.burnout) = (whole.energy_max, false));
        }
    }

    /// Nothing that anybody was in the middle of goes on from here, and nothing that is on its way arrives.
    fn let_go_of_everything(&mut self) {
        self.projectiles.clear();
        self.marked.clear();
        self.drones.clear();
        for mech in &mut self.mechs {
            mech.weapons.iter_mut().for_each(|mount| (mount.windup, mount.left) = (0, 0));
            (mech.beam, mech.line, mech.stagger_ticks) = (None, None, 0);
            (mech.charging, mech.charge, mech.burn_ticks, mech.burst_ticks) = (false, Fp::ZERO, 0, 0);
            (mech.quick_ticks, mech.quick_windup, mech.dash_ticks) = (0, 0, 0);
            mech.grab = crate::Grab::default();
            mech.commit = crate::Commit::default();
            mech.blade.end_strike();
            (mech.blade.heat, mech.blade.reels, mech.blade.still, mech.blade.wait) = (Fp::ZERO, 0, 0, 0);
        }
    }

    /// How much the air burns by now.
    fn heat_up(&mut self, plunge: &mut Plunge) {
        /// How much of the way time alone goes, and in how many seconds.
        const BY_ITSELF: (Fp, u32) = (Fp::lit("0.7"), 80 * 60);
        /// In one tick, at the most.
        const FASTEST: Fp = Fp::lit("0.003");
        let armor = self.mechs[1].armor / self.rig(1).body.armor_max;
        let goes = |from: Fp, to: Fp, most: Fp, least: Fp| {
            let lost = ((most - armor) / (most - least)).clamp(Fp::ZERO, Fp::ONE);
            from + mul(to - from, lost.max(mul(BY_ITSELF.0, share(plunge.ticks, BY_ITSELF.1))))
        };
        let want = match plunge.act {
            Act::Opens => HEAT[0],
            Act::Guns => goes(HEAT[0], HEAT[1], Fp::ONE, Fp::lit("0.5")),
            Act::Turns => HEAT[1] + mul(HEAT[2] - HEAT[1], share(plunge.ticks, GUNS_GO)),
            Act::Blades => goes(HEAT[2], HEAT[3], Fp::lit("0.5"), Fp::lit("0.08")),
            Act::Pass => Fp::ONE,
            Act::Falls => Fp::ONE - ease(share(plunge.ticks.saturating_sub(90), COOLS)),
            Act::Order | Act::Done => Fp::ZERO,
        };
        plunge.heat = if plunge.act >= Act::Falls { want } else { want.clamp(plunge.heat, plunge.heat + FASTEST) };
        plunge.room = ROOM.0 - mul(ROOM.0 - ROOM.1, plunge.heat);
    }

    /// The fire presses whoever gets out into it back in, and burns them.
    fn hem_in(&mut self, room: Fp) {
        let (push, burn) = (self.tuning.plunge_push, self.tuning.plunge_burn);
        for index in 0..self.mechs.len() {
            let mech = &mut self.mechs[index];
            let off = mech.middle() - MIDDLE;
            let out = off.length() - room;
            if !mech.alive() || out <= 0 {
                continue;
            }
            let deep = (out / SKIN).min(Fp::ONE);
            mech.velocity = mech.velocity - off.normalized().scaled(per_tick(mul(push, deep)));
            if deep == Fp::ONE && self.tick.is_multiple_of(BITE) {
                let damage = per_tick(burn * BITE as i32);
                self.tell(index, EventKind::Burned { damage });
                self.scorch(index, damage);
            }
        }
    }

    /// With blades both have to be level with each other, and nobody should have to see to that by hand. Whoever doesn't
    /// climb or sink on purpose drifts to the height of the other one while they are close.
    fn level_out(&mut self, inputs: &[Input]) {
        const NEAR: Fp = fp_int(190);
        const FASTEST: Fp = fp_int(42);
        for (index, input) in inputs.iter().enumerate().take(2) {
            let gap = self.mechs[1 - index].position - self.mechs[index].position;
            let mech = &mut self.mechs[index];
            let steers = input.buttons.has(Buttons::JUMP) || input.buttons.has(Buttons::HOVER);
            if steers || !mech.alive() || mech.blade.strike.is_some() || gap.flat().length() > NEAR {
                continue;
            }
            mech.position.y += per_tick((gap.y * 2).clamp(-FASTEST, FASTEST));
        }
    }

    /// Whoever is left falls on by themselves.
    fn coast(&mut self, plunge: &Plunge) {
        if plunge.choice == Some(Choice::PowerDown) && self.mechs[0].blade.stance == Stance::Drawn {
            self.stow_blade(0, self.tuning.blade_stow, false);
        }
        let away = plunge.choice == Some(Choice::FlyOn);
        let mech = &mut self.mechs[0];
        if away {
            // Off and up, as fast as it goes.
            let ahead = crate::mech::forward(mech.aim_yaw);
            let want = Vec3Fp::up(fp_int(120)).with_flat(ahead.scaled(fp_int(330)));
            mech.velocity = crate::space::toward(mech.velocity, want, per_tick(fp_int(210)));
            (mech.burn_ticks, mech.charge) = (30, Fp::ONE);
            (mech.burn_yaw, mech.burn_pitch) = (mech.aim_yaw, angle_of(fp_int(330), fp_int(120)) as i16);
        } else {
            mech.velocity = crate::space::toward(mech.velocity, Vec3Fp::ZERO, per_tick(fp_int(40)));
        }
    }

    /// They come at each other with their blades raised.
    fn raise_the_blades(&mut self, plunge: &Plunge) {
        for (index, raised) in [plunge.struck, plunge.ticks > PARTS + RUSHES / 3].into_iter().enumerate() {
            let blade = &mut self.mechs[index].blade;
            if raised && blade.strike.is_none() {
                blade.strike = Some(Strike::Lunge);
                blade.target = Some(1 - index as u8);
                self.tell(index, EventKind::BladeRaised { strike: Strike::Lunge });
            }
            // It stays up there until they meet.
            self.mechs[index].blade.windup = 30;
        }
    }

    /// They meet, and one of them strikes first.
    fn come_together(&mut self) {
        let Some(&Plunge { struck, line, .. }) = self.plunge() else { return };
        let both = [0, 1].map(|who| self.mechs[who].middle());
        let at = between(both[0], both[1], Fp::lit("0.5"));
        self.mechs.iter_mut().for_each(|mech| {
            mech.blade.end_strike();
            mech.blade.windup = 0;
        });
        if struck {
            self.tell(0, EventKind::BladeSwung { strike: Strike::Lunge });
            self.sear(1, 0, Weapon::Blade, at, fp_int(10_000), Fp::ZERO, line.flat().scaled(fp_int(-60)));
            return;
        }
        self.tell(1, EventKind::BladeSwung { strike: Strike::Lunge });
        self.sear(0, 1, Weapon::Blade, at, self.tuning.pass_costs, Fp::ZERO, Vec2Fp::ZERO);
        // Past each other, on to where each was going, and round for another go.
        let from = [0, 1].map(|who| self.mechs[who].position);
        if let Some(plunge) = self.mission.as_mut().and_then(|mission| mission.plunge.as_mut()) {
            plunge.missed += 1;
            plunge.begin(Act::Pass, from);
            plunge.line = -line;
        }
    }

    /// What a hit on this mech comes to in the fall, and how much armor it can't cost it yet.
    pub(crate) fn in_the_plunge(&self, victim: usize, by: usize, damage: Fp) -> Option<(Fp, Fp)> {
        let plunge = self.plunge()?;
        let (tuning, armor) = (&self.tuning, self.mechs[victim].armor);
        let whole = self.rigs[victim].body.armor_max;
        if victim == 0 {
            return Some(match plunge.act {
                Act::Guns => (mul(damage, tuning.plunge_player / 100), Fp::ZERO),
                Act::Blades => {
                    let share = if tuning.parries() { tuning.plunge_parries } else { tuning.plunge_blades };
                    (mul(damage, share / 100), Fp::ZERO)
                }
                // It hurts, but it isn't the end.
                Act::Pass => (damage, (whole / 10).min(armor)),
                _ => (Fp::ZERO, Fp::ZERO),
            });
        }
        let share = match plunge.act {
            Act::Guns if self.stands_open(victim) => tuning.plunge_open,
            // Slowly at first. Whoever only has one slow gun, or can't get it to bear in time, isn't stuck here for that.
            Act::Guns => {
                let softened = share(plunge.ticks, u32::from(ticks(tuning.plunge_softens)));
                tuning.plunge_shut + mul(tuning.plunge_open - tuning.plunge_shut, mul(softened, softened))
            }
            Act::Blades if tuning.parries() => tuning.plunge_parried,
            Act::Blades => tuning.plunge_rival,
            Act::Pass => fp_int(100),
            _ => return Some((Fp::ZERO, Fp::ZERO)),
        };
        let kept = match self.mission.as_ref()?.goal()?.objective {
            Objective::Beat(left) => left,
            _ => 0,
        };
        // It takes the other one to bring it that low: no fire does it.
        let kept = Fp::from_num(kept) + if by == victim { Fp::ONE } else { Fp::ZERO };
        Some((mul(damage, share / 100), mul(whole, kept / 100).min(armor)))
    }

    /// Whether the rival has its needles out and stands there for them, which is the time to go for it.
    pub fn stands_open(&self, mech: usize) -> bool {
        let opens = self.mechs[mech].bristling(&self.rig(mech)).is_some_and(|bristling| bristling.all);
        opens
            || self.projectiles.iter().any(|shot| {
                usize::from(shot.owner) == mech
                    && shot.mount == Slot::RightHand.mount() as u8
                    && matches!(self.quill(shot), Some(Quill::Opens(_) | Quill::Hangs(_)))
            })
    }

    /// Whether the rival answers with its own blade by now, though it still has its guns.
    pub(crate) fn draws_in_the_fall(&self) -> bool {
        self.plunge().is_some_and(|plunge| plunge.gone > 0)
    }

    /// Keeps a bot to the room that the fire leaves, and the rival at its distance while it has its guns. `input` is what
    /// it wanted to do.
    pub(crate) fn keeps_in_the_fall(&self, me: usize, target: usize, input: Input) -> Input {
        /// How far off the rival holds court, and how near to that is near enough.
        const COURT: Fp = fp_int(135);
        const THERE: Fp = fp_int(16);
        const AHEAD: Fp = fp_int(60);
        let Some(plunge) = self.plunge() else { return input };
        let mech = &self.mechs[me];
        if mech.burn_ticks > 0 || mech.blade.strike.is_some() || mech.stagger_ticks > 0 {
            return input;
        }
        let (from, foe) = (mech.middle(), self.unit(target).middle());
        let off = MIDDLE - from;
        if off.length() > plunge.room - fp_int(24) {
            return steer(input, off.normalized());
        }
        let blades = plunge.is_bare();
        if blades {
            // Level with the other one, from further off than either drifts there by itself.
            let up = foe.y - from.y;
            let want = push(input, &self.tuning) + Vec3Fp::up((up / 30).clamp(Fp::NEG_ONE, Fp::ONE));
            let steers = up.abs() > 12 && mech.dash_ticks == 0;
            return if steers { steer(input, want) } else { input };
        }
        let dodges = input.buttons.has(Buttons::QUICK_BOOST) || mech.dashing() || mech.charging;
        if me == 0 || dodges || self.stands_open(me) || input.buttons.has(Buttons::AFTERBURNER) || mech.blade.lit() {
            return input;
        }
        // Between them and the middle, or on whatever side it is already.
        let inward = MIDDLE - foe;
        let inward = if inward.length() > 70 { inward } else { from - foe };
        let to = foe + inward.normalized().scaled(COURT) - from;
        if to.length() < THERE {
            return Input { move_forward: 0, move_right: 0, buttons: input.buttons.without(Buttons::JUMP), ..input };
        }
        let way = self.arena.feel_ahead(&self.props, from, from + to.normalized().scaled(AHEAD), AHEAD, me);
        steer(input, way)
    }

    /// What somebody who plays does in the moments that ask for something.
    pub(crate) fn answers_the_fall(&self, sharp: bool) -> Option<Input> {
        let plunge = self.plunge().filter(|plunge| plunge.leads())?;
        let press = match plunge.act {
            Act::Pass if sharp && plunge.is_the_moment(&self.tuning) => Buttons::RIGHT_HAND,
            // It hears it out first.
            Act::Order if plunge.ticks > 270 => Buttons::BLADE,
            _ => Buttons::default(),
        };
        Some(Input { buttons: press, ..Input::default() })
    }

    /// Whether the player did what the last order says, so that even their blade goes out.
    pub(crate) fn is_powered_down(&self) -> bool {
        self.plunge().is_some_and(|plunge| plunge.choice == Some(Choice::PowerDown))
    }

    /// Whether the last order has its answer.
    pub(crate) fn has_answered(&self) -> bool {
        self.plunge().is_some_and(|plunge| plunge.choice.is_some())
    }

    /// What the player did about the last order, once it is all over, and for how many ticks it has been.
    pub fn answered(&self) -> Option<(Choice, u32)> {
        let mission = self.mission.as_ref().filter(|mission| mission.outcome == Some(Outcome::Won))?;
        Some((mission.plunge.as_ref()?.choice?, self.tick - mission.ended))
    }
}

/// Room for the two to go past each other.
const _: () = assert!(SHOULDER.to_bits() > Size::MECH.radius.to_bits());

impl Vec3Fp {
    fn clamped(self, most: Fp) -> Self {
        if self.length() > most { self.normalized().scaled(most) } else { self }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Input, Loadout, MissionKind, Tuning};

    #[test]
    fn the_heat_softens_a_shell_that_nobody_opens() {
        let mech = Loadout::default();
        let mut world = World::for_mission(MissionKind::LastLight, Tuning::default(), mech, mech);
        world.step(&[Input::default(); 2]);
        let mut costs = |seconds: u32| {
            let plunge = world.mission.as_mut().and_then(|mission| mission.plunge.as_mut()).unwrap();
            (plunge.act, plunge.ticks) = (Act::Guns, seconds * 60);
            world.in_the_plunge(1, 0, fp_int(100)).unwrap().0
        };
        let [first, soon, late, last] = [0, 20, 50, 200].map(&mut costs);
        assert!(first < 19 && soon - first < 6, "{first} {soon}: it is best to wait for an opening");
        assert!(late > first * 2 && last > late && last <= 75, "{late} {last}: but not for ever");
    }

    #[test]
    fn whoever_is_far_out_can_skip_to_the_blades() {
        let mech = Loadout::default();
        let mut world = World::for_mission(MissionKind::LastLight, Tuning::default(), mech, mech);
        world.step(&[Input::default(); 2]);
        let far = MIDDLE + Vec3Fp::ints(700, 700, 700);
        let plunge = world.mission.as_mut().and_then(|mission| mission.plunge.as_mut()).unwrap();
        (plunge.act, plunge.ticks, plunge.from) = (Act::Turns, GUNS_GO - 1, [far; 2]);
        world.mechs.iter_mut().for_each(|mech| mech.position = far);
        world.step(&[Input::default(); 2]);
        assert!((world.mechs[0].position - MIDDLE).length() < 80, "{:?}", world.mechs[0].position);
        assert!(world.mechs[0].velocity.length() <= 401, "{:?}", world.mechs[0].velocity);
    }
}
