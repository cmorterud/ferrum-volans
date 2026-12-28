//! A move that is decided on beforehand and then can't be changed.
//!
//! Holding the button that a tap of lets a reprisal go, with a full nerve, a mech is poised, and stays so when that is
//! let go again: it gets no orders, and its pilot decides on one dash and one attack. Whoever draws the game slows time
//! down meanwhile. The trigger of a weapon sets it off with that attack at the end, and the button for a dash without
//! any. The stick is the side that the mech leaves to, and the view is where it ends up heading, so the two of them bend
//! the way. From then on nothing that is pressed counts until it is over. The first button again calls it off, which
//! costs a part of the nerve.
//!
//! One order is all there is to it. So a copy of the world that is given it, and stepped on, shows what is going to
//! happen, to the last bit.
//!
//! All of it is behind `commit_on` in the [`Tuning`], and there is none of it without a nerve either.

use crate::blade::Stance;
use crate::combat::Weapon;
use crate::loadout::Slot;
use crate::math::{Fp, Vec2Fp, Vec3Fp, angle_of, fp_int, mul, per_tick, radians_per_tick, ticks, yaw_of};
use crate::mech::{Buttons, Input, Mech, forward, look};
use crate::space;
use crate::tell::tell_of;
use crate::tuning::Tuning;
use crate::world::{EventKind, World};

/// How far a mech is with deciding on a move, or with making it.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct Commit {
    /// Ticks for which the button has been down, while that can still turn out to be a tap.
    pub held: u16,
    /// Its pilot is deciding, and has let go of the button since that began.
    pub poised: bool,
    pub loose: bool,
    /// Ticks since it set off, and how many of them it has been braking for. 0 is not at all.
    pub age: u16,
    pub brakes: u16,
    /// The way it flies, and the way that bends to.
    pub way: Vec3Fp,
    pub toward: Vec3Fp,
    /// The trigger that it pulls at the end. None is none.
    pub attack: Buttons,
    /// Whom it goes for, and where it looks if that is nobody.
    pub target: Option<u8>,
    pub aim: (u16, i16),
}

/// The triggers that an attack can be, as they are for guns and for a blade.
const TRIGGERS: Buttons = Buttons::RIGHT_HAND.with(Buttons::LEFT_HAND).with(Buttons::SHOULDERS);
/// What sets a mech off that is poised.
const GOES: Buttons = TRIGGERS.with(Buttons::QUICK_BOOST);
/// What turns something on or off. Held down through a move, it does nothing at the end of it either.
const SWITCHES: Buttons = Buttons::BOOST
    .with(Buttons::HOVER)
    .with(Buttons::SWITCH)
    .with(Buttons::GATES)
    .with(Buttons::CORE)
    .with(Buttons::BLADE)
    .with(Buttons::REPRISAL);
/// Degrees off the middle of the view in which it finds somebody to go for, if nobody is locked.
const FINDS: Fp = fp_int(40);
/// It begins to brake this near to whom it goes for, and with a blade in its hand only this near.
const STOPS: Fp = fp_int(48);
const STOPS_TO_CUT: Fp = fp_int(26);

impl Commit {
    /// Whether it is on its way, and nothing that is pressed counts.
    pub fn under_way(&self) -> bool {
        self.age > 0
    }

    /// Whether it still burns, before it brakes.
    pub fn runs(&self) -> bool {
        self.age > 0 && self.brakes == 0
    }
}

impl Tuning {
    /// Whether there are such moves.
    pub fn commits(&self) -> bool {
        self.commit_on > 0 && self.rewards_nerve()
    }

    /// Ticks for which the trigger of this weapon has to be down before it goes off, and whether it only does once
    /// that is let go again.
    fn pull(&self, weapon: Weapon) -> (u16, bool) {
        let (seconds, lets_go) = match weapon {
            Weapon::Rotary | Weapon::Downpour => (self.rotary_windup, false),
            Weapon::Beam => (self.beam_charge, false),
            Weapon::Rail => (self.rail_charge, false),
            Weapon::Arc => (self.arc_windup, false),
            Weapon::Fan => (self.fan_windup, false),
            Weapon::Sting => (self.sting_windup, false),
            Weapon::Crescent => (self.crescent_windup, false),
            Weapon::Harpoon => (self.harpoon_windup, false),
            Weapon::Hammer => (self.hammer_draw, true),
            Weapon::Greatsword => (self.sword_windup, false),
            // For the whole way.
            Weapon::Coil | Weapon::Ward | Weapon::Guard | Weapon::Swell => (self.commit_time, true),
            weapon => (tell_of(weapon, self).map_or(Fp::ZERO, |tell| tell.windup), false),
        };
        (ticks(seconds), lets_go)
    }
}

impl World {
    /// Whether this mech could decide on a move now.
    pub fn can_commit(&self, index: usize) -> bool {
        let mech = &self.mechs[index];
        let hands = matches!(mech.blade.stance, Stance::Guns | Stance::Drawn) && mech.blade.strike.is_none();
        self.commits()
            && mech.alive()
            && mech.nerve.charge == Fp::ONE
            && !mech.striking()
            && mech.stagger_ticks == 0
            && !mech.grab.busy()
            && hands
            && mech.tanks.is_none()
            && !self.needs_its_hand(index)
    }

    /// What the mechs do with their orders: nothing while they are poised, and what they set out to do after that. Also
    /// who only tapped the button. Nothing if there are no such moves.
    pub(crate) fn hold_to_it(&mut self, inputs: &[Input]) -> Option<(Vec<Input>, Vec<bool>)> {
        if !self.commits() {
            return None;
        }
        let (mut own, mut taps) = (inputs.to_vec(), vec![false; inputs.len()]);
        for (index, input) in inputs.iter().enumerate() {
            let (can, down) = (self.can_commit(index), input.buttons.has(Buttons::REPRISAL));
            let mech = &mut self.mechs[index];
            if !mech.alive() || mech.stagger_ticks > 0 {
                mech.commit = Commit::default();
            } else if mech.commit.under_way() {
                own[index] = self.carry_on(index);
            } else if mech.commit.poised {
                let (goes, loose) = (input.buttons.0 & GOES.0 != 0, mech.commit.loose);
                mech.commit = Commit { poised: can, loose: loose || !down, ..Commit::default() };
                if can && goes {
                    self.set_off(index, *input);
                    own[index] = self.carry_on(index);
                } else if can && loose && down {
                    let left = Fp::ONE - self.tuning.commit_waste / 100;
                    (mech.commit, mech.nerve.charge) = (Commit::default(), left);
                } else if can {
                    own[index] = Input { yaw: input.yaw, pitch: input.pitch, buttons: Buttons::REPRISAL, ..Input::default() };
                }
            } else if down && mech.commit.held == 0 && !can {
                // There is nothing to wait for.
                taps[index] = !mech.held.has(Buttons::REPRISAL);
            } else if down && (mech.commit.held > 0 || !mech.held.has(Buttons::REPRISAL)) {
                mech.commit.held += 1;
                if can && mech.commit.held >= ticks(self.tuning.commit_hold) {
                    mech.commit = Commit { poised: true, ..Commit::default() };
                    self.tell(index, EventKind::Poised);
                }
            } else {
                // What it was down for already comes off the wind-up, so its spears are no later for it.
                taps[index] = mech.commit.held > 0;
            }
        }
        Some((own, taps))
    }

    fn set_off(&mut self, index: usize, input: Input) {
        let target = self.mechs[index].lock_target.filter(|target| self.unit(usize::from(*target)).alive).or_else(|| {
            self.seen_in(index, FINDS).max_by_key(|&(on, target)| (on, std::cmp::Reverse(target))).map(|(_, target)| target as u8)
        });
        let mech = &mut self.mechs[index];
        let ahead = look(input.yaw, input.pitch);
        // To the side it goes level, and ahead it goes where the view does, up and down as well.
        let part = |value: i8| Fp::from_num(value.max(-127)) / 127;
        let level = forward(input.yaw);
        let side = Vec2Fp::new(-level.z, level.x).scaled(part(input.move_right));
        let way = Vec3Fp::ZERO.with_flat(side) + ahead.scaled(part(input.move_forward));
        let way = if way == Vec3Fp::ZERO { ahead } else { way.normalized() };
        // On its feet it backs off level, however far up or down it looks.
        let flat = Vec3Fp::ZERO.with_flat(way.flat().normalized());
        let way = if mech.grounded && input.move_forward < 0 && flat != Vec3Fp::ZERO { flat } else { way };
        // What goes back goes straight back.
        let toward = if input.move_forward < 0 { way } else { ahead };
        let attack = Slot::MOUNTS.map(Slot::button).into_iter().find(|button| input.buttons.has(*button)).unwrap_or_default();
        mech.commit = Commit { age: 0, way, toward, attack, target, aim: (input.yaw, input.pitch), ..Commit::default() };
        mech.nerve.charge = Fp::ZERO;
        // Whatever else moved it is over.
        (mech.charging, mech.charge, mech.burn_ticks, mech.burst_ticks) = (false, Fp::ZERO, 0, 0);
        (mech.quick_ticks, mech.quick_windup, mech.quick_pressed, mech.dash_ticks) = (0, 0, 0, 0);
        (mech.gliding, mech.hovering, mech.climbing, mech.landing_ticks) = (false, false, false, 0);
        (mech.beam, mech.line) = (None, None);
        mech.blade.wait = 0;
        for slot in Slot::MOUNTS.into_iter().filter(|slot| attack.has(slot.button())) {
            // It is loaded, whatever it was doing.
            mech.weapons[slot.mount()] = Default::default();
        }
        self.tell(index, EventKind::Committed { way });
    }

    /// One more tick of it. Gives what its triggers and its aim do.
    fn carry_on(&mut self, index: usize) -> Input {
        let tuning = self.rigs[index].body;
        let mech = &self.mechs[index];
        let Commit { attack, target, aim, way, .. } = mech.commit;
        let blade = mech.blade.lit();
        let (pull, lets_go) = if blade {
            let strikes = if attack.has(Buttons::RIGHT_HAND) { tuning.lunge_windup } else { tuning.sweep_windup };
            (ticks(strikes), false)
        } else {
            let slot = Slot::MOUNTS.into_iter().find(|slot| attack.has(slot.button()));
            slot.map_or((0, false), |slot| self.rigs[index].weapons[slot.mount()].pull(mech.loadout.weapon(slot)))
        };
        let gap = target
            .map(|target| self.seems(index, usize::from(target)))
            .filter(|target| target.alive)
            .map(|target| target.middle() - mech.middle());
        let run = ticks(tuning.commit_time).max(1);
        let stops = if blade { STOPS_TO_CUT } else { STOPS };
        let there = gap.is_some_and(|gap| gap.length() < stops && gap.dot(way) > 0);
        let (yaw, pitch) = gap.map_or(aim, |gap| (yaw_of(gap.flat()), angle_of(gap.flat().length(), gap.y) as i16));

        let mech = &mut self.mechs[index];
        let commit = &mut mech.commit;
        commit.age += 1;
        if commit.brakes > 0 || commit.age > run || there {
            commit.brakes += 1;
        }
        // It goes off just as the way ends, or as soon after that as it can.
        let from = run.saturating_sub(pull) + 1;
        let pulls = commit.age >= from && !(lets_go && commit.age >= from + pull);
        let strikes = mech.blade.strike.is_some();
        // Held any longer it would be a heavy one.
        let pulls = pulls && !(strikes && tuning.weighs_strikes());
        if commit.brakes > ticks(tuning.commit_after) && commit.age > from + pull && !strikes {
            mech.commit = Commit::default();
            mech.coasting = true;
        }
        let buttons = if pulls { attack } else { Buttons::default() };
        Input { yaw, pitch, buttons, ..Input::default() }
    }

    /// What is held down all the while isn't pressed anew at the end of it.
    pub(crate) fn forget_presses(&mut self, inputs: &[Input]) {
        if self.commits() {
            for (mech, input) in self.mechs.iter_mut().zip(inputs) {
                mech.held = mech.held.with(Buttons(input.buttons.0 & SWITCHES.0));
            }
        }
    }
}

impl Mech {
    /// The velocity of a move that was decided on: along its way as that bends, and then it digs in.
    pub(crate) fn follow_through(&mut self, tuning: &Tuning) {
        let commit = &mut self.commit;
        if commit.brakes > 0 {
            let on = commit.way.scaled(tuning.boost_speed / 2);
            let on = if self.grounded { Vec3Fp::ZERO.with_flat(on.flat()) } else { on };
            self.velocity = space::toward(self.velocity, on, per_tick(tuning.commit_brake));
            return;
        }
        commit.way = commit.way.turned_toward(commit.toward, radians_per_tick(tuning.commit_turn));
        let mut way = commit.way;
        if self.grounded && way.y <= 0 {
            // Into the ground is along it.
            way = Vec3Fp::ZERO.with_flat(way.flat().normalized());
        }
        self.grounded &= way.y <= 0;
        self.velocity = space::toward(self.velocity, way.scaled(tuning.commit_speed), per_tick(tuning.commit_accel));
    }

    /// How hot its engines are once the run is over: a run burns as hard as they can.
    pub(crate) fn heats_up(&mut self, tuning: &Tuning) {
        if self.commit.brakes == 1 {
            self.heat = self.heat.max(mul(tuning.commit_heat, Fp::lit("0.01")));
        }
    }
}
