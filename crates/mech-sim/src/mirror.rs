//! The same fight with the first two mechs in each other's place.
//!
//! The mech of whoever sits at a screen is always the first one there. Of two who play over a network only one can have
//! the first mech in the simulation, which has to be the same for both. So the other one sees it through this, whether the two
//! are against each other in a duel or on the same side of a battle.

use crate::blade::Blade;
use crate::burst::Burst;
use crate::collapse::Falling;
use crate::grab::Hold;
use crate::rip::Rip;
use crate::topple::Toppling;
use crate::world::{Event, EventKind, World};

/// Who that is once the first two have changed places.
fn other(unit: usize) -> usize {
    if unit < 2 { 1 - unit } else { unit }
}

pub(crate) fn turn(unit: &mut u8) {
    *unit = other(usize::from(*unit)) as u8;
}

impl World {
    /// The same moment with the first two mechs in each other's place, and everything that says whose it is with them.
    /// It is there to be looked at: played on, it may go another way, because the first mech acts first.
    ///
    /// # Panics
    /// If the two aren't alike: in a duel they are, and in a battle if they are on the same side. A mission has more in it that
    /// belongs to the first.
    pub fn mirrored(&self) -> Self {
        let alike = self.battle.as_ref().map_or(self.mechs.len() == 2, |battle| battle.first_side >= 2);
        let alike = alike && self.mission.is_none() && self.survival.is_none();
        assert!(alike && self.rivals.is_empty(), "the first two are not alike");
        let mut world = self.clone();
        world.mechs.swap(0, 1);
        // These are empty where nobody has been given any.
        if world.rigs.len() > 1 {
            world.rigs.swap(0, 1);
        }
        if world.levels.len() > 1 {
            world.levels.swap(0, 1);
        }
        if world.rewards.len() > 1 {
            world.rewards.swap(0, 1);
        }
        for cover in &mut world.covers {
            cover.mech = other(cover.mech);
        }
        world.covers.sort_by_key(|cover| cover.mech);
        if let Some(battle) = &mut world.battle {
            battle.mirror();
        }
        if let Some(contest) = &mut world.contest {
            contest.mirror();
        }
        for mech in &mut world.mechs {
            let Blade { target, cut, .. } = &mut mech.blade;
            let line = mech.line.as_mut().and_then(|line| line.to.as_mut());
            let whom = [mech.lock_target.as_mut(), mech.commit.target.as_mut(), target.as_mut(), line];
            whom.into_iter().flatten().chain(cut).for_each(turn);
            match &mut mech.grab.hold {
                Hold::Free => {}
                Hold::Holds(whom) | Hold::Held(whom) | Hold::Thrown(whom) | Hold::Locks(whom) => turn(whom),
            }
        }
        for shot in &mut world.projectiles {
            turn(&mut shot.owner);
            shot.target.iter_mut().for_each(turn);
            // A bit for each mech.
            shot.passed = shot.passed & !3 | (shot.passed & 1) << 1 | (shot.passed & 2) >> 1;
        }
        for drone in &mut world.drones {
            turn(&mut drone.owner);
            drone.target.iter_mut().for_each(turn);
        }
        for beam in &mut world.beams {
            turn(&mut beam.owner);
            beam.met.iter_mut().for_each(|met| turn(&mut met.whose));
        }
        world.flares.iter_mut().for_each(|flare| turn(&mut flare.owner));
        world.marked.iter_mut().for_each(|marked| turn(&mut marked.owner));
        // Nobody lit what isn't lit.
        world.props.iter_mut().filter(|prop| prop.fuse > 0).for_each(|prop| turn(&mut prop.lit_by));
        world.ruins.falling.iter_mut().for_each(|Falling { by, .. }| turn(by));
        world.ruins.rips.iter_mut().for_each(|Rip { by, .. }| turn(by));
        world.ruins.bursts.iter_mut().for_each(|Burst { by, .. }| turn(by));
        for Toppling { by, struck, under, .. } in &mut world.ruins.toppling {
            turn(by);
            struck.iter_mut().chain(under).for_each(turn);
        }
        world.events.iter_mut().for_each(|event| *event = event.mirrored());
        world
    }
}

impl Event {
    /// The same thing, done by the other one of two. Every kind that names somebody besides `mech` has to be here.
    pub fn mirrored(self) -> Self {
        let Self { mech, mut kind } = self;
        match &mut kind {
            EventKind::Fended { by: whom, .. }
            | EventKind::Blocked { by: whom, .. }
            | EventKind::Parried { by: whom, .. }
            | EventKind::GuardBroken { by: whom }
            | EventKind::Clash { with: whom, .. }
            | EventKind::Hit { by: whom, .. }
            | EventKind::Blasted { by: whom, .. }
            | EventKind::Singed { by: whom, .. }
            | EventKind::Rammed { other: whom, .. }
            | EventKind::Grabbed { other: whom, .. }
            | EventKind::Slipped { by: whom }
            | EventKind::Smashed { other: whom, .. }
            | EventKind::Crashed { other: whom, .. }
            | EventKind::Threw { other: whom, .. }
            | EventKind::BrokeFree { from: whom }
            | EventKind::HeadOn { with: whom, .. }
            | EventKind::SmashedThrough { other: whom, .. }
            | EventKind::BlownApart { from: whom, .. }
            | EventKind::Destroyed { by: whom }
            | EventKind::Withdrew { by: whom }
            | EventKind::LockedOn { target: whom } => *whom = other(*whom),
            _ => {}
        }
        Self { mech: other(mech), kind }
    }
}
