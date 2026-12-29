//! Quick strikes and heavy ones: what makes a duel of blades about which strike it is, and not about how many.
//!
//! A click is a quick strike. A blade that is up catches it, that costs the blade nothing, and whoever struck has no
//! guard for a moment. Held down, the same button gathers a heavy strike. It goes through a guard and breaks it. But it
//! is slow, it can be seen from far off, and whoever gathers one has no guard either: a quick strike ends it, and so
//! does a dash of their own.
//!
//! So a quick strike beats a heavy one, a heavy one beats a guard, and a guard beats a quick one. A sweep is a quick strike.
//!
//! All of it is behind `heavy_on` in the [`Tuning`]. With that at 0 every strike is a quick one, and a guard is worn down
//! by catching them.

use crate::blade::{Blade, Strike};
use crate::math::{Fp, Vec2Fp, mul, ticks};
use crate::mech::{Buttons, Input, Mech};
use crate::parry::Strikes;
use crate::tuning::Tuning;
use crate::world::{EventKind, World};

/// What only counts where there are heavy strikes, or parries.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Weight {
    /// Whether the strike is a heavy one.
    pub heavy: bool,
    /// Whether the button came up since the strike began. A quick one it is then, or a heavy one that goes as soon as it can.
    pub(crate) loose: bool,
    /// Ticks that a heavy strike has been held for since it was ready to go.
    pub(crate) held: u16,
    /// Ticks for which a parry still turns a strike aside.
    pub(crate) parries: u16,
    /// Ticks until another one can begin.
    pub(crate) again: u16,
    /// That it has met something.
    pub(crate) met: bool,
    /// That it was a hurried one, which only blocks.
    pub(crate) hurried: bool,
    /// What the press that is down now, if it is, has been good for so far.
    pub(crate) press: Press,
    /// It is held up as a block, after the moment in which it parries.
    pub(crate) blocks: bool,
    /// How much of that has been worn away, up to 1.
    pub worn: Fp,
    /// Ticks until it begins to come back.
    pub(crate) mends: u16,
    /// It has no blade to use now because its parry came too early.
    pub(crate) early_parry: bool,
    /// Ticks for which another parry is a hurried one.
    pub(crate) hurries: u16,
    /// It has no blade to use now because its strike was parried.
    pub(crate) reels: bool,
    /// Ticks for which the mech has no guard and can't strike, because its own strike was caught, or its parry met nothing.
    pub bare: u16,
    /// A strike that was asked for a little too early, and the ticks for which that still counts.
    pub(crate) early: Option<(Strike, u16)>,
    /// Triggers, for a lunge and for a sweep, that have been down since before the blade was out. They were meant for a gun.
    pub(crate) stale: [bool; 2],
}

/// One press of the button that parries is good for one parry, and after that for a block.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Press {
    #[default]
    Up,
    /// It has raised its parry.
    Raised,
    /// It does nothing any more before it comes up.
    Spent,
}

impl Tuning {
    /// Whether strikes can be heavy.
    pub fn weighs_strikes(&self) -> bool {
        self.heavy_on > 0
    }
}

impl Blade {
    /// Whether it gathers a heavy strike and hasn't let go of it: it has no guard now.
    pub fn gathers(&self) -> bool {
        self.weight.heavy && self.windup > 0
    }

    /// Whether nothing is in the way of a strike at it, because of what became of its own or of its guard.
    pub fn is_bare(&self) -> bool {
        self.broken() || self.weight.bare > 0
    }

    /// How far a heavy strike has been gathered, from 0 to 1, if it is one. It waits at 1 for as long as it is held.
    pub fn gathered(&self, tuning: &Tuning) -> Option<Fp> {
        let left = self.windup.saturating_sub(ticks(tuning.heavy_fuse).max(1));
        self.gathers().then(|| Fp::ONE - Fp::from_num(left) / i32::from(ticks(tuning.heavy_windup).max(1)))
    }

    /// Whether a heavy strike is on its way out, and nothing holds it back now.
    pub fn lets_go(&self, tuning: &Tuning) -> bool {
        self.gathers() && self.windup < ticks(tuning.heavy_fuse).max(1)
    }
}

impl Mech {
    /// The numbers of a mech that gathers a heavy strike, or that blocks: it goes on, but not as fast.
    pub(crate) fn weighed_down(&self, own: &Tuning) -> Option<Tuning> {
        let share = if self.blade.blocks() { own.block_pace } else { own.heavy_pace } / 100;
        let slower = |speed: Fp| mul(speed, share);
        (self.blade.gathers() || self.blade.blocks()).then(|| Tuning {
            walk_speed: slower(own.walk_speed),
            boost_speed: slower(own.boost_speed),
            climb_speed: slower(own.climb_speed),
            ..*own
        })
    }
}

impl World {
    /// What a trigger asks for. Where strikes can be parried none of them counts that was already held as the blade came out.
    pub(crate) fn asked_for(&mut self, index: usize, input: Input) -> Option<Strike> {
        let parries = self.tuning.parries();
        let blade = &mut self.mechs[index].blade;
        let has = |button| input.buttons.has(button);
        let stale = &mut blade.weight.stale;
        if parries {
            // With the guns out the same finger is on the left hand's trigger.
            *stale = [stale[0] && has(Buttons::RIGHT_HAND), stale[1] && (has(Buttons::SHOULDERS) || has(Buttons::LEFT_HAND))];
        }
        let first = !parries || blade.weight.press == Press::Up;
        let stale = blade.weight.stale;
        if has(Buttons::RIGHT_HAND) && !stale[0] {
            Some(Strike::Lunge)
        } else if has(Buttons::SHOULDERS) && !stale[1] && first {
            Some(Strike::Sweep)
        } else {
            None
        }
    }

    /// Remembers a strike that is asked for before the blade is ready, so that one click is enough.
    pub(crate) fn ask_early(&mut self, index: usize, wants: Option<Strike>) -> Option<Strike> {
        let own = &self.rigs[index].body;
        if !own.opens_strikers() {
            return wants;
        }
        let blade = &mut self.mechs[index].blade;
        if blade.strike.is_some() {
            blade.weight.early = None;
            return None;
        }
        let kept = blade.weight.early.take().filter(|(_, left)| *left > 1).map(|(strike, left)| (strike, left - 1));
        let early =
            wants.map(|strike| (strike, ticks(if own.parries() { own.parry_early } else { own.heavy_early }).max(1))).or(kept);
        if blade.wait > 0 || blade.weight.bare > 0 {
            blade.weight.early = early;
            return None;
        }
        early.map(|(strike, _)| strike)
    }

    /// One tick of a strike's wind-up, if it is gathered or about to be. Says whether that was all for this tick.
    pub(crate) fn gather(&mut self, index: usize, input: Input) -> bool {
        let own = self.rigs[index].body;
        let blade = &mut self.mechs[index].blade;
        if !own.weighs_strikes() || blade.strike != Some(Strike::Lunge) {
            return false;
        }
        blade.weight.loose |= !input.buttons.has(Buttons::RIGHT_HAND);
        let fuse = ticks(own.heavy_fuse).max(1);
        if !blade.weight.heavy {
            if blade.windup > 1 || blade.weight.loose {
                return false;
            }
            (blade.weight.heavy, blade.weight.held) = (true, 0);
            blade.windup = fuse + ticks(own.heavy_windup);
            self.tell(index, EventKind::Gathers);
            return true;
        }
        // A dash gets it out of this as out of anything.
        let dashes = |event: &crate::Event| event.mech == index && matches!(event.kind, EventKind::QuickBoost { .. });
        if self.events.iter().any(dashes) {
            blade.end_strike();
            blade.wait = ticks(own.heavy_off);
            return true;
        }
        if blade.windup > fuse {
            blade.windup -= 1;
        } else if blade.windup == fuse && !blade.weight.loose && blade.weight.held < ticks(own.heavy_hold) {
            blade.weight.held += 1;
        } else {
            if blade.windup == fuse {
                self.tell(index, EventKind::LetsGo);
            }
            return false;
        }
        // Whoever is near enough by the time it goes is whom it goes for.
        let target = self.prey(index, own.lunge_reach);
        self.mechs[index].blade.target = target.map(|target| target as u8);
        true
    }

    /// The share of a strike's damage that is left against this one.
    pub(crate) fn eased(&self, by: usize, victim: usize, contact: Vec2Fp) -> Fp {
        if !self.mechs.get(victim).is_some_and(|mech| mech.blade.lit()) {
            return Fp::ONE;
        }
        match self.tuning.strikes() {
            Strikes::Quick => Fp::ONE,
            Strikes::Heavy => self.tuning.heavy_duel / 100,
            // By what came of the last parry.
            Strikes::Parry => self.parry_share(by, victim, contact),
        }
    }

    /// For how many ticks a bot holds the button down for a heavy strike: until it is ready, at least.
    pub(crate) fn hold_for_heavy(&self, me: usize) -> u16 {
        let own = self.tuning_of(me);
        ticks(own.lunge_windup) + ticks(own.heavy_windup) + 3
    }

    /// Whether an enemy near enough for a lunge gathers a heavy strike: a quick one would end it.
    pub fn gathers_at(&self, me: usize) -> bool {
        let (here, side, reach) = (&self.mechs[me], self.side(me), self.tuning.lunge_reach);
        self.mechs.iter().enumerate().any(|(index, mech)| {
            let near = || (mech.position - here.position).length() < reach;
            mech.blade.gathers() && mech.alive() && self.side(index) != side && near()
        })
    }
}
