//! The firebrand: a blade of light that every mech carries, and the mode it is used in. One press stows the
//! guns, opens the armor so that the engines can breathe, and lights the blade. The mech is far faster then and
//! dashes harder, but every hit does more to it, and it can't shoot until it has put the blade away again.
//!
//! The blade heats up for as long as it burns. What it cuts cools it, so whoever keeps connecting can stay in, and
//! whoever only runs about with it overheats: then it goes out by itself, and the armor takes long to close.
//!
//! It asks for no aim. A lunge goes after the locked enemy, or else the nearest one, whatever way the mech
//! faces. A sweep cuts all round the front, missiles included, and steps in toward an enemy just out of its reach.
//!
//! Between two blades it needs no more than that either. One that is out and not in the middle of a strike catches
//! whatever strikes at its front, by itself, and both slide back. Each strike it catches heats it, and at its hottest
//! the guard breaks: the mech reels, and the next strike goes in. So the ways past it are round to the side, or to
//! keep at it. Two that strike at the same moment lock, and throw each other back. With heavy strikes switched on a
//! guard is broken in another way: see `heavy.rs`.

use crate::combat::{Weapon, lead, touch};
use crate::cores::CoreKind;
use crate::drones::Drone;
use crate::heavy::{Press, Weight};
use crate::math::{Fp, Vec2Fp, Vec3Fp, cos_sin, fp_int, mul, radians_per_tick, ticks};
use crate::mech::{Input, Mech, Mount, forward, look};
use crate::parry::Strikes;
use crate::tuning::Tuning;
use crate::units::Unit;
use crate::world::{EventKind, World};

/// The two ways to strike with it.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Strike {
    /// Flies at an enemy and cuts it down the middle.
    Lunge,
    /// A wide cut to everything near by.
    Sweep,
}

#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum Stance {
    /// The blade is away.
    #[default]
    Guns,
    /// The guns go away and the armor opens.
    Drawing,
    /// The blade burns.
    Drawn,
    /// It is out, and the armor closes.
    Stowing,
}

/// What carries a lunge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Flight {
    /// Nothing that costs anything: a quick cut at a light mech, or the answer to a parry.
    #[default]
    Free,
    /// The engines, as in a dash.
    Paid,
    /// There isn't enough energy for that, and the mech strikes from where it is.
    Stands,
}

/// How a mech's blade is doing. The default is one that is put away and cold.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Blade {
    pub stance: Stance,
    /// Ticks until the change from one stance to the next is done.
    pub shift: u16,
    /// 1 is too hot to hold.
    pub heat: Fp,
    pub strike: Option<Strike>,
    /// Ticks until the strike begins to cut, and then until it is over.
    pub windup: u16,
    pub left: u16,
    /// Ticks until the next.
    pub wait: u16,
    /// Which way a lunge flies, while it does. A sweep steps this way if there is somebody to step toward.
    pub way: Vec3Fp,
    /// How fast it steps that way.
    pub(crate) step: Fp,
    /// Whom it is after.
    pub target: Option<u8>,
    /// How fast the mech was when it struck, from 0 for boosting to 1 for a dash or an afterburner.
    pub rush: Fp,
    /// Ticks for which the mech hangs where it is, because a blade just went into it or its own into another.
    pub still: u16,
    /// Ticks for which it reels, since its guard broke.
    pub reels: u16,
    /// Ticks until the heat of the strikes it caught begins to go, for a blade that never goes out.
    pub(crate) rest: u16,
    /// It was told to go away in the middle of a strike, and does once that is over.
    pub(crate) leaves: bool,
    /// What carries this lunge.
    pub(crate) flight: Flight,
    /// Whom this strike has cut already.
    pub(crate) cut: Vec<u8>,
    /// What there is to a strike where some of them are heavy.
    pub weight: Weight,
}

impl Blade {
    /// Whether the armor is open, which it is from the moment the guns go away until they are back.
    pub fn open(&self) -> bool {
        self.stance != Stance::Guns
    }

    /// Whether it is out and burning.
    pub fn lit(&self) -> bool {
        self.stance == Stance::Drawn
    }

    /// Whether the strike is past its wind-up.
    pub fn cutting(&self) -> bool {
        self.strike.is_some() && self.windup == 0
    }

    /// Whether its guard was just broken, and nothing is in the way of the next strike.
    pub fn broken(&self) -> bool {
        self.reels > 0
    }

    /// Whether its last strike was parried, and it still reels from that.
    pub fn thrown(&self) -> bool {
        self.weight.reels && self.weight.bare > 0
    }

    /// Whether it is held up to parry, and turns aside what comes now.
    pub fn parries(&self) -> bool {
        self.weight.parries > 0
    }

    /// Whether it is held up as a block, which stops strikes for as long as there is something left of it.
    pub fn blocks(&self) -> bool {
        self.weight.blocks
    }

    /// Whether it can't be used for a moment because its parry met nothing.
    pub fn missed(&self) -> bool {
        !self.weight.reels && self.weight.bare > 0
    }

    /// Whether it flies at somebody. Without the energy for that, a lunge is struck from where the mech stands.
    pub fn lunging(&self) -> bool {
        self.strike == Some(Strike::Lunge) && self.windup == 0 && self.flight != Flight::Stands
    }

    /// The velocity with which a sweep carries the mech in, if it does.
    pub fn steps_in(&self) -> Option<Vec3Fp> {
        (self.strike == Some(Strike::Sweep) && self.windup == 0 && self.step > 0).then(|| self.way.scaled(self.step))
    }

    pub(crate) fn end_strike(&mut self) {
        (self.strike, self.windup, self.left, self.target, self.way) = (None, 0, 0, None, Vec3Fp::ZERO);
        (self.step, self.flight) = (Fp::ZERO, Flight::Free);
        (self.weight.heavy, self.weight.loose, self.weight.held, self.weight.parries) = (false, false, 0, 0);
        self.cut.clear();
    }
}

/// How far the blade reaches past the mech in a lunge.
const LUNGE_CUTS: Fp = fp_int(6);
/// So near that it doesn't matter which way the mech faces.
const ALL_ROUND: Fp = fp_int(9);
/// How far from an enemy's side a sweep plants the mech.
const TOE_TO_TOE: Fp = fp_int(9);

/// Makes a mech's numbers into those it has with its armor open.
pub(crate) fn unshackle(body: &mut Tuning, game: &Tuning) {
    let faster = game.blade_speed / 100;
    for value in [
        &mut body.walk_speed,
        &mut body.boost_speed,
        &mut body.boost_accel,
        &mut body.air_accel,
        &mut body.climb_speed,
        &mut body.climb_accel,
        &mut body.space_accel,
        &mut body.turn_speed,
    ] {
        *value = mul(*value, faster);
    }
    let harder = game.blade_quick / 100;
    for value in [&mut body.quick_speed, &mut body.quick_accel, &mut body.dash_speed, &mut body.dash_turn, &mut body.dash_reverse]
    {
        *value = mul(*value, harder);
    }
    body.quick_cooldown = mul(body.quick_cooldown, game.blade_quick_wait / 100);
    for value in [&mut body.quick_cost, &mut body.dash_drain] {
        *value = mul(*value, game.blade_quick_cost / 100);
    }
}

impl Mech {
    /// Whether a press would draw the blade.
    pub fn blade_ready(&self, tuning: &Tuning) -> bool {
        self.blade.stance == Stance::Guns
            && self.blade.heat <= tuning.blade_ready / 100
            && self.stagger_ticks == 0
            && !self.fed()
            && !self.lost.right
    }
}

impl World {
    /// In a duel of nothing but blades the rival winds up for longer, or nobody could answer it. Where a strike can be parried it
    /// gives a warning as it is, and only a mission asks for more.
    pub(crate) fn slow_the_rival(&mut self) {
        if (self.is_down_to_blades() || self.sabers && !self.tuning.parries())
            && let Some(rig) = self.rigs.get_mut(1)
        {
            rig.body.lunge_windup = rig.body.lunge_windup.max(self.tuning.duel_windup);
            rig.body.sweep_windup = rig.body.sweep_windup.max(self.tuning.duel_windup * 3 / 4);
        }
    }

    /// Whether a blade that is out stays out here, however long it burns.
    pub(crate) fn blades_last(&self) -> bool {
        // One that has a station to cut doesn't go out before that is done.
        self.tuning.blade_endless > 0 || self.blades_only() || self.rend().is_some()
    }

    /// Takes this share of a whole blade's heat off it, and does nothing to one that isn't burning.
    pub fn cool_blade(&mut self, index: usize, share: Fp) {
        let blade = &mut self.mechs[index].blade;
        if blade.lit() {
            blade.heat = (blade.heat - share).max(Fp::ZERO);
        }
    }

    /// The great shot at the end of a mission takes the right hand, so there is no blade in it then.
    pub fn needs_its_hand(&self, index: usize) -> bool {
        index == 0 && (self.has_great_shot() || self.is_seated())
    }

    /// Everything about one mech's blade in one tick. `before` is where each unit was.
    pub(crate) fn run_blade(&mut self, index: usize, pressed: bool, input: Input, before: &[Vec3Fp]) {
        let tuning = self.rigs[index].body;
        let needs_hand = self.needs_its_hand(index);
        let never_out = self.blades_only() && !self.is_powered_down();
        let endless = self.blades_last();
        self.run_parry(index, input);
        self.run_block(index, input);
        let mech = &mut self.mechs[index];
        let ready = mech.blade_ready(&tuning) && !needs_hand;
        let staggered = mech.stagger_ticks > 0;
        let part = |seconds: Fp| Fp::ONE / i32::from(ticks(seconds).max(1));
        let blade = &mut mech.blade;
        blade.wait = blade.wait.saturating_sub(1);
        blade.shift = blade.shift.saturating_sub(1);
        blade.weight.bare = blade.weight.bare.saturating_sub(1);
        if never_out {
            // Whatever knocked it out of the mech's hand, it is back.
            (blade.stance, blade.shift) = (Stance::Drawn, 0);
        }
        let pressed = pressed && !never_out;
        if blade.reels > 0 {
            blade.reels -= 1;
            if blade.reels == 0 && (endless || tuning.opens_strikers() && blade.lit()) {
                blade.heat = if endless { Fp::ZERO } else { blade.heat };
                self.tell(index, EventKind::BladeLit);
            }
        }
        let mech = &mut self.mechs[index];
        let blade = &mut mech.blade;
        match blade.stance {
            Stance::Guns => {
                blade.heat = (blade.heat - part(tuning.blade_cool)).max(Fp::ZERO);
                if pressed && ready {
                    self.draw_blade(index);
                }
            }
            // A stagger knocks it out of the mech's hand.
            Stance::Drawing if staggered => self.stow_blade(index, tuning.blade_stow, false),
            Stance::Drawing if blade.shift == 0 => {
                blade.stance = Stance::Drawn;
                blade.wait = 0;
                mech.energy = (mech.energy + mul(tuning.energy_max, tuning.blade_fill / 100)).min(tuning.energy_max);
                mech.burnout &= mech.energy < mul(tuning.energy_max, tuning.burnout_until / 100);
                self.tell(index, EventKind::BladeLit);
            }
            Stance::Drawing => {
                self.asked_for(index, input);
            }
            Stance::Drawn => {
                if !endless {
                    blade.heat = (blade.heat + part(tuning.blade_time)).min(Fp::ONE);
                } else if blade.rest > 0 {
                    blade.rest -= 1;
                } else if blade.reels == 0 {
                    blade.heat = (blade.heat - part(tuning.guard_cool)).max(Fp::ZERO);
                }
                if staggered {
                    blade.end_strike();
                }
                // A strike or a parry that has begun is seen through first, and so is a stagger. One that is only gathered is called off.
                blade.leaves |= pressed && !endless;
                let rips = self.ruins.rips.iter().any(|rip| usize::from(rip.by) == index);
                let free = (blade.strike.is_none() && blade.weight.parries == 0 || blade.leaves && blade.gathers()) && !rips;
                if free && blade.heat == Fp::ONE && !endless {
                    self.stow_blade(index, tuning.blade_vent, true);
                } else if free && (blade.leaves && !staggered || needs_hand) {
                    self.stow_blade(index, tuning.blade_stow, false);
                } else if !staggered {
                    self.strike_out(index, input, before);
                }
            }
            Stance::Stowing => {
                if blade.shift == 0 {
                    blade.stance = Stance::Guns;
                    self.tell(index, EventKind::BladeStowed);
                }
            }
        }
    }

    /// The guns go away: whatever they were doing ends, and what was on its way out of them is lost.
    fn draw_blade(&mut self, index: usize) {
        let tuning = self.rigs[index].body;
        let mech = &mut self.mechs[index];
        for mount in &mut mech.weapons {
            (mount.windup, mount.left) = (0, 0);
        }
        let gates = mech.gates_open();
        mech.chest = Mount { wait: mech.chest.wait, ..Mount::default() };
        // What a shield has taken stays with it: a worn one isn't mended by the blade.
        (mech.beam, mech.sights) = (None, Default::default());
        (mech.blade.stance, mech.blade.shift) = (Stance::Drawing, ticks(tuning.blade_draw).max(1));
        mech.blade.weight.stale = [tuning.parries(); 2];
        if gates {
            self.tell(index, EventKind::Gates { open: false });
        }
        self.tell(index, EventKind::BladeDrawn);
    }

    pub(crate) fn stow_blade(&mut self, index: usize, seconds: Fp, overheated: bool) {
        let blade = &mut self.mechs[index].blade;
        blade.end_strike();
        blade.leaves = false;
        (blade.stance, blade.shift) = (Stance::Stowing, ticks(seconds).max(1));
        self.tell(index, EventKind::BladeOut { overheated });
    }

    /// Begins a strike if a trigger is down, and carries on with one that has begun.
    fn strike_out(&mut self, index: usize, input: Input, before: &[Vec3Fp]) {
        let tuning = self.rigs[index].body;
        let wants = self.asked_for(index, input);
        let raised = &self.mechs[index].blade;
        let lunges = raised.strike == Some(Strike::Lunge) && raised.windup > 0;
        if tuning.parries() && lunges && wants == Some(Strike::Sweep) && self.blade_after(index).is_some() {
            // It is never too late to think better of it, and turn one aside.
            let raised = &mut self.mechs[index].blade;
            raised.end_strike();
            raised.wait = 0;
        }
        if wants == Some(Strike::Sweep) && self.can_parry(index) {
            // Whatever it still has to get over from a lunge.
            self.mechs[index].blade.wait = 0;
        }
        let wants = self.ask_early(index, wants);
        if tuning.parries() && wants == Some(Strike::Sweep) {
            return self.raise_parry(index);
        }
        let blade = &self.mechs[index].blade;
        if let (None, 0, Some(strike)) = (blade.strike, blade.wait, wants)
            && !(self.nobody_near(index, strike) && self.begin_to_rip(index))
        {
            self.wind_up(index, strike);
        }
        let mech = &mut self.mechs[index];
        let Some(strike) = mech.blade.strike else { return };
        if mech.blade.windup > 0 {
            if self.gather(index, input) {
                return;
            }
            let mech = &mut self.mechs[index];
            mech.blade.windup -= 1;
            if mech.blade.windup == 0 {
                self.swing(index, strike);
            }
            return;
        }
        mech.blade.left = mech.blade.left.saturating_sub(1);
        match strike {
            Strike::Lunge => self.steer_lunge(index),
            Strike::Sweep => {
                self.step_in(index);
                self.cut_down_shots(index);
            }
        }
        self.cut(index, strike, before);
        let past = tuning.lunge_past < 100 && self.is_past_its_prey(index);
        let mech = &mut self.mechs[index];
        if past && mech.blade.strike.is_some() {
            // Whoever it was after got out of the way, and there is nothing to fly on for.
            mech.velocity = mech.velocity.scaled(tuning.lunge_past / 100);
            mech.landing_ticks = mech.landing_ticks.max(ticks(tuning.lunge_miss));
            mech.blade.end_strike();
        } else if mech.blade.strike.is_some() && mech.blade.left == 0 {
            if strike == Strike::Lunge && mech.blade.cut.is_empty() && mech.blade.lunging() {
                // Into thin air, and for a moment it only slides.
                let slides = if mech.blade.weight.heavy { tuning.heavy_miss } else { tuning.lunge_miss };
                mech.landing_ticks = mech.landing_ticks.max(ticks(slides));
                mech.velocity = mech.velocity.scaled(Fp::lit("0.5"));
            }
            mech.blade.end_strike();
        }
    }

    /// Whether there is no enemy in front that a strike would go after.
    fn nobody_near(&self, index: usize, strike: Strike) -> bool {
        let tuning = self.rigs[index].body;
        let reach = if strike == Strike::Lunge { tuning.lunge_reach } else { tuning.sweep_reach + tuning.sweep_step };
        self.prey(index, reach).is_none_or(|target| !self.in_front(index, target))
    }

    fn wind_up(&mut self, index: usize, strike: Strike) {
        let tuning = self.rigs[index].body;
        // Whoever strikes lets go of a parry or a block, and has to press again for the next one.
        let weight = &mut self.mechs[index].blade.weight;
        (weight.parries, weight.blocks) = (0, false);
        if weight.press == Press::Raised {
            weight.press = Press::Spent;
        }
        let target = match strike {
            Strike::Lunge => self.prey(index, tuning.lunge_reach),
            Strike::Sweep if tuning.sweep_step > 0 => {
                self.prey(index, tuning.sweep_reach + tuning.sweep_step).filter(|target| self.in_front(index, *target))
            }
            Strike::Sweep => None,
        };
        let speed = self.mechs[index].velocity.length();
        // From a little over what boosting alone gives it, to a dash.
        let boosting = tuning.boost_speed + fp_int(10);
        let (windup, wait) = match strike {
            Strike::Lunge => (self.gathers_for(index, target), tuning.lunge_wait),
            Strike::Sweep => (tuning.sweep_windup, tuning.sweep_wait),
        };
        let mech = &mut self.mechs[index];
        let blade = &mut mech.blade;
        blade.strike = Some(strike);
        blade.rush = ((speed - boosting) / (tuning.quick_speed - boosting).max(fp_int(10))).clamp(Fp::ZERO, Fp::ONE);
        blade.windup = ticks(windup).max(1);
        blade.wait = ticks(wait).max(1);
        blade.target = target.map(|target| target as u8);
        self.tell(index, EventKind::BladeRaised { strike });
    }

    /// How long the wind-up of a lunge at this one is.
    fn gathers_for(&self, index: usize, target: Option<usize>) -> Fp {
        let own = &self.rigs[index].body;
        match target {
            Some(target) if self.is_cut_lightly(target) => own.cut_windup,
            Some(target) if self.tuning.parries() && self.is_thrown(target) => own.parry_answers,
            _ => self.warning(index, Strike::Lunge, target, own.lunge_windup),
        }
    }

    /// The wind-up is over.
    fn swing(&mut self, index: usize, strike: Strike) {
        /// Ticks for which a lunge cuts that goes nowhere.
        const STANDS: u16 = 6;
        let tuning = self.rigs[index].body;
        let target = self.mechs[index].blade.target.map(usize::from);
        let flight = self.flight(index, target);
        let mech = &mut self.mechs[index];
        match strike {
            Strike::Lunge if flight == Flight::Stands => {
                (mech.blade.left, mech.blade.flight) = (STANDS, flight);
                mech.blade.way = Vec3Fp::ZERO.with_flat(forward(mech.aim_yaw));
                if let Some(want) = self.way_to_prey(index) {
                    self.mechs[index].blade.way = want;
                }
            }
            Strike::Lunge => {
                (mech.blade.left, mech.blade.flight) = (ticks(tuning.lunge_time).max(1), flight);
                if flight == Flight::Paid {
                    mech.pay(mul(tuning.quick_cost, tuning.lunge_cost / 100), &tuning);
                }
                // Whoever answers at once doesn't hang there any longer.
                mech.blade.still = if tuning.parries() { 0 } else { mech.blade.still };
                // With nobody to go after, it goes where the mech looks.
                let ahead = look(mech.aim_yaw, mech.aim_pitch);
                let level = Vec3Fp::ZERO.with_flat(forward(mech.aim_yaw));
                mech.blade.way = if mech.grounded { level } else { ahead };
                // Whatever else moved it is over.
                (mech.charging, mech.charge, mech.burn_ticks, mech.burst_ticks, mech.coasting) = (false, Fp::ZERO, 0, 0, false);
                (mech.quick_ticks, mech.quick_windup, mech.dash_ticks, mech.hovering) = (0, 0, 0, false);
                if let Some(want) = self.way_to_prey(index) {
                    self.mechs[index].blade.way = want;
                }
            }
            Strike::Sweep => {
                mech.blade.left = ticks(tuning.sweep_time).max(1);
                // What stands in front of it breaks. Its reach is that of the blade and not of a blast.
                let ahead = Vec3Fp::ZERO.with_flat(forward(mech.body_yaw).scaled(tuning.sweep_reach / 2));
                let at = mech.middle() + ahead;
                self.cut_props(index, strike);
                self.blast_props(at, tuning.sweep_reach / 2 + fp_int(4), tuning.sweep_damage * 2, index, None);
                self.mechs[index].blade.way = self.way_in(index).map_or(Vec3Fp::ZERO, |(way, _)| way);
                self.step_in(index);
            }
        }
        self.tell(index, EventKind::BladeSwung { strike });
    }

    /// What would carry a lunge at this one now.
    fn flight(&self, index: usize, target: Option<usize>) -> Flight {
        let (own, mech) = (&self.rigs[index].body, &self.mechs[index]);
        let free = |target: usize| self.is_cut_lightly(target) || self.tuning.parries() && self.is_thrown(target);
        if own.lunge_cost == 0 || target.is_some_and(free) {
            Flight::Free
        } else if mech.burnout || mech.energy < mul(own.quick_cost, own.lunge_cost / 100) {
            Flight::Stands
        } else {
            Flight::Paid
        }
    }

    /// Whether this one has energy for a lunge and for getting away after it. What bots go by.
    pub(crate) fn can_spare_a_lunge(&self, index: usize, target: usize) -> bool {
        let (own, energy) = (&self.rigs[index].body, self.mechs[index].energy);
        let whole = own.quick_cost + mul(own.dash_drain, (own.lunge_time - own.quick_time).max(Fp::ZERO));
        match self.flight(index, Some(target)) {
            Flight::Free => true,
            Flight::Paid => energy >= mul(whole, own.lunge_cost / 100) + own.quick_cost,
            Flight::Stands => false,
        }
    }

    /// Whether a lunge that comes to this one is only a quick cut that ends there: a light mech, and nobody else.
    pub fn is_cut_lightly(&self, target: usize) -> bool {
        self.tuning.cut_on > 0 && self.is_troop(target)
    }

    /// Whom a strike goes after: the locked enemy if it is near enough, or else the nearest one that is.
    pub(crate) fn prey(&self, index: usize, reach: Fp) -> Option<usize> {
        let (middle, side) = (self.mechs[index].middle(), self.side(index));
        let near = |target: usize| {
            let unit = self.unit(target);
            let far = (unit.middle() - middle).length();
            let can = unit.alive && unit.side != side && far <= reach && self.in_sight(middle, unit.middle());
            // A full mech is worth going twice as far for.
            can.then_some(if self.is_mech(target) { far / 2 } else { far })
        };
        let locked = self.mechs[index].lock_target.map(usize::from).filter(|target| near(*target).is_some());
        locked.or_else(|| {
            let seen = (0..self.crowd()).filter_map(|target| Some((near(target)?, target)));
            seen.min().map(|(_, target)| target)
        })
    }

    /// The mech that this one lunges at, if that one is lunging at it at the same time.
    fn meets(&self, index: usize) -> Option<usize> {
        let target = usize::from(self.mechs[index].blade.target?);
        let other = &self.mechs.get(target)?.blade;
        (other.lunging() && other.target.map(usize::from) == Some(index)).then_some(target)
    }

    fn way_to_prey(&self, index: usize) -> Option<Vec3Fp> {
        let mech = &self.mechs[index];
        let unit = self.unit(usize::from(mech.blade.target?));
        let middle = mech.middle();
        if self.meets(index).is_some() {
            return unit.alive.then(|| (unit.middle() - middle).normalized());
        }
        unit.alive.then(|| (lead(middle, &unit, self.rigs[index].body.lunge_speed) - middle).normalized())
    }

    /// It only follows so fast: a dash to the side at the right moment gets away from it.
    fn steer_lunge(&mut self, index: usize) {
        // Two that fly at each other don't miss.
        let turn = if self.meets(index).is_some() { fp_int(4) } else { radians_per_tick(self.rigs[index].body.lunge_turn) };
        if self.mechs[index].blade.flight == Flight::Stands {
            return;
        }
        if let Some(want) = self.way_to_prey(index) {
            let blade = &mut self.mechs[index].blade;
            blade.way = blade.way.turned_toward(want, turn);
        }
    }

    /// Whether a lunge has gone by the mech that it was after without touching it.
    fn is_past_its_prey(&self, index: usize) -> bool {
        let mech = &self.mechs[index];
        let Some(target) = mech.blade.target.map(usize::from).filter(|_| mech.blade.lunging()) else { return false };
        let unit = self.unit(target);
        self.is_mech(target) && !mech.blade.weight.heavy && (unit.middle() - mech.middle()).dot(mech.blade.way) < 0
    }

    fn in_front(&self, index: usize, target: usize) -> bool {
        let mech = &self.mechs[index];
        (self.unit(target).middle() - mech.middle()).flat().dot(forward(mech.aim_yaw)) > 0
    }

    /// The way from a sweep to the one it steps toward, and how much room there is left.
    fn way_in(&self, index: usize) -> Option<(Vec3Fp, Fp)> {
        let mech = &self.mechs[index];
        let unit = self.unit(usize::from(mech.blade.target?));
        let gap = unit.middle() - mech.middle();
        // On the ground it stays there: the blade is long enough for whoever hangs right over it.
        let gap = if mech.grounded { Vec3Fp::ZERO.with_flat(gap.flat()) } else { gap };
        unit.alive.then(|| (gap.normalized(), gap.length() - unit.size.radius - TOE_TO_TOE))
    }

    /// A sweep carries the mech toward an enemy, and slows down in front of them and not in them.
    fn step_in(&mut self, index: usize) {
        let tuning = self.rigs[index].body;
        let Some((want, room)) = self.way_in(index) else {
            self.mechs[index].blade.step = Fp::ZERO;
            return;
        };
        let mech = &mut self.mechs[index];
        mech.blade.way = mech.blade.way.turned_toward(want, radians_per_tick(tuning.lunge_turn));
        // Whoever comes in faster than that keeps the speed until they are there.
        let speed = tuning.sweep_speed.max(mech.velocity.dot(mech.blade.way));
        // More room than that changes nothing, and times 15 it may be more than a number holds.
        let room = room.clamp(Fp::ZERO, speed.max(Fp::ZERO));
        mech.blade.step = speed.min(room * 15);
    }

    /// Whom the blade goes into in this tick.
    fn cut(&mut self, index: usize, strike: Strike, before: &[Vec3Fp]) {
        self.cut_props(index, strike);
        let tuning = self.rigs[index].body;
        let heavy = self.mechs[index].blade.weight.heavy;
        let (reach, damage, impact, push, arc) = match strike {
            Strike::Lunge => (
                if self.mechs[index].blade.flight == Flight::Stands {
                    tuning.lunge_stands
                } else if self.meets(index).is_some() {
                    LUNGE_CUTS * 2
                } else {
                    LUNGE_CUTS
                },
                if heavy { tuning.heavy_damage } else { tuning.lunge_damage },
                if heavy { tuning.heavy_impact } else { tuning.lunge_impact },
                tuning.lunge_push,
                fp_int(200),
            ),
            Strike::Sweep => (tuning.sweep_reach, tuning.sweep_damage, tuning.sweep_impact, tuning.sweep_push, tuning.sweep_arc),
        };
        let damage = mul(damage, Fp::ONE + mul(self.mechs[index].blade.rush, tuning.blade_rush / 100));
        let (edge, _) = cos_sin(crate::combat::degrees(arc / 2) as u16);
        let side = self.side(index);
        for victim in 0..self.crowd() {
            let unit = self.unit(victim);
            if unit.side == side || !unit.alive || self.mechs[index].blade.cut.contains(&(victim as u8)) {
                continue;
            }
            let mech = &self.mechs[index];
            // The way one has gone past the other in this tick, so that no speed is too high to connect.
            let from = before[index] + Vec3Fp::up(fp_int(10)) - before[victim];
            let way = (mech.position - before[index]) - (unit.position - before[victim]);
            let Some(share) = touch(from, way, unit.size, reach) else { continue };
            let gap = (unit.middle() - mech.middle()).flat();
            let facing = if strike == Strike::Lunge { mech.blade.way.flat().normalized() } else { forward(mech.body_yaw) };
            let near = gap.length() < ALL_ROUND + unit.size.radius;
            if !(near || gap.normalized().dot(facing) >= edge) || !self.in_sight(mech.middle(), unit.middle()) {
                continue;
            }
            let contact = (from + way.scaled(share)).flat();
            if self.blades_meet(index, victim, before, share) || self.parried(index, victim, strike, contact, before, share) {
                return;
            }
            let away = -contact.normalized();
            let at = edge_of(&unit, unit.middle() - Vec3Fp::ZERO.with_flat(away));
            self.mechs[index].blade.cut.push(victim as u8);
            let damage = self.takes_a_stroke(victim).unwrap_or(mul(damage, self.eased(index, victim, contact)));
            self.spoil(victim);
            // It is the way of the blade that throws them, more than where they stand.
            let thrown = if strike == Strike::Lunge { facing } else { away };
            self.sear(victim, index, Weapon::Blade, at, damage, impact, thrown.scaled(push));
            self.knock_off_the_line(victim);
            let ends = !self.unit(victim).alive;
            let heavy = victim < self.mechs.len() || !self.is_troop(victim);
            // A lunge at something larger doesn't stop at whoever is in its way.
            let after = self.mechs[index].blade.target.is_none_or(|target| self.is_troop(target.into()));
            let bites = strike == Strike::Lunge && after && self.is_cut_lightly(victim);
            let relief = match heavy {
                true => tuning.blade_relief,
                false if bites => tuning.cut_relief,
                false => tuning.blade_relief / 4,
            };
            self.cool_blade(index, relief / 100);
            if heavy {
                let still = ticks(tuning.blade_stop);
                if let Some(other) = self.mechs.get_mut(victim).filter(|other| other.alive()) {
                    other.blade.still = still;
                }
                self.mechs[index].blade.still = still;
            }
            if strike == Strike::Lunge {
                let mech = &mut self.mechs[index];
                if bites {
                    // It catches in them and stays there, ready for the next one.
                    mech.position = between(before[index], mech.position, share);
                    mech.velocity = mech.blade.way.scaled(tuning.cut_glide);
                    mech.blade.end_strike();
                    mech.blade.still = ticks(tuning.cut_stop);
                    mech.blade.wait = mech.blade.wait.min(mech.blade.still + ticks(tuning.cut_next));
                    return;
                }
                // It stops at them, and goes through and past only if that was the end of them. A light mech that is only in the way
                // doesn't even slow it.
                if heavy {
                    // Back to where it touched, or it would hang there on the far side.
                    mech.position = between(before[index], mech.position, share);
                    if mech.blade.flight != Flight::Stands {
                        let through = mul(tuning.lunge_speed, Fp::lit("0.3"));
                        mech.velocity = mech.blade.way.scaled(if ends { through } else { tuning.lunge_glide.min(through) });
                    }
                    mech.blade.end_strike();
                    mech.blade.wait = mech.blade.wait.min(mech.blade.still + ticks(tuning.lunge_next));
                    return;
                }
            }
        }
    }

    /// A strike that is still being gathered is lost when a blade goes into the mech, and so is an opening.
    fn spoil(&mut self, victim: usize) {
        if let Some(mech) = self.mechs.get_mut(victim) {
            if mech.blade.gathers() {
                mech.blade.end_strike();
            }
            // One opening is good for one strike.
            if self.tuning.parries() && mech.blade.is_bare() {
                (mech.stagger_ticks, mech.blade.reels) = (0, 0);
            }
            mech.blade.weight.bare = 0;
        }
    }

    /// Everything that the blade gets to and goes through.
    fn cut_props(&mut self, index: usize, strike: Strike) {
        let tuning = self.rigs[index].body;
        let mech = &self.mechs[index];
        let (middle, facing) = (mech.middle(), forward(mech.body_yaw));
        let (reach, arc, way) = match strike {
            Strike::Lunge => (LUNGE_CUTS + fp_int(6), fp_int(200), mech.velocity),
            Strike::Sweep => (tuning.sweep_reach, tuning.sweep_arc, Vec3Fp::ZERO.with_flat(facing.scaled(fp_int(40)))),
        };
        let (edge, _) = cos_sin(crate::combat::degrees(arc / 2) as u16);
        for prop in 0..self.props.len() {
            if self.props[prop].broken || !self.arena.props()[prop].kind.is_cut() {
                continue;
            }
            let gap = self.arena.props()[prop].solid.closest(middle) - middle;
            // By the axes first, because the square of a long way off would not fit.
            if gap.x.abs().max(gap.y.abs()).max(gap.z.abs()) >= reach || gap.length() >= reach {
                continue;
            }
            if gap.flat().length() < ALL_ROUND || gap.flat().normalized().dot(facing) >= edge {
                self.take_down(prop, way, index, true);
            }
        }
    }

    /// Two mechs that strike at each other cut neither: the blades catch, and throw both back.
    fn blades_meet(&mut self, index: usize, victim: usize, before: &[Vec3Fp], share: Fp) -> bool {
        let tuning = self.tuning;
        let Some(other) = self.mechs.get(victim) else { return false };
        let met = [index, victim].map(|who| between(before[who], self.mechs[who].position, share));
        let gap = met[1] - met[0];
        let faces = gap.flat().normalized().dot(forward(other.body_yaw)) < 0;
        if !other.blade.cutting() || !faces {
            return false;
        }
        let heavy = [index, victim].map(|who| self.mechs[who].blade.weight.heavy);
        if heavy[0] != heavy[1] {
            // One that has let go of a heavy strike can't be stopped by a quick one any more.
            let (by, whose, contact) = if heavy[0] { (index, victim, -gap.flat()) } else { (victim, index, gap.flat()) };
            self.catch(by, whose, Strike::Lunge, contact, before, share);
            return true;
        }
        let apart = gap.flat().normalized();
        let at = between(met[0], met[1], Fp::lit("0.5")) + Vec3Fp::up(fp_int(10));
        for ((who, way), met) in [(index, -apart), (victim, apart)].into_iter().zip(met) {
            let mech = &mut self.mechs[who];
            mech.position = met;
            // Not as far as it goes, or both would break at once.
            let hottest = Fp::lit("0.97").max(mech.blade.heat);
            let heat = if tuning.opens_strikers() { Fp::ZERO } else { tuning.clash_heat / 100 };
            mech.blade.heat = (mech.blade.heat + heat).min(hottest);
            mech.blade.rest = ticks(tuning.guard_rest);
            mech.blade.end_strike();
            mech.blade.wait = ticks(tuning.clash_wait);
            mech.blade.still = ticks(tuning.clash_lock);
            mech.velocity = mech.velocity.with_flat(way.scaled(tuning.clash_push));
        }
        self.tell(index, EventKind::Clash { with: victim, at });
        true
    }

    /// Whether this mech's blade would catch a strike from another one that stands where that one does now.
    pub fn guards(&self, me: usize, against: usize) -> bool {
        let (Some(mech), Some(other)) = (self.mechs.get(me), self.mechs.get(against)) else { return false };
        self.guards_toward(me, (other.position - mech.position).flat())
    }

    /// One that is only raised for a strike still catches another. The front is where the mech looks, which is where its player does, and not where its legs point.
    pub(crate) fn guards_toward(&self, me: usize, from: Vec2Fp) -> bool {
        let Some(mech) = self.mechs.get(me) else { return false };
        let blade = &mech.blade;
        let up = if self.tuning.parries() { blade.parries() || blade.blocks() } else { !blade.cutting() && !blade.gathers() };
        let up = up && mech.alive() && blade.lit() && mech.stagger_ticks == 0 && !blade.is_bare();
        up && self.faces(me, from)
    }

    /// Whether what comes from there comes from the front, where a blade gets to it.
    pub(crate) fn faces(&self, me: usize, from: Vec2Fp) -> bool {
        let (edge, _) = cos_sin(crate::combat::degrees(self.tuning.guard_arc / 2) as u16);
        self.tuning.guard_arc > 0 && from.normalized().dot(forward(self.mechs[me].aim_yaw)) >= edge
    }

    /// Whether an enemy near enough for a lunge has a broken guard, or none because its own strike was caught.
    pub fn open_to(&self, me: usize) -> bool {
        let (here, side, reach) = (&self.mechs[me], self.side(me), self.tuning.lunge_reach);
        self.mechs.iter().enumerate().any(|(index, mech)| {
            let near = || (mech.position - here.position).length() < reach;
            mech.blade.is_bare() && mech.alive() && self.side(index) != side && near()
        })
    }

    /// Whether a strike is on its way to this mech that its blade is going to catch.
    pub fn about_to_catch(&self, me: usize) -> bool {
        let (here, side) = (&self.mechs[me], self.side(me));
        self.mechs.iter().enumerate().any(|(index, mech)| {
            let near = || (mech.position - here.position).length() < self.tuning.sweep_reach + fp_int(6);
            let comes = match mech.blade.strike {
                Some(Strike::Lunge) => mech.blade.target == Some(me as u8),
                Some(Strike::Sweep) => near(),
                None => false,
            };
            comes && mech.alive() && self.side(index) != side && self.guards(me, index)
        })
    }

    /// How much hotter catching this strike would make a blade, as a share of all it can take.
    pub(crate) fn strain(&self, by: usize, strike: Strike) -> Fp {
        let tuning = &self.tuning;
        if tuning.parries() {
            return mul(tuning.block_lunge / 100, Fp::ONE + mul(self.mechs[by].blade.rush, tuning.blade_rush / 100));
        }
        if tuning.opens_strikers() {
            // It holds or it doesn't.
            return if self.mechs[by].blade.weight.heavy { Fp::ONE } else { Fp::ZERO };
        }
        let heat = if strike == Strike::Lunge { tuning.guard_lunge } else { tuning.guard_sweep };
        // In air that burns a blade gets too hot much sooner.
        let air = self.plunge().map_or(Fp::ZERO, |plunge| mul(plunge.heat, tuning.plunge_wears / 100));
        mul(mul(heat / 100, Fp::ONE + mul(self.mechs[by].blade.rush, tuning.blade_rush / 100)), Fp::ONE + air)
    }

    /// A blade that is up catches a strike from the front. `contact` is the way to where that comes from.
    fn parried(&mut self, index: usize, victim: usize, strike: Strike, contact: Vec2Fp, before: &[Vec3Fp], share: Fp) -> bool {
        if !self.guards_toward(victim, contact) {
            return false;
        }
        self.catch(index, victim, strike, contact, before, share);
        true
    }

    /// The blade of `victim` is in the way of a strike, and holds or doesn't.
    fn catch(&mut self, index: usize, victim: usize, strike: Strike, contact: Vec2Fp, before: &[Vec3Fp], share: Fp) {
        let tuning = self.tuning;
        let heat = self.strain(index, strike);
        // A block is a guard that is worn down by itself, and a parry opens whoever struck.
        let guard = &self.mechs[victim].blade;
        let blocks = tuning.parries() && (!guard.parries() || guard.weight.hurried);
        let weighs = tuning.opens_strikers() && !blocks;
        let breaks = match tuning.strikes() {
            Strikes::Quick => self.mechs[victim].blade.heat + heat >= Fp::ONE,
            Strikes::Heavy => heat > 0,
            Strikes::Parry => blocks && self.mechs[victim].blade.weight.worn + heat >= Fp::ONE,
        };
        // Whoever breaks a guard stays close, and can strike again before it is back.
        let (push, slide, wait) = if breaks {
            (tuning.guard_push / 3, tuning.guard_slide / 2, tuning.guard_wait / 4)
        } else {
            (tuning.guard_push, tuning.guard_slide, tuning.guard_wait)
        };
        let eased = if tuning.parries() && !blocks { tuning.parry_push / 100 } else { Fp::ONE };
        let (push, slide) = (mul(push, eased), mul(slide, eased));
        let met = [index, victim].map(|who| between(before[who], self.mechs[who].position, share));
        let at = between(met[0], met[1], Fp::lit("0.5")) + Vec3Fp::up(fp_int(10));
        let way = contact.normalized();
        for (who, met, push) in [(index, met[0], way.scaled(push)), (victim, met[1], -way.scaled(slide))] {
            let mech = &mut self.mechs[who];
            mech.position = met;
            mech.velocity = mech.velocity.with_flat(push);
            // It stops them in the middle of a dash too.
            (mech.quick_ticks, mech.quick_windup, mech.dash_ticks, mech.burn_ticks, mech.burst_ticks) = (0, 0, 0, 0, 0);
            mech.blade.still = ticks(tuning.blade_stop);
        }
        let blade = &mut self.mechs[index].blade;
        blade.end_strike();
        blade.wait = ticks(wait);
        if weighs && !breaks {
            blade.weight.bare = ticks(tuning.heavy_bare);
            blade.wait = blade.wait.max(blade.weight.bare);
        }
        if tuning.parries() && !blocks {
            for who in [index, victim] {
                self.mechs[who].blade.still = ticks(tuning.parry_stop);
            }
        }
        let blade = &mut self.mechs[victim].blade;
        blade.end_strike();
        if weighs {
            // Whoever caught it can use that at once, even if they had just raised their own.
            blade.wait = 0;
        } else if blocks {
            blade.weight.worn = (blade.weight.worn + heat).min(Fp::ONE);
            blade.weight.mends = ticks(tuning.block_rest);
        } else {
            blade.heat = (blade.heat + heat).min(Fp::ONE);
        }
        blade.rest = ticks(tuning.guard_rest);
        if tuning.parries() && !blocks {
            self.tell(victim, EventKind::Parried { by: index, at });
            self.thrown_aside(index, victim);
        } else {
            self.tell(victim, EventKind::Blocked { by: index, at });
        }
        if breaks {
            self.break_guard(victim, index);
            if weighs {
                let (damage, near) = (
                    mul(mul(tuning.heavy_damage, tuning.heavy_through / 100), self.eased(index, victim, contact)),
                    edge_of(&self.unit(victim), at),
                );
                self.sear(victim, index, Weapon::Blade, near, damage, Fp::ZERO, Vec2Fp::ZERO);
            }
        }
    }

    fn break_guard(&mut self, index: usize, by: usize) {
        let tuning = self.rigs[index].body;
        let reels = ticks(tuning.guard_broken);
        let mech = &mut self.mechs[index];
        mech.stagger(&tuning);
        mech.stagger_ticks = reels;
        mech.blade.reels = reels;
        (mech.blade.weight.blocks, mech.blade.weight.press) = (false, Press::Spent);
        // Some of it is there again as soon as the mech stands, or the next strike would break it as well.
        mech.blade.weight.worn = Fp::lit("0.5");
        self.tell(index, EventKind::GuardBroken { by });
        // One that is broken by a single strike comes back, or that would be the end of the duel. So does a block.
        if !self.blades_last() && !tuning.opens_strikers() {
            self.stow_blade(index, tuning.blade_vent, true);
        }
    }

    /// A sweep takes whatever is made of metal out of the air. Light goes on through.
    fn cut_down_shots(&mut self, index: usize) {
        let reach = self.rigs[index].body.sweep_reach;
        let (middle, side) = (self.mechs[index].middle(), self.side(index));
        let ahead = forward(self.mechs[index].body_yaw);
        let near = |at: Vec3Fp, going: Vec3Fp| {
            // Where it is now, and where it will be by the next tick.
            [at, at + going.per_tick()].into_iter().any(|at| {
                let gap = at - middle;
                gap.length() < reach && gap.flat().dot(ahead) > -ALL_ROUND
            })
        };
        let mut stopped = Vec::new();
        for (place, shot) in self.projectiles.iter().enumerate() {
            let metal =
                matches!(shot.weapon, Weapon::Missile | Weapon::Rocket | Weapon::Shell | Weapon::Cluster | Weapon::Bomblet);
            if metal && self.side(usize::from(shot.owner)) != side && near(shot.position, shot.velocity) {
                stopped.push(place);
            }
        }
        for place in stopped.into_iter().rev() {
            let shot = self.projectiles.remove(place);
            self.tell(usize::from(shot.owner), EventKind::Burst { id: shot.id, weapon: shot.weapon, at: shot.position });
        }
        for drone in 0..self.drones.len() {
            let Drone { owner, position, velocity, .. } = self.drones[drone];
            if self.side(usize::from(owner)) != side && near(position, velocity) {
                self.hurt_drone(drone, self.rigs[index].body.sweep_damage);
            }
        }
    }

    /// Whether a sweep would get to somebody, with its step.
    pub fn sweep_connects(&self, index: usize) -> bool {
        // There are none before the first tick.
        let Some(own) = self.rigs.get(index).map(|rig| &rig.body) else { return false };
        let steps = || self.prey(index, own.sweep_reach + own.sweep_step).is_some_and(|target| self.in_front(index, target));
        self.nearest_foe(index).is_some_and(|far| far <= own.sweep_reach) || steps()
    }

    /// Whom a lunge would reach that is asked for now, if everybody goes on as they do. Being near enough isn't all: whoever flees
    /// or crosses fast is gone before the blade is there.
    pub fn lunge_connects(&self, index: usize) -> Option<usize> {
        // There are none before the first tick.
        let own = &self.rigs.get(index)?.body;
        let target = self.prey(index, own.lunge_reach)?;
        let (mech, unit) = (&self.mechs[index], self.unit(target));
        let gathers = match mech.blade.strike {
            Some(Strike::Lunge) => Fp::from_num(mech.blade.windup) / 60,
            _ => self.gathers_for(index, Some(target)),
        };
        let from = mech.middle() + mech.velocity.scaled(gathers);
        let to = unit.middle() + unit.velocity.scaled(gathers);
        // As far as it gets in all that time, and the blade beyond it.
        let (time, reach) = match self.flight(index, Some(target)) {
            Flight::Stands => (Fp::ZERO, own.lunge_stands),
            _ => (own.lunge_time, LUNGE_CUTS),
        };
        let gap = to + unit.velocity.scaled(time) - from;
        let gets = mul(own.lunge_speed, time) + reach + unit.size.radius;
        (gap.length() <= gets && self.in_sight(from, to)).then_some(target)
    }

    /// How far off the nearest enemy is that this mech could see.
    pub fn nearest_foe(&self, index: usize) -> Option<Fp> {
        let (middle, side) = (self.mechs[index].middle(), self.side(index));
        let foes = self.units().filter(|(_, unit)| unit.alive && unit.side != side);
        let near = foes.filter(|(_, unit)| self.in_sight(middle, unit.middle()));
        near.map(|(_, unit)| (unit.middle() - middle).length()).min()
    }

    /// Whoever has raised a blade to lunge at this mech, or is on the way.
    pub fn blade_after(&self, me: usize) -> Option<usize> {
        self.mechs.iter().position(|mech| {
            let after = mech.blade.target == Some(me as u8);
            after && mech.blade.strike == Some(Strike::Lunge) && mech.alive()
        })
    }

    /// Whether somebody's blade is about to come down on this mech.
    pub(crate) fn about_to_be_cut(&self, me: usize) -> bool {
        /// A dash before the wind-up is nearly over doesn't help: the lunge starts out after it.
        const SOON: u16 = 3;
        let (here, side) = (&self.mechs[me], self.side(me));
        self.mechs.iter().enumerate().any(|(index, mech)| {
            let after = mech.blade.target == Some(me as u8);
            let near = || (mech.position - here.position).length() < fp_int(40);
            let strikes = mech.blade.strike.is_some() && mech.blade.windup <= SOON;
            mech.alive() && self.side(index) != side && strikes && (after || near())
        })
    }

    /// Whether this core would do nothing for a mech that has its guns away.
    pub(crate) fn core_needs_guns(&self, index: usize, kind: CoreKind) -> bool {
        kind == CoreKind::Broadside && self.mechs[index].blade.open()
    }
}

fn between(from: Vec3Fp, to: Vec3Fp, share: Fp) -> Vec3Fp {
    from + (to - from).scaled(share)
}

/// The place on the outside of a body that is nearest to `at`.
fn edge_of(unit: &Unit, at: Vec3Fp) -> Vec3Fp {
    let out = (at - unit.position).flat().normalized().scaled(unit.size.radius);
    Vec3Fp { y: at.y, ..unit.position }.with_flat(unit.position.flat() + out)
}
