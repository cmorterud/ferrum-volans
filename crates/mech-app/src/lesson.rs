//! The first flight: a short run on a practice range that hands out the moves one at a time. Each is learned by doing
//! it, with one line on the screen and the keys as the player has them. Whatever is known already can be skipped, and
//! nothing here can be lost.
//!
//! What counts as done is read off the fight. The only things that this changes about it are when the target comes, and
//! that the nerve stays empty until there is something to do with it.

use crate::arms;
use crate::bindings::{Act, Bindings};
use crate::camera::ChaseCamera;
use crate::combat::Quads;
use crate::controls::Controls;
use crate::letters::{BONE, DARK, FAINT, Letters, ORANGE};
use crate::menu::Menu;
use crate::mission::{EDGE, distance, on_edge};
use crate::pads::Names;
use crate::sim::{PLAYER, Shown, Sim, vec3};
use bevy::prelude::*;
use bevy::ui::UiTransform;
use mech_sim::{
    Bot, Buttons, EventKind, Fp, Input, Level, Mount, Slot, Strike, TICKS_PER_SECOND, Target, Vec3Fp, Weapon, World as SimWorld,
    fp_int,
};
use mech_sound::Sound;
use std::f32::consts::{PI, TAU};

const RIVAL: usize = 1;
/// Ticks that somebody has to land in at the beginning.
const LANDS: u32 = 300;
/// Ticks from the end of a move to the next one, and from the end of the last to the page that says so.
const RESTS: u32 = 75;
const ENDS: u32 = 170;
/// In the order that they are shown in. Nothing is asked about a place with nothing in it.
const GUNS: [Slot; 3] = [Slot::RightHand, Slot::LeftHand, Slot::Shoulders];
/// How many things a move is made of at the most.
const MOST: usize = 5;
/// How far off the first light is, the one to launch at, and where the target comes down.
const NEAR: Fp = fp_int(170);
const FAR: Fp = fp_int(460);
const COMES: Fp = fp_int(120);
/// How many lunges that get through are enough.
const GIVES_UP: u32 = 4;
/// Whoever is nearer than this has no room for a move.
const ROOM: Fp = fp_int(70);
/// Metres from the ground to the middle of a light, and from there to its ring.
const HIGH: f32 = 26.0;
const WIDE: f32 = 22.0;
/// How near to a light is through it, in metres.
const THROUGH: f32 = 30.0;
/// Ticks that a dash and a climb have to be held for, and how full a launch has to be.
const HELD: u16 = 36;
const CLIMBS: u16 = 54;
const FULL: f32 = 0.9;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Move {
    Skate,
    Dash,
    Climb,
    Launch,
    Fire,
    Blade,
    Commit,
    Finish,
}

impl Move {
    pub const ALL: [Self; 8] =
        [Self::Skate, Self::Dash, Self::Climb, Self::Launch, Self::Fire, Self::Blade, Self::Commit, Self::Finish];

    fn name(self) -> &'static str {
        match self {
            Self::Skate => "Move",
            Self::Dash => "Dash",
            Self::Climb => "Climb",
            Self::Launch => "Afterburner",
            Self::Fire => "Lock and fire",
            Self::Blade => "Firebrand",
            Self::Commit => "Commit",
            Self::Finish => "Finish it",
        }
    }

    /// One line to go with it.
    fn says(self) -> &'static str {
        match self {
            Self::Skate => "Fly to the light.",
            Self::Dash => "It goes the way you push. To the side gets you out of a shot's way.",
            Self::Climb => "Up works the same way.",
            Self::Launch => "Look at the light, and go.",
            Self::Fire => "Your guns follow what is locked.",
            Self::Blade => "You are faster with it, and easier to hurt.",
            Self::Commit => "Near misses fill the arc on the right. Full, it buys you this.",
            Self::Finish => "Any way you like. It dodges now.",
        }
    }
}

/// What an ask is done with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum By {
    Key(Act),
    /// The four keys or the stick that move.
    Moves,
    /// What turns the view.
    Look,
    Both,
    /// Whichever of the three the mech has something for.
    Weapons([bool; 3]),
    Nothing,
}

/// One thing to do: what with, and what it is.
#[derive(Clone, Debug, PartialEq)]
struct Ask {
    with: By,
    does: String,
}

fn ask(with: By, does: impl Into<String>) -> Ask {
    Ask { with, does: does.into() }
}

/// How far somebody is with it.
#[derive(Clone, Debug)]
pub struct Lesson {
    at: usize,
    /// Ticks since this move began, and since it was done.
    ticks: u32,
    rests: u32,
    done: [bool; MOST],
    /// The light to fly to, and where it was seen from first.
    light: Option<(Vec3Fp, Vec3Fp)>,
    /// Metres flown so far, and ticks that the player has been going up for.
    flown: f32,
    climbs: u16,
    /// What went wrong.
    hint: Option<&'static str>,
    weapons: [Mount; 3],
    /// The last way that the blade was swung.
    strike: Option<Strike>,
    poised: bool,
    /// How many of the target's lunges have got through, for whoever learns to parry them.
    missed: u32,
    blocked: bool,
    spars: Spars,
    pupil: Pupil,
}

impl Lesson {
    pub fn new() -> Self {
        Self {
            at: 0,
            ticks: 0,
            rests: 0,
            done: default(),
            light: None,
            flown: 0.0,
            climbs: 0,
            hint: None,
            weapons: default(),
            strike: None,
            poised: false,
            missed: 0,
            blocked: false,
            spars: Spars::default(),
            pupil: Pupil::default(),
        }
    }

    /// The move that is being learned, if there is one left.
    pub fn now(&self) -> Option<Move> {
        Move::ALL.get(self.at).copied()
    }

    /// Whether all of it is, and the end of it has been seen.
    pub fn is_over(&self) -> bool {
        self.now().is_none() && self.ticks > ENDS
    }

    /// On to the next move, whatever has been done of this one.
    pub fn skip(&mut self) {
        // Nobody needs to look at the end of what didn't happen.
        let ticks = if self.at + 1 >= Move::ALL.len() { ENDS } else { 0 };
        *self = Self { at: (self.at + 1).min(Move::ALL.len()), ticks, ..self.goes_on() };
    }

    /// A new one with whoever plays both sides of it.
    fn goes_on(&mut self) -> Self {
        Self { pupil: std::mem::take(&mut self.pupil), spars: std::mem::take(&mut self.spars), ..Self::new() }
    }

    /// What there is to do, in order.
    fn asks(&self, world: &SimWorld) -> Vec<Ask> {
        use By::{Both, Key, Look, Moves, Nothing, Weapons};
        match self.now() {
            Some(Move::Skate) => vec![ask(Moves, "move"), ask(Look, "look where you want to go")],
            Some(Move::Dash) => {
                vec![ask(Key(Act::Dash), "tap it: a burst"), ask(Key(Act::Dash), "hold it: keep burning")]
            }
            Some(Move::Climb) => vec![ask(Key(Act::Jump), "tap it: burst up"), ask(Key(Act::Jump), "hold it: climb")],
            Some(Move::Launch) => {
                vec![ask(Key(Act::Afterburner), "hold it until the bar is full"), ask(Key(Act::Afterburner), "let go")]
            }
            Some(Move::Fire) => {
                let gun = |slot: Slot| {
                    let act = match slot {
                        Slot::RightHand => Act::RightHand,
                        Slot::LeftHand => Act::LeftHand,
                        _ => Act::Shoulders,
                    };
                    ask(Key(act), arms::label(world.mechs[PLAYER].loadout.weapon(slot)).1)
                };
                let lock = ask(Look, "keep the target in the middle until it is locked");
                std::iter::once(lock).chain(guns(world).map(gun)).collect()
            }
            Some(Move::Blade) => vec![
                ask(Key(Act::Blade), "draw it"),
                ask(Key(Act::RightHand), "lunge at the target"),
                ask(
                    Key(Act::LeftHand),
                    if world.tuning.parries() { "its turn: parry as it comes at you" } else { "sweep all round you" },
                ),
                ask(Key(Act::Blade), "put it away: your guns are back"),
            ],
            Some(Move::Commit) => vec![
                ask(Key(Act::Reprisal), "hold it until time slows, then let go"),
                ask(Both, "pick where the dash goes"),
                ask(Weapons(GUNS.map(|slot| guns(world).any(|gun| gun == slot))), "pick the weapon, and you are off"),
            ],
            Some(Move::Finish) => vec![ask(Nothing, "destroy the target")],
            None => Vec::new(),
        }
    }

    /// After each tick: sees what the player did in it, and goes on when that was all.
    pub fn follow(&mut self, world: &mut SimWorld) {
        self.ticks += 1;
        let Some(doing) = self.now() else { return };
        if doing < Move::Fire {
            world.send_target_away();
        } else if world.events.iter().any(|event| (event.mech, event.kind) == (RIVAL, EventKind::Respawned)) {
            // Not where a duel would have it start again, which can be far off.
            Self::send_for_target(world);
        }
        if doing < Move::Commit {
            world.mechs[PLAYER].nerve.charge = Fp::ZERO;
        }
        if self.ticks == 1 {
            // Whoever comes in flying lands first, or the way in would take them to the light.
            if doing == Move::Skate && !world.mechs[PLAYER].grounded && world.tick < LANDS {
                self.ticks = 0;
                return;
            }
            self.begin(doing, world);
        }
        self.see(doing, world);
        self.weapons = world.mechs[PLAYER].weapons;
        self.poised = world.mechs[PLAYER].commit.poised;

        let all = self.asks(world).len();
        if !self.done[..all].iter().all(|done| *done) {
            return;
        }
        // Let whoever has just launched or set off fly.
        let mech = &world.mechs[PLAYER];
        if mech.burn_ticks == 0 && !mech.commit.under_way() {
            self.rests += 1;
        }
        if self.rests > RESTS || doing == Move::Finish {
            *self = Self { at: self.at + 1, ..self.goes_on() };
        }
    }

    fn begin(&mut self, doing: Move, world: &mut SimWorld) {
        match doing {
            Move::Skate | Move::Launch => {
                let from = world.mechs[PLAYER].position;
                self.light = world.open_place(if doing == Move::Skate { NEAR } else { FAR }).map(|at| (at, from));
            }
            Move::Dash | Move::Climb => {}
            Move::Fire | Move::Blade | Move::Commit | Move::Finish => {
                // There is nothing to fly to in front of somebody who has just cut at it.
                let close = doing == Move::Commit && world.nearest_foe(PLAYER).is_some_and(|far| far < ROOM);
                if doing == Move::Fire || world.target_is_away() || close {
                    Self::send_for_target(world);
                }
                // Its lunges are seen coming from far off, and it dodges as anybody does.
                world.set_level(RIVAL, if doing == Move::Finish { Level::Normal } else { Level::Easy });
                if doing == Move::Finish {
                    world.practice = Some(Target::Moves);
                    world.mechs[RIVAL].armor = world.tuning_of(RIVAL).armor_max;
                }
            }
        }
    }

    fn send_for_target(world: &mut SimWorld) {
        let at = world.open_place(COMES).unwrap_or(world.arena.spawns[RIVAL].0);
        world.bring_target(at);
    }

    /// What of this move was done in this tick.
    fn see(&mut self, doing: Move, world: &SimWorld) {
        let mech = &world.mechs[PLAYER];
        let own = || world.events.iter().filter(|event| event.mech == PLAYER).map(|event| event.kind);
        let any = |is: &dyn Fn(EventKind) -> bool| own().any(is);
        let through = |at: Vec3Fp| {
            let gap = vec3(mech.middle()) - vec3(at);
            gap.xz().length() < THROUGH && gap.y < HIGH + WIDE + 12.0
        };
        if self.light.is_some_and(|(at, _)| through(at)) {
            self.light = None;
            self.done[1] |= doing == Move::Skate;
        }
        let done = &mut self.done;
        match doing {
            Move::Skate => {
                self.flown += mech.velocity.flat().length().to_num::<f32>() / TICKS_PER_SECOND as f32;
                done[0] |= self.flown > 45.0;
                // Whoever flies about has found out how to.
                done[1] |= self.flown > 700.0 || self.light.is_none();
            }
            Move::Dash => {
                done[0] |= any(&|kind| matches!(kind, EventKind::QuickBoost { .. }));
                done[1] |= mech.dash_ticks >= HELD;
            }
            Move::Climb => {
                self.climbs = if mech.climbing { self.climbs + 1 } else { 0 };
                done[0] |= any(&|kind| kind == EventKind::Vaulted);
                done[1] |= self.climbs >= CLIMBS;
            }
            Move::Launch if done[1] => {}
            Move::Launch => {
                let launched = own().find_map(|kind| match kind {
                    EventKind::Afterburner { charge } => Some(charge.to_num::<f32>()),
                    _ => None,
                });
                // A dash breaks it off again.
                done[0] = mech.charging && mech.charge == Fp::ONE;
                match launched {
                    Some(charge) if charge >= FULL => (*done, self.hint) = ([true; MOST], None),
                    Some(_) => self.hint = Some("Too soon. Hold it until the bar is full."),
                    None => {}
                }
            }
            Move::Fire => {
                done[0] |= mech.locked;
                self.hint = mech.blade.open().then_some("Put the firebrand away first.");
                for (index, slot) in guns(world).enumerate() {
                    let (was, is) = (self.weapons[slot.mount()], mech.weapons[slot.mount()]);
                    let goes = is.wait > was.wait || is.left > was.left || is.windup > was.windup;
                    done[index + 1] |= mech.locked && goes;
                }
            }
            Move::Blade => {
                let (drawn, struck) = (mech.blade.lit(), done[1] && done[2]);
                // It can go out before that.
                done[0] = struck || drawn;
                let cuts = |kind| matches!(kind, EventKind::Hit { by: PLAYER, weapon: Weapon::Blade, .. });
                // By the time that it cuts, the strike may be over.
                self.strike = own().fold(self.strike, |last, kind| match kind {
                    EventKind::BladeSwung { strike } => Some(strike),
                    _ => last,
                });
                done[1] |= self.strike == Some(Strike::Lunge) && world.events.iter().any(|event| cuts(event.kind));
                let second = |kind| matches!(kind, EventKind::ParryRaised | EventKind::BladeSwung { strike: Strike::Sweep });
                if !world.tuning.parries() {
                    done[2] |= any(&second);
                } else if done[1] {
                    done[2] |= any(&|kind| matches!(kind, EventKind::Parried { .. }));
                    self.missed +=
                        u32::from(any(&|kind| matches!(kind, EventKind::Hit { by: RIVAL, weapon: Weapon::Blade, .. })));
                    // Whoever can't get it to work has at least found the button.
                    done[2] |= self.missed >= GIVES_UP && any(&second);
                    self.blocked |= any(&|kind| matches!(kind, EventKind::Blocked { .. }));
                }
                done[3] |= struck && !drawn;
                let far = world.nearest_foe(PLAYER).is_some_and(|far| far > world.tuning_of(PLAYER).lunge_reach);
                self.hint = if !done[0] && !mech.blade.open() && !mech.blade_ready(&world.tuning_of(PLAYER)) {
                    Some("It got too hot. Give it a moment.")
                } else if drawn && !done[1] && far {
                    Some("Get closer first.")
                } else if done[1] && !done[2] && world.tuning.parries() {
                    Some(if self.blocked {
                        "Held, it only blocks. Tap it as the blade comes."
                    } else if self.missed > 0 {
                        "Tap it when PARRY lights up."
                    } else {
                        "It has a blade too. Wait for its lunge."
                    })
                } else {
                    None
                };
            }
            Move::Commit => {
                if any(&|kind| matches!(kind, EventKind::Committed { .. })) {
                    (*done, self.hint) = ([true; MOST], None);
                } else if !done[2] {
                    if self.poised && !mech.commit.poised {
                        self.hint = Some("Called off. Hold it again.");
                    } else if mech.commit.poised {
                        self.hint = Some("Take your time.");
                    }
                    done[0] = mech.commit.poised;
                }
            }
            Move::Finish => {
                let ends = |kind| matches!(kind, EventKind::Destroyed { by: PLAYER });
                done[0] |= world.events.iter().any(|event| event.mech == RIVAL && ends(event.kind));
            }
        }
    }

    /// Whether this ask is what to do now. Some don't have to wait for the one before.
    fn is_due(&self, index: usize, poised: bool) -> bool {
        let first = self.done.iter().position(|done| !done).unwrap_or(MOST);
        match self.now() {
            Some(Move::Fire) => !self.done[index] && (index == first || self.done[0]),
            // Time hardly goes on, and what the player does next isn't noticed until it does.
            Some(Move::Commit) => !self.done[index] && (index > 0) == poised,
            _ => index == first,
        }
    }

    /// Whether it is time to parry: nobody learns when to without a blade that comes at them.
    fn is_sparring(&self, world: &SimWorld) -> bool {
        self.now() == Some(Move::Blade) && world.tuning.parries() && self.done[0] && self.done[1] && !self.done[2]
    }

    /// What it has come to already: the guns, the blade, and what near misses are good for. Before that nothing on the screen speaks
    /// of them.
    pub fn has_guns(&self) -> bool {
        self.has(Move::Fire)
    }

    pub fn has_blade(&self) -> bool {
        self.has(Move::Blade)
    }

    pub fn has_nerve(&self) -> bool {
        self.has(Move::Commit)
    }

    fn has(&self, what: Move) -> bool {
        self.now().is_none_or(|now| now >= what)
    }

    /// What the target does by itself, in place of standing or flying about: it draws its blade and lunges at the player, for as
    /// long as they learn to parry that.
    pub fn target(&mut self, world: &SimWorld) -> Option<Input> {
        if self.now() != Some(Move::Blade) {
            return None;
        }
        let on = self.is_sparring(world);
        Some(self.spars.think(world, on))
    }

    /// What somebody who does as they are told does now, for a run that plays by itself.
    pub fn pupil(&mut self, world: &SimWorld) -> Input {
        let mut pupil = std::mem::take(&mut self.pupil);
        let input = pupil.think(self, world);
        self.pupil = pupil;
        input
    }
}

/// The target while it has a blade of its own: it comes near, lunges, and leaves time to think about it.
#[derive(Clone, Debug, Default)]
struct Spars {
    /// Ticks that it has been in reach with nothing between it and its next lunge.
    waits: u16,
}

impl Spars {
    /// How near it comes, and the ticks from one lunge to the next. The first comes sooner than that.
    const NEAR: Fp = fp_int(78);
    const RESTS: u16 = 130;
    const FIRST: u16 = 50;

    fn think(&mut self, world: &SimWorld, on: bool) -> Input {
        let (mech, player) = (&world.mechs[RIVAL], &world.mechs[PLAYER]);
        let way = vec3(player.middle()) - vec3(mech.middle());
        let mut input = look_toward(mech.aim_yaw, mech.aim_pitch, Some(way));
        // Out of a press there has to be a tick without one.
        let pulse = world.tick.is_multiple_of(20);
        if mech.blade.open() != on {
            self.waits = Self::RESTS - Self::FIRST;
            input.buttons = if pulse { Buttons::BLADE } else { Buttons::default() };
            return input;
        }
        if !on || !mech.blade.lit() || mech.stagger_ticks > 0 {
            return input;
        }
        let near = world.nearest_foe(RIVAL).is_some_and(|far| far <= Self::NEAR);
        input.move_forward = if near || mech.blade.strike.is_some() { 0 } else { 110 };
        // Only at somebody who has something to parry it with.
        if !near || !world.can_parry(PLAYER) {
            return input;
        }
        self.waits += 1;
        if self.waits > Self::RESTS {
            self.waits = 0;
            input.buttons = Buttons::RIGHT_HAND;
        }
        input
    }
}

/// Somebody who does as they are told, so that a run that plays by itself gets through all of it.
#[derive(Clone, Debug, Default)]
struct Pupil {
    /// Plays the last part, which is a fight.
    bot: Option<Bot>,
}

impl Pupil {
    fn think(&mut self, lesson: &Lesson, world: &SimWorld) -> Input {
        /// Ticks that it takes to read what there is to do.
        const READS: u32 = 70;
        let mech = &world.mechs[PLAYER];
        let target = world.mechs[RIVAL].alive().then(|| vec3(world.mechs[RIVAL].middle()));
        let there = lesson.light.map(|(at, _)| vec3(at) + Vec3::Y * 12.0).or(target);
        let mut input = look_toward(mech.aim_yaw, mech.aim_pitch, there.map(|at| at - vec3(mech.middle())));
        let Some(doing) = lesson.now().filter(|_| lesson.ticks > READS) else { return input };
        let ticks = lesson.ticks - READS;
        let done = &lesson.done;
        // Presses a button for `long` ticks out of every so many.
        let pulse = |every: u32, long: u32| ticks % every < long;
        let press = |on: bool, button: Buttons| if on { button } else { Buttons::default() };
        let far = there.map_or(f32::MAX, |at| at.distance(vec3(mech.middle())));
        match doing {
            Move::Skate => input.move_forward = 127,
            Move::Dash => {
                input.move_right = if ticks % 360 < 180 { 127 } else { -127 };
                input.buttons = press(if done[0] { pulse(180, 60) } else { pulse(90, 3) }, Buttons::QUICK_BOOST);
            }
            Move::Climb => {
                input.move_forward = 60;
                input.buttons = press(if done[0] { pulse(200, 110) } else { pulse(120, 3) }, Buttons::JUMP);
            }
            Move::Launch => {
                let launched = done[1] || mech.burn_ticks > 0;
                input.buttons = press(!launched && mech.charge < Fp::ONE, Buttons::AFTERBURNER);
            }
            Move::Fire => {
                input.move_right = if ticks % 240 < 120 { 90 } else { -90 };
                let gun = guns(world).zip(&done[1..]).find(|(_, done)| !**done).map(|(slot, _)| slot.button());
                input.buttons = press(mech.locked && pulse(150, 120), gun.unwrap_or_default());
            }
            Move::Blade => {
                let struck = done[1] && done[2];
                if mech.blade.open() == struck {
                    input.buttons = press(pulse(40, 3), Buttons::BLADE);
                } else if mech.blade.lit() {
                    input.move_forward = if far > 40.0 { 127 } else { 0 };
                    let (parries, blade) = (world.tuning.parries(), &world.mechs[RIVAL].blade);
                    input.buttons = if !done[1] {
                        press(far < 110.0 && pulse(40, 3), Buttons::RIGHT_HAND)
                    } else if parries {
                        // As it comes, and not as soon as it is seen.
                        press(world.could_parry(PLAYER) && blade.windup < 14, Buttons::SHOULDERS)
                    } else {
                        press(pulse(40, 3), Buttons::SHOULDERS)
                    };
                }
            }
            // What is done with it once time is slow is up to whoever plays the run.
            Move::Commit => {
                input.buttons = match (mech.commit.poised, mech.commit.loose) {
                    (false, _) => press(world.can_commit(PLAYER) && !done[2], Buttons::REPRISAL),
                    (true, false) => Buttons::default(),
                    (true, true) => Buttons::RIGHT_HAND,
                };
            }
            Move::Finish => return self.bot.get_or_insert_with(|| Bot::new(900, mech.aim_yaw)).think(world, PLAYER),
        }
        input
    }
}

/// Turns the view some of the way there, as a hand does.
fn look_toward(yaw: u16, pitch: i16, way: Option<Vec3>) -> Input {
    const MOST: f32 = 0.045;
    let whole = 65_536.0 / TAU;
    let eased = |gap: f32| (gap * 0.12).clamp(-MOST, MOST) * whole;
    let mut input = Input { yaw, pitch, ..default() };
    if let Some(way) = way {
        let gap = ((-way.x).atan2(-way.z) - f32::from(yaw) / whole + PI).rem_euclid(TAU) - PI;
        let rise = way.y.atan2(way.xz().length()) - f32::from(pitch) / whole;
        input.yaw = yaw.wrapping_add_signed(eased(gap) as i16);
        input.pitch = pitch.saturating_add(eased(rise) as i16);
    }
    input
}

/// The light to fly to: a ring that stands across the way there, and a beam over it that shows from afar.
pub fn draw(sim: &Sim, part: f32, view: &Transform, glow: &mut Quads) {
    const LIGHT: Vec3 = Vec3::new(2.4, 1.05, 0.25);
    let Some((at, from)) = sim.lesson().and_then(|lesson| lesson.light) else { return };
    let (foot, from) = (vec3(at), vec3(from));
    let across = (foot - from).with_y(0.0).normalize_or(Vec3::Z).cross(Vec3::Y);
    let clock = (sim.world.tick as f32 + part) / TICKS_PER_SECOND as f32;
    let middle = foot + Vec3::Y * HIGH;
    let far = view.translation.distance(middle);
    let half = |least: f32| least.max(far * 0.0022);
    glow.ring(middle, (across, Vec3::Y), WIDE, half(0.9), LIGHT.extend(1.0));
    glow.ring(middle, (across, Vec3::Y), WIDE, half(0.9) * 4.0, (LIGHT * 0.14).extend(1.0));
    // One that keeps closing in says that it is to be flown through.
    let closes = (clock * 0.8).fract();
    let color = (LIGHT * 0.6 * closes).extend(1.0);
    glow.ring(middle, (across, Vec3::Y), WIDE * (1.9 - 0.9 * closes), half(0.5), color);
    let top = middle + Vec3::Y * WIDE;
    let beam = (LIGHT * 0.32).extend(1.0);
    glow.stripe(top, top + Vec3::Y * 240.0, (half(1.4), half(1.4)), (0.5, 1.0), view, (beam, beam * 0.1));
    glow.ring(foot + Vec3::Y * 0.6, (Vec3::X, Vec3::Z), WIDE * 0.7, half(0.6), (LIGHT * 0.3).extend(1.0));
}

/// The one parent of the words at the side.
#[derive(Component)]
struct Card;

#[derive(Component, Clone, Copy, PartialEq)]
enum Piece {
    Title,
    Says,
    /// The key of one of the asks, and what it does.
    Key(usize),
    Does(usize),
    /// How to get past this move.
    Skip,
}

/// One of the bars at the top, for one of the moves.
#[derive(Component)]
struct Bar(usize);

/// The whole line of an ask, and the frame round its key.
#[derive(Component)]
struct Line(usize);

#[derive(Component)]
struct Cap(usize);

/// Where the light is, or a target that is out of sight.
#[derive(Component)]
struct Mark;

#[derive(Component)]
struct Far;

pub fn plugin(app: &mut App) {
    // Once the letters are there.
    app.add_systems(PostStartup, build).add_systems(Update, (show, mark, ring_out).in_set(crate::Draw::Hud));
}

fn build(mut commands: Commands, letters: Res<Letters>) {
    let shadow = || TextShadow { offset: Vec2::splat(1.5), color: Color::linear_rgba(0.0, 0.0, 0.0, 0.8) };
    let node = Node {
        position_type: PositionType::Absolute,
        left: percent(4),
        top: percent(29),
        width: px(400),
        padding: UiRect::new(px(20), px(20), px(16), px(16)),
        flex_direction: FlexDirection::Column,
        row_gap: px(9),
        ..default()
    };
    let shade = LinearGradient::to_right(vec![
        ColorStop::percent(DARK.with_alpha(0.78), 0.0),
        ColorStop::percent(DARK.with_alpha(0.6), 62.0),
        ColorStop::percent(DARK.with_alpha(0.0), 100.0),
    ]);
    commands.spawn((Card, node, BackgroundGradient::from(shade), Visibility::Hidden)).with_children(|card| {
        card.spawn(Node { column_gap: px(5), ..default() }).with_children(|bars| {
            for at in 0..Move::ALL.len() {
                bars.spawn((Bar(at), Node { width: px(28), height: px(4), ..default() }, BackgroundColor(FAINT)));
            }
        });
        card.spawn((Piece::Title, Text::default(), letters.name(44.0), TextColor(BONE), shadow()));
        card.spawn((Piece::Says, Text::default(), letters.plain(21.0), TextColor(FAINT), shadow()));
        for at in 0..MOST {
            let line = Node { column_gap: px(12), align_items: AlignItems::Center, ..default() };
            card.spawn((Line(at), line)).with_children(|line| {
                let cap = Node {
                    min_width: px(38),
                    padding: UiRect::axes(px(9), px(1)),
                    border: UiRect::all(px(2)),
                    justify_content: JustifyContent::Center,
                    flex_shrink: 0.0,
                    ..default()
                };
                line.spawn((Cap(at), cap, BorderColor::all(BONE), BackgroundColor(Color::NONE))).with_child((
                    Piece::Key(at),
                    Text::default(),
                    letters.strong(21.0),
                    TextLayout::no_wrap(),
                ));
                line.spawn((Piece::Does(at), Text::default(), letters.strong(23.0), shadow()));
            });
        }
        card.spawn((Piece::Skip, Text::default(), letters.plain(17.0), TextColor(FAINT.with_alpha(0.6)), shadow()));
    });
    let place = Node {
        position_type: PositionType::Absolute,
        left: px(-60),
        top: px(-9),
        width: px(120),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(7),
        ..default()
    };
    let diamond = Node { width: px(18), height: px(18), border: UiRect::all(px(3)), ..default() };
    let turned = UiTransform { rotation: Rot2::degrees(45.0), ..default() };
    let diamond = (diamond, turned, BorderColor::all(ORANGE), BackgroundColor(ORANGE.with_alpha(0.25)));
    let far = (Far, Text::default(), letters.strong(19.0), TextColor(BONE), shadow());
    commands.spawn((Mark, place, UiTransform::default(), Visibility::Hidden, children![diamond, far]));
}

/// What a thing is done with, as the player has it.
fn key(with: By, names: Names) -> String {
    match with {
        By::Key(act) => names.key(act).into(),
        By::Moves => names.moves(),
        By::Look if names.on_pad() => "RIGHT STICK".into(),
        By::Look => "MOUSE".into(),
        By::Both if names.on_pad() => "BOTH STICKS".into(),
        By::Both => format!("{} + MOUSE", names.moves()),
        By::Weapons(has) => {
            let all = [Act::RightHand, Act::LeftHand, Act::Shoulders].into_iter().zip(has);
            all.filter(|(_, has)| *has).map(|(act, _)| names.key(act)).collect::<Vec<_>>().join("  ")
        }
        By::Nothing => String::new(),
    }
}

fn show(
    sim: Res<Sim>,
    controls: Res<Controls>,
    bindings: Res<Bindings>,
    mut card: Single<&mut Visibility, With<Card>>,
    mut texts: Query<(&Piece, &mut Text, &mut TextColor)>,
    mut bars: Query<(&Bar, &mut BackgroundColor), Without<Cap>>,
    mut lines: Query<(&Line, &mut Node), Without<Cap>>,
    mut caps: Query<(&Cap, &mut Node, &mut BorderColor, &mut BackgroundColor)>,
) {
    let lesson = sim.lesson();
    let now = lesson.and_then(|lesson| lesson.now().map(|now| (lesson, now)));
    // Whoever has a move to decide on is told by that what the weapons would do.
    card.set_if_neq(if now.is_some() { Visibility::Inherited } else { Visibility::Hidden });
    let Some((lesson, now)) = now else { return };
    let asks = lesson.asks(&sim.world);
    let names = controls.names(&bindings);
    let poised = sim.player().commit.poised;
    // Done, to be done now, or still to come: what is behind the key, its letters, and what it does.
    let look = |at: usize| match (lesson.done[at], lesson.is_due(at, poised)) {
        (true, _) => (ORANGE, DARK, BONE.with_alpha(0.6)),
        (_, true) => (BONE, DARK, BONE),
        _ => (Color::NONE, FAINT.with_alpha(0.55), FAINT.with_alpha(0.5)),
    };
    for (piece, mut text, mut color) in &mut texts {
        let (words, ink) = match *piece {
            Piece::Title => (now.name().to_uppercase(), BONE),
            Piece::Says => (lesson.hint.unwrap_or(now.says()).into(), if lesson.hint.is_some() { ORANGE } else { FAINT }),
            Piece::Key(at) if at < asks.len() => (key(asks[at].with, names), look(at).1),
            Piece::Does(at) if at < asks.len() => (asks[at].does.clone(), look(at).2),
            Piece::Key(_) | Piece::Does(_) => continue,
            Piece::Skip => {
                // Without a key for it, the pause has it.
                let how = match names.label(Act::NextPlace) {
                    Some(key) => format!("{key}  skip this move"),
                    None => format!("{}  pause, and skip", names.pauses().to_uppercase()),
                };
                (how, FAINT.with_alpha(0.6))
            }
        };
        if text.0 != words {
            text.0 = words;
        }
        color.set_if_neq(TextColor(ink));
    }
    for (Bar(at), mut color) in &mut bars {
        let own = match at.cmp(&lesson.at) {
            std::cmp::Ordering::Less => ORANGE,
            std::cmp::Ordering::Equal => BONE,
            std::cmp::Ordering::Greater => FAINT.with_alpha(0.25),
        };
        color.set_if_neq(BackgroundColor(own));
    }
    for (Line(at), mut node) in &mut lines {
        let display = if *at < asks.len() { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
    }
    for (Cap(at), mut node, mut edge, mut fill) in &mut caps {
        let Some(ask) = asks.get(*at) else { continue };
        let display = if ask.with == By::Nothing { Display::None } else { Display::Flex };
        if node.display != display {
            node.display = display;
        }
        let (own, ..) = look(*at);
        fill.set_if_neq(BackgroundColor(own));
        edge.set_if_neq(BorderColor::all(if own == Color::NONE { FAINT.with_alpha(0.4) } else { own }));
    }
}

/// Points to the light, and to a target that is out of sight.
fn mark(
    sim: Res<Sim>,
    shown: Res<Shown>,
    camera: Single<(&Camera, &Transform, &Projection), (With<ChaseCamera>, Without<Mark>)>,
    mark: Single<(&mut UiTransform, &mut Visibility), With<Mark>>,
    mut far: Single<&mut Text, With<Far>>,
) {
    let (mut place, mut visibility) = mark.into_inner();
    let (camera, view, projection) = *camera;
    let lesson = sim.lesson().filter(|lesson| lesson.now().is_some());
    let light = lesson.and_then(|lesson| lesson.light).map(|(at, _)| vec3(at) + Vec3::Y * HIGH);
    let there = lesson.is_some() && sim.world.mechs[RIVAL].alive();
    let goal = light.or_else(|| shown.0.get(RIVAL).filter(|_| there).map(|target| target.position + Vec3::Y * 12.0));
    let (Some(goal), Some(size), Projection::Perspective(lens)) = (goal, camera.logical_viewport_size(), projection) else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    let at = on_edge(view, goal, (lens.fov / 2.0).tan(), size);
    let inside = (size / 2.0 - EDGE - (at - size / 2.0).abs()).min_element() > 0.5;
    // A target in sight has marks of its own.
    visibility.set_if_neq(if inside && light.is_none() { Visibility::Hidden } else { Visibility::Inherited });
    place.translation = Val2::px(at.x, at.y);
    far.set_if_neq(Text(distance(goal.distance(shown.player().position))));
}

/// Something is done, and then all of a move is.
fn ring_out(sim: Res<Sim>, mut menu: ResMut<Menu>, mut before: Local<(usize, usize)>) {
    let Some(lesson) = sim.lesson() else { return };
    let now = (lesson.at, lesson.done.iter().filter(|done| **done).count());
    if now.0 == before.0 && now.1 > before.1 {
        let all = lesson.asks(&sim.world).len();
        let sound = if now.1 >= all { Sound::PowerUp } else { Sound::Pick };
        menu.bypass_change_detection().cues.push(sound);
    }
    *before = now;
}

/// Those of the player's mech.
fn guns(world: &SimWorld) -> impl Iterator<Item = Slot> + use<> {
    let loadout = world.mechs[PLAYER].loadout;
    GUNS.into_iter().filter(move |slot| loadout.weapon(*slot) != Weapon::Bare)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bindings::Key;
    use crate::design::Design;
    use crate::pads::Make;
    use crate::sim::Fight;
    use mech_sim::{Loadout, Place, Strikes};

    fn flight(own: Loadout) -> Sim {
        flight_with(own, Strikes::default())
    }

    fn flight_with(own: Loadout, strikes: Strikes) -> Sim {
        // As whoever plays has it.
        let tuning = mech_sim::Tuning { grab_on: mech_sim::Fp::ONE, ..crate::nerve::tuning(true) }.with_strikes(strikes);
        Sim::new(Place::Colony, Fight::Lesson, tuning, &[own, default()])
    }

    fn now(sim: &Sim) -> Option<Move> {
        sim.lesson().unwrap().now()
    }

    #[test]
    fn every_mech_there_is_gets_through_all_of_it() {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../designs");
        let designs = std::fs::read_dir(folder).unwrap().map(|file| file.unwrap().path());
        let mut designs: Vec<_> = designs.filter(|path| path.extension().is_some_and(|end| end == "toml")).collect();
        designs.sort();
        assert!(designs.len() > 20);
        for path in designs {
            let design = Design::read(&std::fs::read_to_string(&path).unwrap()).unwrap();
            let mut sim = flight(design.loadout);
            sim.fly_in();
            let mut took = [0; Move::ALL.len()];
            while let Some(doing) = now(&sim) {
                took[doing as usize] += 1;
                assert!(took[doing as usize] < 60 * 60, "{}: stuck at {doing:?} {:?}", design.name, sim.lesson().unwrap().done);
                sim.learn();
            }
            let seconds = took.map(|ticks| ticks / 60);
            assert!(seconds[0] > 2 && seconds[2] > 2, "{}: {seconds:?}, it comes to nobody by itself", design.name);
            println!("{}: {seconds:?}, {} s", design.name, seconds.iter().sum::<i32>());
            assert!(!sim.lesson().unwrap().is_over(), "the end of it is to be seen");
            (0..=ENDS).for_each(|_| sim.learn());
            assert!(sim.lesson().unwrap().is_over());
        }
    }

    #[test]
    fn the_target_is_only_there_once_there_is_something_to_do_with_it() {
        let mut sim = flight(default());
        for doing in Move::ALL {
            sim.learn();
            assert_eq!(now(&sim), Some(doing));
            assert_eq!(sim.world.mechs[RIVAL].alive(), doing >= Move::Fire, "{doing:?}");
            (0..70).for_each(|_| sim.learn());
            assert_eq!(sim.player().nerve.charge > 0, doing >= Move::Commit, "{doing:?}");
            assert_eq!(sim.world.practice == Some(Target::Moves), doing == Move::Finish);
            if doing >= Move::Fire {
                // And it comes back to where the player is.
                let own = |sim: &Sim| vec3(sim.world.mechs[RIVAL].position).distance(vec3(sim.player().position));
                assert!(own(&sim) < 260.0, "{doing:?}: {}", own(&sim));
            }
            sim.skip_move();
        }
        sim.learn();
        assert!(sim.lesson().unwrap().is_over(), "nobody waits for the end of what was skipped");
        sim.skip_move();
        assert_eq!(now(&sim), None);
        sim.restart();
        assert_eq!(now(&sim), Some(Move::Skate));
    }

    #[test]
    fn a_charge_that_is_let_go_too_soon_does_not_count_and_says_why() {
        let mut sim = flight(default());
        (0..3).for_each(|_| sim.skip_move());
        (0..90).for_each(|_| sim.learn());
        // The pupil is in the middle of it, and somebody jogs their elbow.
        let mut lesson = sim.lesson().unwrap().clone();
        let mut world = sim.world.clone();
        assert!(world.mechs[PLAYER].charging && world.mechs[PLAYER].charge < Fp::ONE);
        for _ in 0..60 {
            world.step(&[default(), default()]);
            lesson.follow(&mut world);
        }
        assert!(lesson.now() == Some(Move::Launch) && !lesson.done[1]);
        assert!(lesson.hint.is_some_and(|hint| hint.starts_with("Too soon")), "{:?}", lesson.hint);
    }

    #[test]
    fn it_asks_for_the_keys_as_the_player_has_them_and_for_buttons_on_a_gamepad() {
        let mut keys = Bindings::default();
        let dash = |keys: &Bindings| key(By::Key(Act::Dash), Names::Keys(keys));
        assert_eq!(dash(&keys), "SHIFT");
        keys.put(Act::Dash, 0, Key::Board(KeyCode::KeyK));
        assert_eq!(dash(&keys), "K");
        keys.clear(Act::Dash, 0);
        assert_eq!(dash(&keys), "NO KEY");
        assert_eq!(key(By::Weapons([true; 3]), Names::Keys(&keys)), "L-CLICK  R-CLICK  Q");
        assert_eq!(key(By::Weapons([true, true, false]), Names::Keys(&keys)), "L-CLICK  R-CLICK");
        assert_eq!(key(By::Both, Names::Keys(&keys)), "WASD + MOUSE");
        let mut sim = flight(default());
        for _ in Move::ALL {
            for ask in sim.lesson().unwrap().asks(&sim.world) {
                assert_ne!(key(ask.with, Names::Pad(Make::PlayStation)), "NO KEY", "{ask:?} has no button");
                assert!(!ask.does.is_empty());
            }
            sim.skip_move();
        }
        assert_eq!(key(By::Weapons([true; 3]), Names::Pad(Make::PlayStation)), "R2  L1  \u{25a1}");
    }
}
