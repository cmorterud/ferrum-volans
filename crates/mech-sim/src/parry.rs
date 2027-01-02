//! Parries: a duel of blades in which the right button turns a strike aside.
//!
//! A blade that is out guards nothing by itself. A lunge gets through to whoever just stands there. A parry takes the place
//! of the sweep: the blade is held up across the front for a moment, and cuts nothing. A strike from the front that arrives
//! then is thrown aside, and whoever struck reels, wide open for a lunge that does more than its usual damage. Between two
//! who both have a blade out a strike does less than that.
//!
//! A shot from the front that arrives in those moments is gone, whatever it was. Light that is simply there, as of a beam
//! cannon, a rail gun or lightning, isn't stopped by anything.
//!
//! A parry that meets nothing leaves whoever made it without a blade to use for a moment, if there is another one near. The
//! others then only graze them, unless it is a good bot. Another one right after it is a hurried one: that lasts for less
//! long, opens nobody, and doesn't even keep them from the worst of it.
//!
//! Held down, the same button goes on as a block after that moment. It stops strikes from the front and opens nobody, it
//! stops no shots, and the mech is slow behind it. Every strike wears it down, and so does holding it up. The one that
//! finds nothing left of it breaks it, and the mech reels. It comes back while it is down.
//!
//! So a lunge beats waiting, a parry beats a lunge, and waiting for it beats a parry.
//!
//! All of it is behind `parry_on` in the [`Tuning`]. Whoever plays has it on. With that at 0 the button is a sweep, and a blade
//! that is out catches strikes by itself and is worn down by that. Scripted runs and the known checksums are of that.

use crate::blade::{Blade, Strike};
use crate::combat::{Projectile, Weapon};
use crate::level::Level;
use crate::math::{Fp, Vec2Fp, Vec3Fp, fp_int, mul, ticks};
use crate::mech::{Buttons, Input, Mech};
use crate::tuning::Tuning;
use crate::world::{EventKind, World};

/// What there is to a duel of blades.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Strikes {
    /// There is a sweep, and a guard that is up by itself and worn down by catching strikes.
    Quick,
    /// There is a parry in place of the sweep, and nothing guards by itself. The game's standard.
    #[default]
    Parry,
}

impl Strikes {
    pub const ALL: [Self; 2] = [Self::Quick, Self::Parry];
}

/// What only counts where there are parries.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Parrying {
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
    /// Ticks for which the mech has no guard and can't strike, because its own strike was parried, or its parry met nothing.
    pub bare: u16,
    /// A strike that was asked for a little too early, and the ticks for which that still counts.
    pub(crate) early: Option<(Strike, u16)>,
    /// Triggers, for a lunge and for a parry, that have been down since before the blade was out. They were meant for a gun.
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
    pub fn strikes(&self) -> Strikes {
        if self.parries() { Strikes::Parry } else { Strikes::Quick }
    }

    /// The same numbers with these strikes.
    pub fn with_strikes(mut self, strikes: Strikes) -> Self {
        self.parry_on = if strikes == Strikes::Parry { Fp::ONE } else { Fp::ZERO };
        self
    }

    /// Whether there is a parry in place of the sweep.
    pub fn parries(&self) -> bool {
        self.parry_on > 0
    }
}

impl Blade {
    /// Whether nothing is in the way of a strike at it, because of what became of its own or of its guard.
    pub fn is_bare(&self) -> bool {
        self.broken() || self.parry.bare > 0
    }
}

impl Mech {
    /// The numbers of a mech that blocks: it goes on, but not as fast.
    pub(crate) fn behind_a_block(&self, own: &Tuning) -> Tuning {
        let slower = |speed: Fp| mul(speed, own.block_pace / 100);
        Tuning {
            walk_speed: slower(own.walk_speed),
            boost_speed: slower(own.boost_speed),
            climb_speed: slower(own.climb_speed),
            ..*own
        }
    }
}

impl World {
    /// What a trigger asks for. Where strikes can be parried none of them counts that was already held as the blade came out.
    pub(crate) fn asked_for(&mut self, index: usize, input: Input) -> Option<Strike> {
        let parries = self.tuning.parries();
        let blade = &mut self.mechs[index].blade;
        let has = |button| input.buttons.has(button);
        let stale = &mut blade.parry.stale;
        if parries {
            // With the guns out the same finger is on the left hand's trigger.
            *stale = [stale[0] && has(Buttons::RIGHT_HAND), stale[1] && (has(Buttons::SHOULDERS) || has(Buttons::LEFT_HAND))];
        }
        let first = !parries || blade.parry.press == Press::Up;
        let stale = blade.parry.stale;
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
        if !own.parries() {
            return wants;
        }
        let blade = &mut self.mechs[index].blade;
        if blade.strike.is_some() {
            blade.parry.early = None;
            return None;
        }
        let kept = blade.parry.early.take().filter(|(_, left)| *left > 1).map(|(strike, left)| (strike, left - 1));
        let early = wants.map(|strike| (strike, ticks(own.parry_early).max(1))).or(kept);
        if blade.wait > 0 || blade.parry.bare > 0 {
            blade.parry.early = early;
            return None;
        }
        early.map(|(strike, _)| strike)
    }

    /// Whether this mech is about to lunge at somebody, for whoever has to see that coming.
    pub fn warns(&self, index: usize) -> bool {
        let blade = &self.mechs[index].blade;
        self.tuning.parries() && blade.strike == Some(Strike::Lunge) && blade.windup > 0 && blade.target.is_some()
    }

    /// Changes what there is to a duel of blades, in the middle of a fight too.
    pub fn set_strikes(&mut self, strikes: Strikes) {
        self.tuning = self.tuning.with_strikes(strikes);
        for mech in &mut self.mechs {
            mech.blade.end_strike();
            mech.blade.parry = Parrying::default();
        }
    }

    /// The wind-up of a strike. Where it can be parried, a lunge at somebody who might is seen coming for longer.
    pub(crate) fn warning(&self, index: usize, strike: Strike, target: Option<usize>, windup: Fp) -> Fp {
        let answers = target
            .and_then(|target| self.mechs.get(target))
            .is_some_and(|other| other.blade.lit() && !other.blade.is_bare() && other.stagger_ticks == 0);
        if self.tuning.parries() && strike == Strike::Lunge && answers {
            let own = &self.rigs[index].body;
            windup.max(match self.level(index) {
                Level::Easy => own.easy_warns,
                Level::Normal => own.normal_warns,
                Level::Hard => own.parry_warns,
            })
        } else {
            windup
        }
    }

    /// The blade goes up to turn aside whatever arrives now.
    pub(crate) fn raise_parry(&mut self, index: usize) {
        if self.mechs[index].blade.parries() {
            return;
        }
        let (lasts, wait) = (self.parry_lasts(index), ticks(self.rigs[index].body.sweep_wait).max(1));
        // One click too many doesn't cost anybody the strike that they have earned.
        let earned = self.prey(index, self.rigs[index].body.lunge_reach).is_some_and(|target| self.is_thrown(target));
        let blade = &mut self.mechs[index].blade;
        (blade.parry.parries, blade.parry.met, blade.parry.press) = (lasts, false, Press::Raised);
        blade.parry.hurried = blade.parry.hurries > 0;
        (blade.parry.again, blade.wait) = (wait, if earned { 0 } else { wait });
        self.tell(index, EventKind::ParryRaised);
    }

    /// Whether this one reels because its strike was parried.
    pub(crate) fn is_thrown(&self, index: usize) -> bool {
        self.mechs.get(index).is_some_and(|mech| mech.blade.thrown())
    }

    /// Keeps the blade up as a block for as long as the button is held after a parry, and lets it wear and mend.
    pub(crate) fn run_block(&mut self, index: usize, input: Input) {
        let own = self.rigs[index].body;
        let mech = &mut self.mechs[index];
        let dashes = mech.quick_ticks > 0 || mech.quick_windup > 0 || mech.dash_ticks > 0 || mech.burn_ticks > 0;
        let free = mech.stagger_ticks == 0 && mech.blade.strike.is_none() && !mech.blade.is_bare() && !dashes;
        let parry = &mut mech.blade.parry;
        if !is_held(input) {
            parry.press = Press::Up;
        }
        parry.blocks = free && parry.press == Press::Raised && parry.parries == 0;
        if parry.blocks {
            parry.worn = (parry.worn + Fp::ONE / i32::from(ticks(own.block_holds).max(1))).min(Fp::ONE);
            parry.mends = ticks(own.block_rest);
        } else if parry.mends > 0 {
            parry.mends -= 1;
        } else {
            parry.worn = (parry.worn - Fp::ONE / i32::from(ticks(own.block_mends).max(1))).max(Fp::ZERO);
        }
    }

    /// For how many ticks a parry of this mech counts. That depends on how good whoever it faces is.
    pub(crate) fn parry_lasts(&self, index: usize) -> u16 {
        let far = |foe: &usize| (self.mechs[*foe].position - self.mechs[index].position).length();
        let foes = (0..self.mechs.len()).filter(|foe| self.side(*foe) != self.side(index) && self.mechs[*foe].alive());
        let level = self.faces_a_blade(index).or(foes.min_by_key(far)).map_or(Level::default(), |foe| self.level(foe));
        let time = match level {
            Level::Easy => self.tuning.easy_parry_time,
            Level::Normal => self.tuning.normal_parry_time,
            Level::Hard => self.tuning.parry_time,
        };
        let hurries = self.mechs[index].blade.parry.hurries > 0;
        ticks(if hurries { mul(time, self.tuning.parry_hurried / 100) } else { time }).max(1)
    }

    /// One tick of a parry. Out of one that met nothing the mech is open, if there is anybody to see it.
    pub(crate) fn run_parry(&mut self, index: usize, input: Input) {
        let parry = &mut self.mechs[index].blade.parry;
        parry.hurries = parry.hurries.saturating_sub(1);
        parry.again = parry.again.saturating_sub(1);
        if parry.bare == 0 {
            (parry.early_parry, parry.reels) = (false, false);
        }
        if parry.parries == 0 {
            return;
        }
        parry.parries -= 1;
        if parry.parries > 0 || parry.met {
            return;
        }
        let tuning = &self.tuning;
        let (bare, calm) = (ticks(tuning.parry_misses), ticks(tuning.parry_misses + tuning.parry_calm));
        // One that is held all the way goes on as a block, and leaves nobody open.
        let goes_on = parry.press == Press::Raised && is_held(input);
        let faces = !goes_on && self.faces_a_blade(index).is_some();
        let parry = &mut self.mechs[index].blade.parry;
        if faces {
            (parry.bare, parry.early_parry) = (parry.bare.max(bare), parry.hurries == 0);
        }
        parry.hurries = calm;
    }

    /// The strike of `index` was parried by `by`: it reels, and has nothing to put in the way of the next one.
    pub(crate) fn thrown_aside(&mut self, index: usize, by: usize) {
        let own = self.rigs[index].body;
        let mech = &mut self.mechs[index];
        mech.stagger(&own);
        mech.stagger_ticks = ticks(own.parry_opens);
        let blade = &mut mech.blade;
        blade.wait = blade.wait.max(mech.stagger_ticks);
        (blade.parry.parries, blade.parry.bare, blade.parry.reels) = (0, mech.stagger_ticks, true);
        self.did_parry(by, self.tuning.blade_relief);
        // The next strike can be parried at once. Not the next shot, or a trigger that is held would be a shield.
        self.mechs[by].blade.parry.again = 0;
    }

    /// A parry met something. That gives the blade more time, but only once.
    fn did_parry(&mut self, index: usize, relief: Fp) {
        let parry = &mut self.mechs[index].blade.parry;
        let first = !std::mem::replace(&mut parry.met, true);
        parry.hurries = 0;
        if first {
            self.cool_blade(index, relief / 100);
        }
    }

    /// Whether a parry was in the way of this shot, which is then the end of it. A block isn't enough for that.
    pub(crate) fn shot_parried(&mut self, victim: usize, shot: &Projectile, at: Vec3Fp) -> bool {
        // A split in the ground isn't stopped by anything. What comes straight down doesn't come from the front.
        let stops = self.tuning.parries() && shot.weapon != Weapon::Greatsword;
        if !(stops
            && self.mechs.get(victim).is_some_and(|mech| mech.blade.parries())
            && self.guards_toward(victim, -shot.velocity.flat()))
        {
            return false;
        }
        self.did_parry(victim, self.tuning.parry_shot);
        self.tell(victim, EventKind::ShotParried { id: shot.id, weapon: shot.weapon, at });
        self.sends_back(victim, shot, at);
        true
    }

    /// The share of a strike's damage that is left against this one.
    pub(crate) fn eased(&self, by: usize, victim: usize, contact: Vec2Fp) -> Fp {
        if !self.tuning.parries() || !self.mechs.get(victim).is_some_and(|mech| mech.blade.lit()) {
            return Fp::ONE;
        }
        // By what came of the last parry.
        let (own, parry) = (&self.tuning, &self.mechs[victim].blade.parry);
        let share = if parry.reels {
            own.parry_pays
        } else if parry.early_parry && self.level(by) != Level::Hard && self.faces(victim, contact) {
            own.parry_grazes
        } else if parry.bare > 0 || self.mechs[victim].blade.broken() {
            own.parry_spam
        } else {
            own.parry_duel
        };
        share / 100
    }

    /// The nearest enemy that has a blade out, if that is near enough for a lunge.
    fn faces_a_blade(&self, me: usize) -> Option<usize> {
        let (here, side, reach) = (self.mechs[me].position, self.side(me), self.tuning.lunge_reach);
        let near = |index: &usize| {
            let mech = &self.mechs[*index];
            let far = (mech.position - here).length();
            (mech.blade.lit() && mech.alive() && self.side(*index) != side && far < reach).then_some(far)
        };
        (0..self.mechs.len()).filter(|index| near(index).is_some()).min_by_key(|index| near(index))
    }

    /// Whether that one is in front of this one.
    pub(crate) fn faces_unit(&self, me: usize, other: usize) -> bool {
        self.faces(me, (self.mechs[other].position - self.mechs[me].position).flat())
    }

    /// Whether the lunge of that one is so near that a parry wouldn't be over by the time it is there.
    pub(crate) fn lunge_is_close(&self, me: usize, by: usize) -> bool {
        const TICKS: i32 = 13;
        let (mech, other) = (&self.mechs[me], &self.mechs[by]);
        let flies = (other.position - mech.position).length() / (self.tuning.lunge_speed / 60).max(Fp::ONE);
        fp_int(i32::from(other.blade.windup)) + flies <= TICKS
    }

    /// Whether an enemy lunges at this mech who could still be parried.
    pub fn could_parry(&self, me: usize) -> bool {
        self.can_parry(me) && self.blade_after(me).is_some()
    }

    /// Whether a click would be a parry at once. It doesn't have to wait for its last lunge, unless that met nobody.
    pub fn can_parry(&self, me: usize) -> bool {
        let (mech, blade) = (&self.mechs[me], &self.mechs[me].blade);
        let ready = blade.lit() && blade.strike.is_none() && !blade.parries() && !blade.is_bare() && blade.parry.again == 0;
        self.tuning.parries() && ready && mech.stagger_ticks == 0 && mech.landing_ticks == 0
    }
}

/// Whether the button that parries is down.
fn is_held(input: Input) -> bool {
    input.buttons.has(Buttons::SHOULDERS)
}
