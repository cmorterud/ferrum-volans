//! Drives a mech the way a person does: it looks at the world, turns its aim no faster than its
//! hands allow, and fills in the same [`Input`]. It can't do anything a player can't.

use crate::acts::Turn;
use crate::combat::Weapon;
use crate::cores::CoreKind;
use crate::duelist::Duelist;
use crate::fencer::Fencer;
use crate::greatsword::Vow;
use crate::level::Habits;
use crate::loadout::{MOUNTS, Slot};
use crate::math::{Fp, FpWide, Vec2Fp, Vec3Fp, angle_of, fp_int, mul, ticks, turn_per_tick, turn_toward, wide_mul, yaw_of};
use crate::mech::{Buttons, Input, Mech, forward};
use crate::space;
use crate::stature::Steep;
use crate::storm;
use crate::style::{Manner, Mind};
use crate::threat::loud;
use crate::tuning::Tuning;
use crate::units::Unit;
use crate::world::World;

/// Ticks out of every 150 that it stands behind a shield.
const STANDS: u16 = 65;

/// What it remembers from tick to tick. Part of the game's state: copy it along with the [`World`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bot {
    dice: u32,
    yaw: u16,
    pitch: i16,
    /// The side it is circling to, and ticks until it thinks again.
    pub(crate) strafe: i8,
    pub(crate) strafe_ticks: u16,
    /// Ticks to go on climbing.
    climb_ticks: u16,
    /// Ticks since it last saw its target.
    lost_ticks: u16,
    /// Ticks it has been pushing without getting anywhere.
    stuck_ticks: u16,
    /// Ticks until a dodge it decided on, and until it will consider another. 0 is none.
    dodge_in: u16,
    dodge_rest: u16,
    /// Ticks that it still holds the dash down for, and the way it pushes meanwhile: right and forward.
    dash_left: u16,
    /// Ticks that it holds a full charge for before it lets go.
    launch_late: u16,
    /// Whether it means to end its launch in a glide, and ticks left of the one it is in.
    goes_past: bool,
    glides: u16,
    dash_way: (i8, i8),
    /// Whom it is after in a battle, and ticks until it looks for somebody else.
    target: Option<u8>,
    target_ticks: u16,
    /// Ticks each weapon stays quiet once it is loaded, by mount.
    patience: [u16; MOUNTS],
    /// The same for the guns in its torso.
    gates_wait: u16,
    /// How readily it draws its blade, from 0 for never to 100.
    pub(crate) blade: u8,
    pub(crate) duelist: Duelist,
    pub(crate) fencer: Fencer,
    /// Ticks until it opens fire with another weapon, until it stops attacking, and until it goes on. Only on the
    /// lower levels: see [`crate::Level`].
    gap: u16,
    attack: u16,
    pub(crate) lull: u16,
    /// Ticks until it uses the reprisal it has ready, once it has one.
    nerve_in: Option<u16>,
    /// It launches to grab somebody. And while it holds them, ticks until it throws them, and then which way it takes them.
    grabs: bool,
    throws_in: u16,
    takes: i16,
    /// The ring that it has made up its mind about, and in how many ticks from now it dashes. None is not at all.
    ring: u16,
    strains_in: Option<u16>,
    /// Whether it answers the launch at it that is being wound up, and ticks until it thinks of that again.
    answers: Option<bool>,
    answer_rest: u16,
    /// Ticks that it goes on shooting at what would fall on its target, and until it thinks of that again.
    fells: u16,
    fells_rest: u16,
    /// What only an ace has on their mind.
    pub(crate) mind: Mind,
}

impl Bot {
    /// The same seed and the same game always play the same way.
    pub fn new(seed: u32, yaw: u16) -> Self {
        Self {
            dice: seed.wrapping_mul(2_654_435_769) | 1,
            yaw,
            pitch: 0,
            strafe: 1,
            strafe_ticks: 0,
            climb_ticks: 0,
            lost_ticks: 0,
            stuck_ticks: 0,
            dodge_in: 0,
            dodge_rest: 0,
            dash_left: 0,
            launch_late: 0,
            goes_past: false,
            glides: 0,
            dash_way: (0, 0),
            target: None,
            target_ticks: 0,
            patience: [40, 90, 60],
            gates_wait: 60,
            blade: 0,
            duelist: Duelist::default(),
            fencer: Fencer::default(),
            gap: 0,
            attack: 0,
            lull: 0,
            nerve_in: None,
            grabs: false,
            throws_in: 0,
            takes: 0,
            ring: 0,
            strains_in: None,
            answers: None,
            answer_rest: 0,
            fells: 0,
            fells_rest: 0,
            mind: Mind::default(),
        }
    }

    /// All the way to the side that it strafes to at the moment.
    pub(crate) fn sideways(&self) -> i8 {
        self.strafe * 127
    }

    /// Whether something is in its way that it has to get over.
    pub(crate) fn climbs_over(&self, tuning: &Tuning) -> bool {
        self.climb_ticks > rises(tuning, 20)
    }

    pub(crate) fn has_sight(&self) -> bool {
        self.lost_ticks == 0
    }

    /// Whether it hasn't seen its target for a while.
    pub(crate) fn has_lost_sight(&self) -> bool {
        self.lost_ticks > 90
    }

    /// Nothing moves it for now, whatever comes.
    pub(crate) fn stand_firm(&mut self) {
        self.settle();
        self.let_go();
        (self.dodge_in, self.dodge_rest) = (0, self.dodge_rest.max(2));
    }

    /// It stands where it wants to be, and nothing is in its way.
    pub(crate) fn settle(&mut self) {
        (self.stuck_ticks, self.climb_ticks) = (0, 0);
    }

    /// One that draws its blade this readily, from 0 for never to 100 for whenever it could.
    pub fn with_blade(self, eager: u8) -> Self {
        Self { blade: eager, ..self }
    }

    /// 0 to `most` - 1.
    pub(crate) fn roll(&mut self, most: u16) -> u16 {
        self.dice = self.dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        ((self.dice >> 16) % u32::from(most.max(1))) as u16
    }

    /// What it does this tick with the mech at `me`.
    pub fn think(&mut self, world: &World, me: usize) -> Input {
        let mech = &world.mechs[me];
        let idle = Input { yaw: self.yaw, pitch: self.pitch, ..Input::default() };
        let Some(target) = self.pick(world, me).filter(|_| mech.alive()) else {
            self.count_down();
            return idle;
        };
        self.fight(world, me, target)
    }

    fn count_down(&mut self) {
        for timer in [&mut self.strafe_ticks, &mut self.climb_ticks, &mut self.dodge_rest] {
            *timer = timer.saturating_sub(1);
        }
    }

    /// The same, against this unit and no other.
    pub fn fight(&mut self, world: &World, me: usize, target: usize) -> Input {
        self.count_down();
        if world.is_down_to_blades() {
            let input = self.fence(world, me, target);
            return world.keeps_in_the_fall(me, target, input);
        }
        // Its own mech's numbers, and the game's for how it plays.
        let tuning = &world.tuning_of(me);
        let ace = world.rival(me).map(|rival| rival.ace);
        let mut manner = Manner::of(ace, world.turn(me) == Turn::Turned, &world.tuning);
        if self.is_busy() {
            // Not coming in at all.
            manner.comes_in = world.arena.half.min(fp_int(4_000)) * 4;
        }
        let manner = &manner;
        let (moves, fights) = (tuning.bot_moves > 0 && !world.stands_there(me), tuning.bot_fights > 0 && !world.is_harmless(me));
        let habits = &manner.temper(world.level(me).habits(&world.tuning));
        let mech = &world.mechs[me];
        let foe = target;
        let target = &world.seems(me, target);
        let gap = target.middle() - mech.middle();
        let far = gap.length();
        let sight = world.in_sight(mech.middle(), target.middle());
        self.lost_ticks = if sight { 0 } else { self.lost_ticks.saturating_add(1) };

        if mech.grab.busy() {
            return self.grapple(world, me, habits);
        }
        self.look_at(target, mech, turn_per_tick(habits.aim).min(manner.steers));
        let mut input = Input { yaw: self.yaw, pitch: self.pitch, ..Input::default() };
        if moves {
            self.move_about(world, me, tuning, manner, mech, target, far, &mut input);
            if let Some(ace) = ace {
                self.play(ace, world, me, foe, far, &mut input);
            }
            self.go_for_them(world, me, foe, habits, &mut input);
            self.dodge(world, me, habits, &mut input);
            self.keep_dashing(mech, &mut input);
            keep_out_of_the_fire(world, mech, &mut input);
            leap(world, me, &mut input);
        }
        if fights && sight && far < manner.reach && !self.holds_fire(world, me) {
            self.pace(mech, habits);
            self.shoot(world, me, far, habits, &mut input);
            if self.lull == 0 {
                self.open_gates(world, me, far, manner, &mut input);
            }
            Self::spend_core(world, me, far, &mut input);
            self.strike_back(world, me, far, habits, &mut input);
        }
        if fights && !sight && world.topples() && !self.holds_fire(world, me) {
            self.bring_down(world, me, foe, habits, &mut input);
        }
        if mech.winds() {
            // The afterburner would cost it what is in the coil, and out of sight there is nothing to let it go at.
            input.buttons = input.buttons.without(Buttons::AFTERBURNER);
            if !sight {
                input.buttons = input.buttons.with(Slot::RightHand.button());
            }
        }
        if moves && fights {
            self.duel(world, me, foe, sight, habits, &mut input);
            self.answer(world, me, foe, habits, &mut input);
        }
        if world.arena.space.is_some() && moves {
            let input = space::pilot(world, me, target, sight, input);
            let input = world.keeps_in_the_fall(me, foe, input);
            return world.strikes_at_the_cutter(me, world.keeps_to_the_dark(me, world.keeps_to_the_wreck(me, input)));
        }
        let input = if moves { world.keeps_to_the_deck(me, input) } else { input };
        storm::mind_the_edge(world, mech, tuning.energy_max, input)
    }

    /// Whom to fight. In a duel that is the only other one. In a battle it is somebody near whom few of
    /// its own side are after, and it stays with them for a while.
    fn pick(&mut self, world: &World, me: usize) -> Option<usize> {
        /// Metres that another mech of its side being after somebody is worth.
        const TAKEN: Fp = fp_int(140);
        /// Metres that being a full mech is worth.
        const WORTHY: Fp = fp_int(90);
        /// And that it isn't its turn to go for somebody: only if there is nobody else.
        const SPARED: Fp = fp_int(5_000);
        const STAYS: u16 = 240;
        let mech = &world.mechs[me];
        let side = world.side(me);
        let foes = world.units().take(world.first_fixture()).filter(|(_, other)| other.alive && other.side != side);
        if world.battle.is_none() {
            return foes.min_by_key(|(_, other)| (other.position - mech.position).length_squared()).map(|(index, _)| index);
        }
        self.target_ticks = self.target_ticks.saturating_sub(1);
        let current = self.target.map(usize::from).filter(|&target| world.unit(target).alive);
        // Unless others go for that one now.
        let current = current.filter(|target| world.may_go_for(me, *target));
        if current.is_some() && self.target_ticks > 0 {
            return current;
        }
        let friends = world.mechs.iter().enumerate().filter(|(index, _)| *index != me && world.side(*index) == side);
        let taken: Vec<u8> = friends.filter_map(|(_, friend)| friend.lock_target).collect();
        let cost = |(index, other): &(usize, Unit)| {
            let after = taken.iter().filter(|target| usize::from(**target) == *index).count() as i32;
            let worthy = if world.is_mech(*index) { WORTHY } else { Fp::ZERO };
            let spared = if world.may_go_for(me, *index) { Fp::ZERO } else { SPARED };
            (other.position - mech.position).length() + TAKEN * after - worthy + spared
        };
        let best = foes.min_by_key(cost).map(|(index, _)| index);
        self.target = best.map(|index| index as u8);
        self.target_ticks = STAYS;
        best
    }

    /// Which way it looks.
    pub(crate) fn aim(&self) -> (u16, i16) {
        (self.yaw, self.pitch)
    }

    pub(crate) fn look_at(&mut self, target: &Unit, mech: &Mech, most: i32) {
        // From where the view looks from, so that the target ends up in the middle of it.
        let way = target.middle() - (mech.position + Vec3Fp::up(fp_int(20)));
        self.yaw = turn_toward(self.yaw, yaw_of(way.flat()), most);
        let pitch = i32::from(angle_of(way.flat().length(), way.y) as i16);
        self.pitch = (i32::from(self.pitch) + (pitch - i32::from(self.pitch)).clamp(-most, most)) as i16;
    }

    #[allow(clippy::too_many_arguments)]
    fn move_about(
        &mut self,
        world: &World,
        me: usize,
        tuning: &Tuning,
        manner: &Manner,
        mech: &Mech,
        target: &Unit,
        far: Fp,
        input: &mut Input,
    ) {
        let sight = self.lost_ticks == 0;
        // A scatter cannon is no use from further off.
        let close = Slot::MOUNTS.iter().any(|slot| mech.loadout.weapon(*slot) == Weapon::Scatter);
        let range = if close { manner.range.min(fp_int(75)) } else { manner.range };
        // And hammers are none at all.
        let range = if mech.loadout.weapon(Slot::RightHand) == Weapon::Hammer { fp_int(45) } else { range };
        // A storm has to be right among them.
        let storm = mech.loadout.weapon(Slot::RightHand) == Weapon::Sting;
        let range = if storm { fp_int(38) } else { range };
        // And a sword a little nearer than it goes with a blow.
        let sword = mech.loadout.weapon(Slot::RightHand) == Weapon::Greatsword;
        let range = if sword { range.min(fp_int(55)) } else { range };
        // The flying cuts of a sword fade soon, and from this far off hardly anybody gets round them.
        let cuts = mech.loadout.weapon(Slot::RightHand) == Weapon::Crescent;
        let range = if cuts { range.min(fp_int(110)) } else { range };
        if self.strafe_ticks == 0 {
            self.strafe = if self.roll(100) < manner.turns { -self.strafe } else { self.strafe };
            self.strafe_ticks = manner.keeps_on.0 + self.roll(manner.keeps_on.1);
            // Now and then it takes to the air.
            if !sword && self.roll(100) < manner.climbs && mech.energy > mul(tuning.energy_max, Fp::lit("0.6")) {
                self.climb_ticks = rises(tuning, 25 + self.roll(50));
            }
            // Or changes sides in a dash. Its aim suffers, so it doesn't do that all the time.
            let rested = mech.energy > mul(tuning.energy_max, Fp::lit("0.7")) && !mech.charging && mech.burn_ticks == 0;
            if tuning.dash_holds > 0 && rested && self.roll(100) < manner.slides {
                let ahead = if far > range { 90 } else { -60 };
                let ticks = 24 + self.roll(36);
                self.dash((self.strafe * 127, ahead), ticks);
            }
        }
        input.move_right = self.strafe * 127;
        input.move_forward = if !sight || far > range + range / 4 {
            127
        } else if far < range - range / 3 {
            -127
        } else {
            0
        };

        // Behind a shield that shuts when it stands, it stands to shoot for part of the time, and looks where it faces.
        if tuning.has_shield() && sight && mech.grounded && far < range + range / 2 && self.strafe_ticks % 150 < STANDS {
            (input.move_right, input.move_forward) = (0, 0);
            self.stuck_ticks = 0;
        }

        // Up and over what it can't get round, or after a target that is higher.
        let stands = (input.move_right, input.move_forward) == (0, 0);
        let pushed = !stands && mech.velocity.flat().length_squared() < wide_mul(fp_int(15), fp_int(15)) && !mech.charging;
        self.stuck_ticks = if pushed { self.stuck_ticks + 1 } else { 0 };
        if self.stuck_ticks > 25 {
            self.strafe = -self.strafe;
            // Bursts would keep the tank empty where the top is too far for them: it fills up first.
            let filled = tuning.dash_holds == 0 || mech.energy > tuning.energy_max / 2;
            (self.stuck_ticks, self.climb_ticks) = (0, if filled { rises(tuning, 70) } else { 0 });
        }
        // Where a tap of the thrusters is enough for that, one that only hops isn't followed.
        let higher = if tuning.dash_holds > 0 { 50 } else { 25 };
        let above = target.position.y > mech.position.y + fp_int(higher);
        if (above || self.lost_ticks > 90) && mech.energy > mul(tuning.energy_max, Fp::lit("0.55")) {
            self.climb_ticks = self.climb_ticks.max(rises(tuning, 20));
        }
        let spare = mech.energy > mul(tuning.energy_max, Fp::lit("0.25"));
        // Out of a crevasse, unless that is where the fight is.
        if mech.position.y < 0 && target.position.y > mech.position.y + fp_int(10) && spare {
            self.climb_ticks = self.climb_ticks.max(rises(tuning, 20));
        }
        // Right over or under each other they would never meet: every so often it backs out from there.
        if self.lost_ticks > 480 && self.lost_ticks % 360 < 150 {
            (input.move_forward, self.climb_ticks) = (-127, 0);
        }
        // Too steeply over or under it to shoot at: it backs out from there, and off its feet it can bend down further.
        match world.too_steep(me, target.middle() - mech.middle()).filter(|_| sight && !storm && !sword) {
            Some(Steep::Low) if mech.grounded => self.climb_ticks = self.climb_ticks.max(20),
            Some(_) => input.move_forward = -127,
            None => {}
        }
        // High enough. The tank fills up there too, so that nothing else would ever bring it down from the clouds.
        let enough = fp_int(if sight { 90 } else { 200 });
        if tuning.dash_holds > 0 && world.arena.space.is_none() && mech.position.y > target.position.y + enough {
            self.climb_ticks = 0;
        }
        // A jump takes a new press, and climbing takes a held one.
        if self.climb_ticks > 0 && spare && !(mech.grounded && world.tick.is_multiple_of(12)) {
            input.buttons = input.buttons.with(Buttons::JUMP);
        }

        // With a storm to spend, or a sword in its hands, it dashes in, a little to one side.
        let gathered = (storm || sword) && mech.weapons[Slot::RightHand.mount()].wait == 0;
        let idle = self.dash_left == 0 && self.dodge_rest == 0 && !mech.charging && mech.burn_ticks == 0;
        if gathered && sight && idle && far > range * 2 && mech.energy > mul(tuning.energy_max, Fp::lit("0.5")) {
            self.dash((self.strafe * 45, 127), 36);
        }

        // A long way off, it comes in on the afterburner.
        let ready = mech.energy > mul(tuning.energy_max, Fp::lit("0.7")) && self.dodge_rest == 0;
        let from_far = far > range + if sword { manner.comes_in.min(fp_int(140)) } else { manner.comes_in };
        if mech.charging {
            if mech.charge < Fp::ONE || mech.full_ticks < self.launch_late {
                input.buttons = input.buttons.with(Buttons::AFTERBURNER);
            } else {
                self.dash_left = 0;
            }
        } else if from_far && ready && sight && mech.burn_ticks == 0 && !mech.coasting {
            if tuning.dash_holds > 0 && self.dash_left == 0 && !mech.dashing() && mech.quick_windup == 0 {
                self.come_in(tuning);
            }
            if self.dash_left == 0 || mech.dash_ticks > 0 {
                input.buttons = input.buttons.with(Buttons::AFTERBURNER);
            }
        }
        // Somebody right in its face gets the flame of its engines, and the distance is its own again.
        // Whoever fights up close wants to be there, and stays.
        let in_my_face = tuning.dash_holds > 0 && range > 50 && far < 45 && self.dash_left == 0 && self.dodge_rest == 0;
        if in_my_face && sight && spare && !mech.charging && mech.burn_ticks == 0 && self.roll(100) < 12 {
            self.dash((self.strafe * 40, -127), 26);
            self.dodge_rest = 50;
        }
        // Close enough: break out of it to one side, or fly on past and turn round to shoot.
        self.glides = self.glides.saturating_sub(1);
        if mech.gliding && (self.glides == 0 || !sight) {
            // It takes its speed along.
            self.dash((self.strafe * 127, 60), 30);
        } else if mech.burn_ticks > 0 {
            input.move_right = 0;
            let passes = far < range + range / 2 && mech.velocity.length() > tuning.glide_from + fp_int(40);
            if self.goes_past && passes && !mech.fed() {
                self.goes_past = false;
                self.glides = 50 + self.roll(60);
                input.buttons = input.buttons.with(Buttons::AFTERBURNER);
            } else if far < range && manner.breaks_off {
                (input.move_right, input.move_forward) = (self.strafe * 127, 0);
                input.buttons = input.buttons.with(Buttons::QUICK_BOOST);
            }
        }
    }

    /// Dashes for this many ticks, pushing this way: right and forward, as on the stick. Up to the length of the
    /// burst that a dash begins with it is a tap, and longer it goes on burning. A new way bends the dash that
    /// is going on.
    pub(crate) fn dash(&mut self, way: (i8, i8), ticks: u16) {
        (self.dash_way, self.dash_left) = (way, ticks);
    }

    /// The same where a dash can't be held, which makes it a tap.
    pub(crate) fn burst(&mut self, tuning: &Tuning, way: (i8, i8), ticks: u16, input: &mut Input) {
        if tuning.dash_holds > 0 {
            self.dash(way, ticks);
        } else {
            (input.move_right, input.move_forward) = way;
            input.buttons = input.buttons.with(Buttons::QUICK_BOOST);
        }
    }

    pub(crate) fn let_go(&mut self) {
        self.dash_left = 0;
    }

    /// Makes up its mind about a launch: out of a dash or from where it stands, and let go in time or late.
    fn come_in(&mut self, tuning: &Tuning) {
        let in_time = fp_int(i32::from(self.roll(100))) < tuning.burst_bot;
        self.launch_late = if in_time { 0 } else { ticks(tuning.burst_window) + 2 + self.roll(10) };
        self.goes_past = fp_int(i32::from(self.roll(100))) < tuning.glide_bot;
        if self.roll(100) < 60 {
            // Longer than it takes to charge: the launch ends it.
            self.dash((self.strafe * 60, 127), 90);
        }
    }

    fn keep_dashing(&mut self, mech: &Mech, input: &mut Input) {
        if self.dash_left == 0 {
            return;
        }
        // Up against something, or with the tank as good as empty, it lets go.
        let stuck = mech.dash_ticks > 12 && mech.velocity.length() < 40;
        if stuck || mech.burnout || mech.dash_ticks > 0 && mech.energy < 25 {
            self.dash_left = 0;
            return;
        }
        self.dash_left -= 1;
        (input.move_right, input.move_forward) = self.dash_way;
        input.buttons = input.buttons.with(Buttons::QUICK_BOOST);
    }

    /// A dash to the side it is circling to. Some of them are held, and curve in or out to where it wants to be.
    fn dash_aside(&mut self, tuning: &Tuning, mech: &Mech, ahead: i8) {
        const TAP: u16 = 6;
        let spare = mech.energy > mul(tuning.energy_max, Fp::lit("0.4"));
        let held = spare && fp_int(i32::from(self.roll(100))) < tuning.dash_bot;
        let ticks = if held { 24 + self.roll(36) } else { TAP };
        self.dash((self.strafe * 127, if held { ahead } else { 0 }), ticks);
    }

    /// Whether it gets out of the way upward this time: a new press, and something to pay for it with.
    fn goes_up(&mut self, world: &World, me: usize) -> bool {
        let (mech, tuning) = (&world.mechs[me], &world.tuning);
        let low = mech.position.y < 120;
        let ready = tuning.dash_holds > 0 && world.arena.space.is_none() && mech.vault_rest == 0 && low;
        let spare = mech.energy > mul(world.tuning_of(me).energy_max, Fp::lit("0.4"));
        ready && spare && !mech.held.has(Buttons::JUMP) && fp_int(i32::from(self.roll(100))) < tuning.vault_bot
    }

    /// Dashes out of the way of what is about to arrive, if it notices.
    fn dodge(&mut self, world: &World, me: usize, habits: &Habits, input: &mut Input) {
        if self.dodge_in > 0 {
            self.dodge_in -= 1;
            if self.dodge_in == 0
                && let Some((one, _)) = world.comes_down_on(me)
            {
                // To the nearer side of where it falls.
                let own = one.lane.own(world.mechs[me].position.flat());
                let (way, aim) = (one.lane.way(), forward(self.yaw));
                let out = Vec2Fp::new(-way.z, way.x).scaled(if own.z < 0 { Fp::NEG_ONE } else { Fp::ONE });
                let push = |share: Fp| (share * 127).to_num::<i8>();
                self.burst(&world.tuning, (push(out.dot(Vec2Fp::new(-aim.z, aim.x))), push(out.dot(aim))), 22, input);
            } else if self.dodge_in == 0 && world.is_ringed(me) {
                // Out of the open side of the fan.
                let ahead = if self.roll(100) < 50 { 127 } else { -127 };
                self.burst(&world.tuning, (self.strafe * 30, ahead), 12, input);
            } else if self.dodge_in == 0 && self.goes_up(world, me) {
                input.buttons = input.buttons.with(Buttons::JUMP);
            } else if self.dodge_in == 0 && world.tuning.dash_holds > 0 {
                self.dash_aside(&world.tuning_of(me), &world.mechs[me], input.move_forward);
            } else if self.dodge_in == 0 {
                (input.move_right, input.move_forward) = (self.strafe * 127, 0);
                input.buttons = input.buttons.with(Buttons::QUICK_BOOST);
            }
            return;
        }
        if self.dodge_rest > 0 || world.mechs[me].burnout || !threatened(world, me) {
            return;
        }
        // One decision for everything that arrives together.
        self.dodge_rest = 40 + self.roll(25);
        if world.mechs[me].runs(CoreKind::Floodtide) {
            self.dodge_rest /= 3;
        }
        // A laser goes off so often that nobody minds every flash of one.
        let often = world.about_to_be_shot(me).is_some_and(|weapon| !loud(weapon));
        // And one that comes flying is on them before most see what it is up to.
        let often = often || world.grab_comes(me).is_some();
        if fp_int(i32::from(self.roll(100))) < habits.dodge / if often { 2 } else { 1 } {
            if world.about_to_be_swept(me) || world.reaped_at(me).is_some_and(|(stroke, now)| now && stroke.is_jumped()) {
                // There is no way round it, only over it.
                self.climb_ticks = self.climb_ticks.max(rises(&world.tuning, 26));
                return;
            }
            self.dodge_in = 1 + self.roll(7) + habits.late;
            // The way it is already going is quicker to follow, so sometimes it goes the other.
            if self.roll(100) < 40 {
                self.strafe = -self.strafe;
            }
        }
    }

    /// Opens its torso when the guns in there would hit, and nothing is on its way that would hurt more then.
    fn open_gates(&mut self, world: &World, me: usize, far: Fp, manner: &Manner, input: &mut Input) {
        const NEAR: Fp = fp_int(380);
        let mech = &world.mechs[me];
        if !mech.loadout.has_chest_guns() || mech.chest.wait > 0 || !mech.locked || far > NEAR || threatened(world, me) {
            return;
        }
        self.gates_wait = self.gates_wait.saturating_sub(1);
        // A press, so it has to have been up before.
        if self.gates_wait == 0 && !mech.held.has(Buttons::GATES) {
            input.buttons = input.buttons.with(Buttons::GATES);
            self.gates_wait = manner.gates + self.roll(60);
        }
    }

    /// Spends its core when that would do the most.
    fn spend_core(world: &World, me: usize, far: Fp, input: &mut Input) {
        let mech = &world.mechs[me];
        if !mech.core_ready() || mech.held.has(Buttons::CORE) {
            return;
        }
        let body = world.tuning_of(me);
        let now = match mech.loadout.core() {
            // To get out of the way of what a fight has become, or to stay in it.
            Some(CoreKind::Floodtide) => mech.energy < body.energy_max / 3 || (mech.locked && far < 400 && threatened(world, me)),
            Some(CoreKind::Broadside) => mech.locked && far < 350 && mech.weapons.iter().all(|mount| mount.windup == 0),
            // Its armor is worth least when there is little of it.
            Some(CoreKind::Molt) => (mech.armor < body.armor_max / 3 && far < 60) || mech.armor < body.armor_max / 5,
            None => false,
        };
        if now {
            input.buttons = input.buttons.with(Buttons::CORE);
        }
    }

    /// Lets go of a reprisal once it has somebody in front of it, near enough that not all of it can be dodged. On the
    /// lower levels it takes a while to think of it.
    fn strike_back(&mut self, world: &World, me: usize, far: Fp, habits: &Habits, input: &mut Input) {
        let mech = &world.mechs[me];
        if !mech.nerve_ready() {
            self.nerve_in = None;
            return;
        }
        let left = match self.nerve_in {
            None if habits.nerve == 0 => 0,
            None => self.roll(habits.nerve * 2) + 1,
            Some(left) => left.saturating_sub(1),
        };
        self.nerve_in = Some(left);
        if left == 0 && self.lull == 0 && mech.locked && far < Weapon::Spear.range() && !mech.held.has(Buttons::REPRISAL) {
            input.buttons = input.buttons.with(Buttons::REPRISAL);
        }
    }

    /// On the lower levels it attacks for a while and then holds its fire for a while.
    fn pace(&mut self, mech: &Mech, habits: &Habits) {
        self.gap = self.gap.saturating_sub(1);
        if habits.lull == 0 {
            (self.attack, self.lull) = (0, 0);
        } else if self.lull > 0 {
            self.lull -= 1;
        } else if mech.locked {
            if self.attack == 0 {
                self.attack = habits.attack / 2 + self.roll(habits.attack) + 1;
            }
            self.attack -= 1;
            if self.attack == 0 {
                self.lull = habits.lull / 2 + self.roll(habits.lull) + 1;
            }
        }
    }

    fn shoot(&mut self, world: &World, me: usize, far: Fp, habits: &Habits, input: &mut Input) {
        /// Ticks before it notices a shield.
        const NOTICES: u16 = 25;
        const HALF: Fp = Fp::lit("0.5");
        let mech = &world.mechs[me];
        // Whatever it fires at a shield comes back.
        let other = mech.lock_target.and_then(|target| world.mechs.get(usize::from(target)).zip(Some(usize::from(target))));
        let shut = other.is_some_and(|(other, index)| {
            other.warded(mech.position).is_some_and(|hand| {
                let whole = ticks(world.rig(index).weapons[hand.mount()].ward_time);
                other.weapons[hand.mount()].left + NOTICES < whole
            })
        });
        let steep = world.out_of_aim(me).is_some();
        // It waits for a lock: a shot without one is a guess.
        // What is on its shoulders is sworn off too.
        let sworn = world.vow(me).is_some_and(|vow| vow != Vow::Broken);
        if !sworn && mech.loadout.weapon(Slot::LeftHand) == Weapon::Brace {
            Self::brace(world, me, Slot::LeftHand, far, input);
        }
        for (index, slot) in Slot::MOUNTS.into_iter().enumerate() {
            let weapon = mech.loadout.weapon(slot);
            if weapon == Weapon::Greatsword {
                self.wield(world, me, slot, far, habits, input);
                continue;
            }
            if sworn || weapon == Weapon::Bare {
                continue;
            }
            if weapon == Weapon::Brace {
                continue;
            }
            if weapon == Weapon::Guard {
                self.cover(world, me, slot, input);
                continue;
            }
            if weapon == Weapon::Twin {
                if slot == Slot::RightHand && mech.locked && !shut && !steep && far < weapon.range() {
                    self.pull_twins(mech, other.is_some_and(|(other, _)| other.stagger_ticks > 20), habits, input);
                }
                continue;
            }
            let slow = match weapon {
                Weapon::Missile | Weapon::Rocket | Weapon::Mortar => 3,
                Weapon::Plasma | Weapon::Rotary | Weapon::Fan | Weapon::Drone => 2,
                _ => 1,
            };
            // A shield goes up when something is coming.
            let reaches = far < weapon.range() && (weapon != Weapon::Ward || threatened(world, me));
            let reaches = reaches && !(steep && weapon.points());
            if weapon == Weapon::Coil && mech.beam.is_some() {
                // Lets go when no more goes in, or when its target can't get out of the way.
                let caught = other.is_some_and(|(other, _)| other.stagger_ticks > 20) && mech.loaded(&world.rig(me)) > Some(HALF);
                if !(mech.locked && !shut && (mech.is_wound_up() || caught)) {
                    input.buttons = input.buttons.with(slot.button());
                }
                continue;
            }
            if weapon == Weapon::Swell && mech.swells() {
                // The same, but it has to be a clear shot: there is only the one.
                let full = mech.swelling(&world.rig(me));
                let caught = other.is_some_and(|(other, _)| other.stagger_ticks > 20) && full > Some(HALF);
                let sure = mech.locked && !shut && reaches && self.lull == 0 && self.lost_ticks == 0;
                if !(sure && (full == Some(Fp::ONE) || caught)) {
                    input.buttons = input.buttons.with(slot.button());
                }
                continue;
            }
            if let Some(pouring) = mech.pouring(&world.rig(me)).filter(|_| weapon == Weapon::Downpour) {
                // It fires until the barrels are nearly too hot, or its target is out of the way, and lets them cool for a while.
                let going = pouring.spin == Fp::ONE;
                let most = if going { Fp::lit("0.92") } else { Fp::lit("0.35") };
                let ready = !pouring.vents && pouring.heat < most && mech.locked && reaches && !shut;
                if self.patience[index] > 0 && !going {
                    self.patience[index] -= 1;
                } else if ready && self.lull == 0 {
                    input.buttons = input.buttons.with(slot.button());
                } else if going {
                    self.patience[index] = 20 + self.roll(habits.wait.saturating_add(1));
                }
                continue;
            }
            if weapon == Weapon::Slug {
                // One pull after another. It takes its time between them, more or less.
                let ready = mech.locked && reaches && !shut && self.lull == 0 && mech.weapons[index].wait == 0;
                if self.patience[index] > 0 {
                    self.patience[index] -= 1;
                } else if ready && !mech.held.has(slot.button()) {
                    input.buttons = input.buttons.with(slot.button());
                    self.patience[index] =
                        ticks(world.rig(me).weapons[index].shell_gap) + self.roll(habits.wait.saturating_add(1)) / 4;
                }
                continue;
            }
            if weapon == Weapon::Hammer && mech.weapons[index].windup > 0 {
                // It waits until the leap gets there, and comes nearer meanwhile.
                let ready = mech.drawn(&world.rig(me)) == Some(Fp::ONE);
                if !(ready && mech.locked && !shut && far < 115) {
                    input.buttons = input.buttons.with(slot.button());
                }
                continue;
            }
            if weapon == Weapon::Sting {
                // Nothing to aim, and so no lock to wait for: it begins on the way in, and goes on until its target is gone.
                let state = mech.weapons[index];
                let reach = world.rig(me).weapons[index].sting_reach;
                let going = state.windup > 0 || state.left > 0 && far < reach + reach / 4;
                if self.patience[index] > 0 && !going {
                    self.patience[index] -= 1;
                } else if going || state.wait == 0 && far < reach + reach / 4 {
                    input.buttons = input.buttons.with(slot.button());
                    self.patience[index] = self.roll(habits.wait.saturating_add(1));
                }
                continue;
            }
            // It keeps the trigger down on what has to be held.
            let state = mech.weapons[index];
            let busy = match mech.loadout.weapon(slot) {
                Weapon::Rotary => state.left > 0,
                Weapon::Beam | Weapon::Rail => mech.beam.is_some(),
                // Until the line is in.
                Weapon::Harpoon => mech.line.is_some_and(|line| line.to.is_some()) || state.windup > 0,
                // One cut after another, for as long as there is somebody to cut.
                Weapon::Crescent => (state.windup > 0 || state.left > 0) && mech.locked && !shut && far < 260,
                // Let go once there is something to throw back, and nothing more is coming.
                Weapon::Ward if state.left > 0 => {
                    let hand = usize::from(slot == Slot::LeftHand);
                    let full = mech.wards[hand] > if far < 150 { 200 } else { 450 };
                    !(full && mech.locked && !threatened(world, me))
                }
                _ => false,
            };
            if busy {
                input.buttons = input.buttons.with(slot.button());
                continue;
            }
            if mech.weapons[index].wait > 0 || !mech.locked || !reaches || shut {
                continue;
            }
            // A shield goes up when something comes, or not at all.
            if self.patience[index] > 0 && mech.loadout.weapon(slot) != Weapon::Ward {
                self.patience[index] -= 1;
                continue;
            }
            // One that charges sooner once it is braced is braced first, if there is room for that.
            if weapon == Weapon::Rail && input.buttons.has(Buttons::LEFT_HAND) && mech.steadied(&world.rig(me)) < 1 {
                continue;
            }
            if (self.gap > 0 || self.lull > 0) && mech.loadout.weapon(slot) != Weapon::Ward {
                continue;
            }
            input.buttons = input.buttons.with(slot.button());
            self.gap = habits.gap;
            self.patience[index] = self.roll(habits.wait.saturating_mul(2).saturating_mul(slow).max(1));
        }
    }
}

impl Bot {
    /// One twin beam after the other, and now and then both. Somebody who staggers gets both.
    fn pull_twins(&mut self, mech: &Mech, caught: bool, habits: &Habits, input: &mut Input) {
        /// How many times in a hundred it pulls both without that.
        const BOTH: u16 = 22;
        let hands = [Slot::RightHand, Slot::LeftHand];
        let ready = hands.map(|slot| mech.weapons[slot.mount()].wait == 0);
        let first = hands[0].mount();
        if mech.beam.is_some() || ready == [false; 2] {
            return;
        }
        if self.patience[first] > 0 {
            self.patience[first] -= 1;
            return;
        }
        if self.gap > 0 || self.lull > 0 {
            return;
        }
        let both = ready == [true; 2] && (caught || self.roll(100) < BOTH);
        let one = if ready[0] { hands[0] } else { hands[1] };
        for slot in hands.into_iter().filter(|slot| both || *slot == one) {
            input.buttons = input.buttons.with(slot.button());
        }
        self.gap = habits.gap;
        self.patience[first] = self.roll(habits.wait.saturating_add(1));
    }

    /// Braces for its gun while nothing comes for it: for a rifle in time for its next shot, and for a cannon while that
    /// charges.
    fn brace(world: &World, me: usize, slot: Slot, far: Fp, input: &mut Input) {
        /// Nearer than this it is better off on its feet.
        const NEAR: Fp = fp_int(130);
        let (mech, own) = (&world.mechs[me], world.rig(me).weapons[slot.mount()]);
        let gun = &mech.weapons[Slot::RightHand.mount()];
        // Once that is full it goes where it can use it.
        let fills = gun.windup == 0 && mech.swelling(&world.rig(me)).is_some_and(|full| full < 1);
        let charges = mech.loadout.weapon(Slot::RightHand) != Weapon::Swell || fills;
        // Until the shot is out, or that would be none the better for it.
        let soon = gun.wait <= ticks(own.brace_settle) + 10 || gun.windup > 0;
        if mech.locked && charges && soon && far > NEAR && !threatened(world, me) {
            input.buttons = input.buttons.with(slot.button());
        }
    }

    /// Holds a shield up while something is coming, and for a moment after that.
    fn cover(&mut self, world: &World, me: usize, slot: Slot, input: &mut Input) {
        /// Ticks that it stays up for once nothing comes any more.
        const STAYS: u16 = 24;
        let mech = &world.mechs[me];
        let mount = &mech.weapons[slot.mount()];
        let patience = &mut self.patience[slot.mount()];
        if mount.wait > 0 {
            *patience = 0;
            return;
        }
        // It lets a shot of its own go first, unless its other hand can fire from behind it.
        let own = world.rig(me).weapons[slot.mount()];
        let busy = slot.other_hand().is_some_and(|hand| mech.weapons[hand.mount()].windup > 0) || mech.beam.is_some();
        let fires = own.guard_fires == 0 && busy;
        if threatened(world, me) && !fires {
            *patience = STAYS;
        } else {
            *patience = patience.saturating_sub(1);
        }
        if *patience > 0 {
            input.buttons = input.buttons.with(slot.button());
        }
    }

    /// Which of the two blows of a greatsword reaches whoever it is after, if either does and it is time for one.
    fn wield(&mut self, world: &World, me: usize, slot: Slot, far: Fp, habits: &Habits, input: &mut Input) {
        let mech = &world.mechs[me];
        let ready = [Slot::RightHand, Slot::LeftHand].iter().all(|slot| {
            let mount = &mech.weapons[slot.mount()];
            mount.wait == 0 && mount.windup == 0 && mount.left == 0
        });
        // Both hands are on it, and the right one decides. It doesn't take a lock to swing it.
        let Some(target) = mech.lock_target.filter(|_| slot == Slot::RightHand && ready) else { return };
        let up = world.unit(usize::from(target)).position.y - mech.position.y;
        let own = world.rig(me).weapons[slot.mount()];
        // Most of those it goes for back away meanwhile.
        let comes = mul(own.sword_speed, own.sword_lunge) + own.sword_reach / 3;
        let sealed = world.vow(me).is_some_and(|vow| vow != Vow::Broken);
        let first = far < comes;
        // What goes along the ground takes somebody who stands on it, at either end.
        let second = if own.sword_kind == 2 {
            // With a lance the second one is the long run.
            far > comes * 2 / 3 && far < comes * 3
        } else if own.sword_kind == 1 {
            up.abs() < 9 && far < comes * 2 / 3
        } else {
            (up < 9 && mech.grounded || up < 24 && far < 60)
                && far < if sealed { fp_int(48) } else { own.sword_rift_reach * 9 / 10 }
        };
        if !first && !second {
            return;
        }
        let hand = Slot::RightHand.mount();
        if self.patience[hand] > 0 {
            self.patience[hand] -= 1;
        } else if self.gap == 0 && self.lull == 0 {
            let first = first && !(second && self.roll(100) < 45);
            let slot = if first { Slot::RightHand } else { Slot::LeftHand };
            input.buttons = input.buttons.with(slot.button());
            self.gap = habits.gap;
            self.patience[hand] = self.roll(habits.wait.saturating_add(1));
        }
    }
}

impl Bot {
    /// Its target hides behind something that would fall on them: it shoots at that.
    fn bring_down(&mut self, world: &World, me: usize, foe: usize, habits: &Habits, input: &mut Input) {
        self.fells = self.fells.saturating_sub(1);
        self.fells_rest = self.fells_rest.saturating_sub(1);
        if self.fells == 0 && (self.fells_rest > 0 || self.lost_ticks < 12) {
            return;
        }
        let falls = world.in_the_way(me, world.unit(foe).middle());
        if !falls.is_some_and(|(_, lane)| world.is_in_lane(foe, &lane)) {
            return;
        }
        if self.fells == 0 {
            // Once for each time that they hide there.
            self.fells_rest = 150;
            if self.roll(100) >= habits.topples {
                return;
            }
            self.fells = 120;
        }
        let mech = &world.mechs[me];
        for slot in [Slot::RightHand, Slot::LeftHand] {
            let (weapon, state) = (mech.loadout.weapon(slot), &mech.weapons[slot.mount()]);
            // What is wound up, drawn or swung is meant for somebody.
            let shoots = weapon.points() && !matches!(weapon, Weapon::Coil | Weapon::Harpoon | Weapon::Ward | Weapon::Swell);
            if shoots && (state.wait == 0 || mech.beam.is_some()) {
                input.buttons = input.buttons.with(slot.button());
            }
        }
    }
}

/// How long to hold a climb that took this long before one began with a burst.
fn rises(tuning: &Tuning, ticks: u16) -> u16 {
    if tuning.dash_holds > 0 { ticks * 2 / 5 } else { ticks }
}

/// Goes up from hot metal, from where it is about to be over it, and from a wave that is coming.
impl Bot {
    /// Launches at somebody to grab them, and stays on it then.
    fn go_for_them(&mut self, world: &World, me: usize, foe: usize, habits: &Habits, input: &mut Input) {
        /// From here on it is worth it, and up to here they are still there when it is.
        const NEAR: Fp = fp_int(110);
        const FAR: Fp = fp_int(420);
        if !world.grabs() || habits.grabs == 0 || !world.is_mech(foe) || world.is_harmless(me) {
            self.grabs = false;
            return;
        }
        let (mech, other) = (&world.mechs[me], &world.mechs[foe]);
        let gap = other.position - mech.position;
        let far = gap.length();
        let whole = world.tuning_of(me).energy_max;
        let launches = mech.burn_ticks > 0;
        if launches && self.grabs && !mech.fed() {
            // Straight on, without a dash or a glide, until it is past them.
            let past = gap.flat().dot(forward(mech.burn_yaw)) < 0;
            if past || self.lost_ticks > 20 {
                self.grabs = false;
                return;
            }
            self.dash_left = 0;
            self.goes_past = false;
            (input.move_right, input.move_forward) = (0, 127);
            input.buttons = input.buttons.without(Buttons::QUICK_BOOST).without(Buttons::AFTERBURNER).without(Buttons::JUMP);
            return;
        }
        if launches || mech.charging {
            return;
        }
        // It launches for some other reason, and may as well grab them on its way.
        if input.buttons.has(Buttons::AFTERBURNER) {
            self.grabs = self.roll(100) < habits.grabs;
            return;
        }
        self.grabs = false;
        let could = self.lost_ticks == 0
            && mech.locked
            && !mech.blade.open()
            && !mech.coasting
            && other.grab.rest == 0
            && far > NEAR
            && far < FAR
            && gap.y.abs() < 40
            && mech.energy > mul(whole, Fp::lit("0.6"))
            && self.dodge_rest == 0
            && self.dash_left == 0;
        // About every six seconds in which it could, if it always did.
        if could && self.roll(300) == 0 && self.roll(100) < habits.grabs {
            self.grabs = true;
            self.launch_late = 0;
            input.buttons = input.buttons.with(Buttons::AFTERBURNER);
        }
    }

    /// Winds up a launch of its own at somebody who winds one up at it, and stays on that then.
    fn answer(&mut self, world: &World, me: usize, foe: usize, habits: &Habits, input: &mut Input) {
        /// Nearer than this they are on it before it is off, and further off they are elsewhere by then.
        const NEAR: Fp = fp_int(110);
        const FAR: Fp = fp_int(480);
        /// Ticks that it holds a full charge for, if the other one does too. Then it goes first.
        const PATIENCE: u16 = 40;
        if !world.jousts() || !world.is_mech(foe) {
            return;
        }
        self.answer_rest = self.answer_rest.saturating_sub(1);
        let (mech, other) = (&world.mechs[me], &world.mechs[foe]);
        if mech.burn_ticks > 0 && self.answers == Some(true) {
            // Nothing gets it off that any more, until they are past each other.
            let past = (other.position - mech.position).flat().dot(forward(mech.burn_yaw)) < 0;
            if past || self.lost_ticks > 20 {
                (self.answers, self.grabs) = (None, false);
                return;
            }
            self.let_go();
            (self.dodge_in, self.goes_past) = (0, false);
            *input = Input { yaw: input.yaw, pitch: input.pitch, move_forward: 127, ..Input::default() };
            return;
        }
        if !world.dared_by(me, foe) {
            self.answers = None;
            return;
        }
        let gap = other.position - mech.position;
        let far = gap.length();
        let tuning = &world.tuning_of(me);
        let could = self.lost_ticks == 0
            && far > NEAR
            && far < FAR
            && gap.y.abs() < 70
            && mech.energy > tuning.burn_cost
            && !mech.burnout
            && mech.stagger_ticks == 0
            && !mech.coasting
            && mech.quick_ticks == 0
            && !mech.winds()
            && mech.tanks.is_none()
            && mech.blade.strike.is_none();
        let goes = match self.answers {
            Some(goes) => goes,
            None if self.answer_rest > 0 || mech.burn_ticks > 0 => false,
            None => could && self.roll(100) < habits.jousts,
        };
        self.answers = Some(goes && could);
        if !goes || !could {
            return;
        }
        self.let_go();
        self.dodge_in = 0;
        self.answer_rest = ticks(world.tuning.joust_rest) + self.roll(300);
        *input = Input { yaw: input.yaw, pitch: input.pitch, ..Input::default() };
        if other.burn_ticks == 0 && mech.full_ticks < PATIENCE {
            input.buttons = Buttons::AFTERBURNER;
        }
        self.grabs = true;
    }

    /// What it does with somebody in its hands, in somebody's hands, or in the air after that.
    fn grapple(&mut self, world: &World, me: usize, habits: &Habits) -> Input {
        let mech = &world.mechs[me];
        let grab = &mech.grab;
        self.grabs = false;
        self.settle();
        self.let_go();
        let mut input = Input { yaw: self.yaw, pitch: self.pitch, ..Input::default() };
        if let Some(grip) = world.grip(me) {
            // Once for each ring.
            let ring = grab.age.saturating_add_signed(grip.left as i16);
            if self.ring != ring || grab.age == 0 {
                self.ring = ring;
                let gets_out = self.roll(100) < habits.escapes;
                // Too early is what everybody does wrong.
                let early = if gets_out { 0 } else { 9 + self.roll(8) };
                let tries = gets_out || self.roll(100) < 50;
                self.strains_in = tries.then(|| (grip.left.max(0) as u16).saturating_sub(early));
            }
            if let Some(left) = &mut self.strains_in {
                if *left == 0 {
                    self.strains_in = None;
                    if !mech.held.has(Buttons::QUICK_BOOST) {
                        input.buttons = Buttons::QUICK_BOOST;
                    }
                    input.move_right = self.strafe * 127;
                } else if grab.still == 0 {
                    *left -= 1;
                }
            }
            return input;
        }
        if let Some(bind) = world.bind(me) {
            if grab.age == 0 {
                self.answers = None;
                let off = self.roll(habits.off * 2 + 1) as i16;
                let off = if self.roll(100) < 50 { off } else { -off };
                self.strains_in = Some(bind.whole.saturating_add_signed(off));
            }
            // What it presses now counts in the tick to come.
            if self.strains_in.is_some_and(|at| grab.age + 1 >= at) && !mech.held.has(Buttons::QUICK_BOOST) {
                self.strains_in = None;
                input.buttons = Buttons::QUICK_BOOST;
            }
            return input;
        }
        if grab.holds().is_some() {
            if grab.age == 0 {
                self.throws_in = 35 + self.roll(60);
                self.takes = self.where_to(world, me);
            }
            // It heads for something hard, and lets go in time for them to end up in it.
            let to = mech.burn_yaw.wrapping_add_signed(self.takes);
            self.yaw = turn_toward(self.yaw, to, turn_per_tick(habits.aim));
            self.pitch = 0;
            if grab.age % 12 == 11 {
                self.takes = self.where_to(world, me);
            }
            self.throws_in = self.throws_in.saturating_sub(1);
            (input.yaw, input.pitch) = (self.yaw, self.pitch);
            if self.throws_in == 0 && !mech.held.has(Buttons::RIGHT_HAND) {
                input.buttons = Buttons::RIGHT_HAND;
            }
            return input;
        }
        // Thrown: the same dash rights it, sooner or later.
        if grab.age > ticks(world.tuning.grab_tumble) && self.roll(100) < 1 + habits.escapes / 8 {
            input.buttons = Buttons::QUICK_BOOST;
            input.move_right = self.strafe * 127;
        }
        input
    }

    /// How far round from where it is headed the nearest thing is that somebody could be driven into.
    fn where_to(&self, world: &World, me: usize) -> i16 {
        /// Twelve degrees.
        const STEP: i16 = 2_185;
        const FAR: Fp = fp_int(320);
        let mech = &world.mechs[me];
        let from = mech.middle();
        let cost = |step: &i16| {
            let way = forward(mech.burn_yaw.wrapping_add_signed(step * STEP)).scaled(FAR);
            let touch = world.arena.first_touch(&world.props, from, Vec3Fp::ZERO.with_flat(way));
            let far = touch.map_or(FAR * 2, |(share, _)| mul(share, FAR));
            // Too near to turn to is no good either.
            let missed = if far < 60 && *step != 0 { FAR } else { Fp::ZERO };
            (far + missed + fp_int(i32::from(step.abs()) * 22), step.abs())
        };
        [0, 1, -1, 2, -2, 3, -3, 4, -4, 5, -5].into_iter().min_by_key(cost).unwrap_or(0) * STEP
    }
}

fn keep_out_of_the_fire(world: &World, mech: &Mech, input: &mut Input) {
    if world.arena.melts.is_empty() {
        return;
    }
    let ahead = mech.position + Vec3Fp::ZERO.with_flat(mech.velocity.flat().scaled(Fp::lit("0.35")));
    // Nearly down is as good as down.
    let lands = |at: Vec3Fp| if at.y < 9 { Vec3Fp::ZERO.with_flat(at.flat()) } else { at };
    let hot = [mech.position, ahead].into_iter().any(|at| world.is_hot(lands(at)));
    // From the ground it takes a new press.
    if hot && !(mech.grounded && world.tick.is_multiple_of(4)) {
        input.buttons = input.buttons.with(Buttons::JUMP);
    }
    // And with nothing left to fly on, the shortest way out.
    if hot && let Some(out) = world.arena.melts.iter().find_map(|melt| melt.way_out(mech.position.flat())) {
        let ahead = forward(input.yaw);
        let part = |way: Fp| mul(way, fp_int(127)).to_num::<i8>();
        input.move_forward = part(out.dot(ahead));
        input.move_right = part(out.dot(Vec2Fp::new(-ahead.z, ahead.x)));
    }
}

/// Jumps the ring of a surge, if there is one coming. Now and then it comes too late.
fn leap(world: &World, me: usize, input: &mut Input) {
    let Some(surge) = world.arena.surge else { return };
    let mech = &world.mechs[me];
    if mech.position.y > 8 || (surge.number(world.tick) + me as u32).is_multiple_of(4) {
        return;
    }
    if surge.arrives(world.tick, mech.position, mech.velocity).is_some_and(|ticks| (0..24).contains(&ticks)) {
        // A jump takes a new press, and braced for a launch it would stay down.
        let buttons = input.buttons.without(Buttons::JUMP).without(Buttons::AFTERBURNER);
        input.buttons = if mech.grounded && mech.held.has(Buttons::JUMP) { buttons } else { buttons.with(Buttons::JUMP) };
    }
}

/// Whether anything of somebody else's will reach this mech very soon if neither changes course.
pub(crate) fn threatened(world: &World, me: usize) -> bool {
    /// How soon, in seconds.
    const SOON: FpWide = FpWide::lit("0.33");
    let mech = &world.mechs[me];
    let side = world.side(me);
    crate::beam::nearly_on(world, me)
        || world.about_to_fall_on(me)
        || world.comes_down_on(me).is_some_and(|(_, left)| left < Fp::lit("0.75"))
        || crate::fixtures::nearly_on(world, me)
        || world.about_to_leap_at(me)
        || world.about_to_be_cut(me)
        || world.is_hooked(me)
        || world.grab_comes(me).is_some_and(|(_, left)| left < Fp::lit("0.35"))
        || world.about_to_be_volleyed(me)
        || world.is_ringed(me)
        || world.reaped_at(me).is_some_and(|(_, now)| now)
        || world.about_to_be_shot(me).is_some()
        || world.about_to_be_swept(me)
        || world.projectiles.iter().any(|projectile| {
            // Nobody reacts to a shot the moment it leaves the barrel, unless it glowed for half a second before that.
            let seen = if projectile.weapon == Weapon::Plasma { 2 } else { 9 };
            if world.side(usize::from(projectile.owner)) == side || projectile.age < seen {
                return false;
            }
            let from = projectile.position - mech.middle();
            let going = projectile.velocity - mech.velocity;
            let speed = going.length_squared();
            if speed < FpWide::ONE {
                return false;
            }
            let when = -from.wide_dot(going) / speed;
            when > FpWide::ZERO && when < SOON && {
                let miss = from + going.scaled(Fp::from_num(when));
                miss.length_squared() < wide_mul(fp_int(11), fp_int(11))
            }
        })
}
