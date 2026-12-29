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
//! All of it is behind `parry_on` in the [`Tuning`], which rules out `heavy_on`.

use crate::blade::Strike;
use crate::combat::{Projectile, Weapon};
use crate::heavy::{Press, Weight};
use crate::level::Level;
use crate::math::{Fp, Vec2Fp, Vec3Fp, fp_int, mul, ticks};
use crate::mech::{Buttons, Input};
use crate::tuning::Tuning;
use crate::world::{EventKind, World};

/// What there is to a duel of blades.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Strikes {
    /// Every strike is a quick one, and a guard is worn down by catching them.
    Quick,
    /// A lunge that is held is a heavy one, which breaks a guard. See [`crate::heavy`].
    Heavy,
    /// There is a parry in place of the sweep, and nothing guards by itself. The game's standard.
    #[default]
    Parry,
}

impl Strikes {
    pub const ALL: [Self; 3] = [Self::Quick, Self::Heavy, Self::Parry];

    /// What the settings call it.
    pub fn name(self) -> &'static str {
        match self {
            Self::Quick => "quick",
            Self::Heavy => "heavy",
            Self::Parry => "parry",
        }
    }
}

impl Tuning {
    pub fn strikes(&self) -> Strikes {
        if self.parries() {
            Strikes::Parry
        } else if self.weighs_strikes() {
            Strikes::Heavy
        } else {
            Strikes::Quick
        }
    }

    /// The same numbers with these strikes.
    pub fn with_strikes(mut self, strikes: Strikes) -> Self {
        let on = |it: Strikes| if it == strikes { Fp::ONE } else { Fp::ZERO };
        (self.heavy_on, self.parry_on) = (on(Strikes::Heavy), on(Strikes::Parry));
        self
    }

    /// Whether there is a parry in place of the sweep.
    pub fn parries(&self) -> bool {
        self.parry_on > 0
    }

    /// Whether a strike that is caught opens whoever struck, and wears nothing down.
    pub fn opens_strikers(&self) -> bool {
        self.weighs_strikes() || self.parries()
    }
}

impl World {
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
            mech.blade.weight = Weight::default();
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
        (blade.weight.parries, blade.weight.met, blade.weight.press) = (lasts, false, Press::Raised);
        blade.weight.hurried = blade.weight.hurries > 0;
        (blade.weight.again, blade.wait) = (wait, if earned { 0 } else { wait });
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
        let weight = &mut mech.blade.weight;
        if !is_held(input) {
            weight.press = Press::Up;
        }
        weight.blocks = own.block_on > 0 && free && weight.press == Press::Raised && weight.parries == 0;
        if weight.blocks {
            weight.worn = (weight.worn + Fp::ONE / i32::from(ticks(own.block_holds).max(1))).min(Fp::ONE);
            weight.mends = ticks(own.block_rest);
        } else if weight.mends > 0 {
            weight.mends -= 1;
        } else {
            weight.worn = (weight.worn - Fp::ONE / i32::from(ticks(own.block_mends).max(1))).max(Fp::ZERO);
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
        let hurries = self.mechs[index].blade.weight.hurries > 0;
        ticks(if hurries { mul(time, self.tuning.parry_hurried / 100) } else { time }).max(1)
    }

    /// One tick of a parry. Out of one that met nothing the mech is open, if there is anybody to see it.
    pub(crate) fn run_parry(&mut self, index: usize, input: Input) {
        let weight = &mut self.mechs[index].blade.weight;
        weight.hurries = weight.hurries.saturating_sub(1);
        weight.again = weight.again.saturating_sub(1);
        if weight.bare == 0 {
            (weight.early_parry, weight.reels) = (false, false);
        }
        if weight.parries == 0 {
            return;
        }
        weight.parries -= 1;
        if weight.parries > 0 || weight.met {
            return;
        }
        let tuning = &self.tuning;
        let (bare, calm) = (ticks(tuning.parry_misses), ticks(tuning.parry_misses + tuning.parry_calm));
        // One that is held all the way goes on as a block, and leaves nobody open.
        let goes_on = tuning.block_on > 0 && weight.press == Press::Raised && is_held(input);
        let faces = !goes_on && self.faces_a_blade(index).is_some();
        let weight = &mut self.mechs[index].blade.weight;
        if faces {
            (weight.bare, weight.early_parry) = (weight.bare.max(bare), weight.hurries == 0);
        }
        weight.hurries = calm;
    }

    /// The strike of `index` was parried by `by`: it reels, and has nothing to put in the way of the next one.
    pub(crate) fn thrown_aside(&mut self, index: usize, by: usize) {
        let own = self.rigs[index].body;
        let mech = &mut self.mechs[index];
        mech.stagger(&own);
        mech.stagger_ticks = ticks(own.parry_opens);
        let blade = &mut mech.blade;
        blade.wait = blade.wait.max(mech.stagger_ticks);
        (blade.weight.parries, blade.weight.bare, blade.weight.reels) = (0, mech.stagger_ticks, true);
        self.did_parry(by, self.tuning.blade_relief);
        // The next strike can be parried at once. Not the next shot, or a trigger that is held would be a shield.
        self.mechs[by].blade.weight.again = 0;
    }

    /// A parry met something. That gives the blade more time, but only once.
    fn did_parry(&mut self, index: usize, relief: Fp) {
        let weight = &mut self.mechs[index].blade.weight;
        let first = !std::mem::replace(&mut weight.met, true);
        weight.hurries = 0;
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
        true
    }

    /// The share of a strike's damage that is left against somebody who has a blade out.
    pub(crate) fn parry_share(&self, by: usize, victim: usize, contact: Vec2Fp) -> Fp {
        let (own, weight) = (&self.tuning, &self.mechs[victim].blade.weight);
        let share = if weight.reels {
            own.parry_pays
        } else if weight.early_parry && self.level(by) != Level::Hard && self.faces(victim, contact) {
            own.parry_grazes
        } else if weight.bare > 0 || self.mechs[victim].blade.broken() {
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
        let ready = blade.lit() && blade.strike.is_none() && !blade.parries() && !blade.is_bare() && blade.weight.again == 0;
        self.tuning.parries() && ready && mech.stagger_ticks == 0 && mech.landing_ticks == 0
    }
}

/// Whether the button that parries is down.
fn is_held(input: Input) -> bool {
    input.buttons.has(Buttons::SHOULDERS)
}
