//! What a bot does in a battle with something to fight over, once it is sent somewhere: it goes there, and then it fights whoever
//! is around without leaving again. Who is sent where is in contest/errands.rs.

use super::{Bot, keep_out_of_the_fire, leap};
use crate::contest::{Contest, Errand, Job};
use crate::math::{Fp, Vec2Fp, Vec3Fp, fp_int, turn_per_tick};
use crate::mech::{Buttons, Input};
use crate::space;
use crate::storm;
use crate::style::Manner;
use crate::units::{Size, Unit};
use crate::world::World;

/// Somebody this near is worth stopping for on the way.
const MEETS: Fp = fp_int(150);
/// And from this far outside it is still on the way.
const NEARLY: Fp = fp_int(70);

impl Bot {
    /// What it does this tick about what it was sent to do. `target` is whom it would go for by itself.
    pub(super) fn run_errand(&mut self, world: &World, me: usize, errand: Errand, target: Option<usize>) -> Option<Input> {
        let contest = world.contest.as_ref()?;
        let mech = &world.mechs[me];
        let (at, near) = errand.place(contest, &world.tuning);
        let out = at - mech.position;
        let far = if world.arena.space.is_some() { out.length() } else { out.flat().length() };
        if errand.job == Job::Break && far < near + NEARLY {
            return Some(match next_cell(world, contest, usize::from(errand.place), mech.position) {
                Some(cell) => {
                    let input = self.fight(world, me, cell);
                    let input = stay(world, me, at, contest.field * 2 / 3, input);
                    // Whoever else it has a lock on has to wait.
                    let other = mech.lock_target.is_some_and(|target| usize::from(target) != cell);
                    if other && world.tick.is_multiple_of(8) {
                        Input { buttons: input.buttons.with(Buttons::SWITCH), ..input }
                    } else {
                        input
                    }
                }
                // It is still on its way down.
                None => self.wait_there(world, me, at, near, target),
            });
        }
        let close = |target: &usize| {
            let gap = world.unit(*target).middle() - mech.middle();
            gap.length() < MEETS && world.in_sight(mech.middle(), world.unit(*target).middle())
        };
        // Whoever goes for a gun has no time for anybody else.
        let met = target.filter(close).filter(|_| errand.job != Job::Break);
        Some(if far > near + NEARLY && met.is_none() {
            self.travel(world, me, at)
        } else {
            self.wait_there(world, me, at, near, target)
        })
    }

    /// Fights, but doesn't get far from there.
    fn wait_there(&mut self, world: &World, me: usize, at: Vec3Fp, near: Fp, target: Option<usize>) -> Input {
        let input = match target {
            Some(target) => self.fight(world, me, target),
            None => {
                self.count_down();
                Input { yaw: self.yaw, pitch: self.pitch, ..Input::default() }
            }
        };
        stay(world, me, at, near, input)
    }

    /// On the way to a place, as if somebody stood there. It still gets out of the way of what comes at it, and shoots at
    /// what it has a lock on.
    fn travel(&mut self, world: &World, me: usize, at: Vec3Fp) -> Input {
        self.count_down();
        let (mech, tuning) = (&world.mechs[me], &world.tuning_of(me));
        let ace = world.rival(me).map(|rival| rival.ace);
        // Right up to it.
        let manner = &Manner { range: fp_int(30), ..Manner::of(ace, false, &world.tuning) };
        let habits = &manner.temper(world.level(me).habits(&world.tuning));
        let there = &Unit { position: at, velocity: Vec3Fp::ZERO, side: 1 - world.side(me), size: Size::MECH, alive: true };
        let far = (there.middle() - mech.middle()).length();
        let sight = world.in_sight(mech.middle(), there.middle());
        self.lost_ticks = if sight { 0 } else { self.lost_ticks.saturating_add(1) };
        if mech.grab.busy() {
            return self.grapple(world, me, habits);
        }
        self.look_at(there, mech, turn_per_tick(habits.aim).min(manner.steers));
        let mut input = Input { yaw: self.yaw, pitch: self.pitch, ..Input::default() };
        if tuning.bot_moves == 0 || world.stands_there(me) {
            return input;
        }
        self.move_about(world, me, tuning, manner, mech, there, far, &mut input);
        self.dodge(world, me, habits, &mut input);
        self.keep_dashing(mech, &mut input);
        keep_out_of_the_fire(world, mech, &mut input);
        leap(world, me, &mut input);
        let locked = mech.lock_target.filter(|_| mech.locked).map(|target| world.unit(usize::from(target)).middle());
        if let Some(way) = locked.map(|to| to - mech.middle()).filter(|_| tuning.bot_fights > 0 && !self.holds_fire(world, me)) {
            self.pace(mech, habits);
            self.shoot(world, me, way.length(), habits, &mut input);
        }
        if world.arena.space.is_some() {
            return space::pilot(world, me, there, sight, input);
        }
        storm::mind_the_edge(world, mech, tuning.energy_max, world.keeps_to_the_deck(me, input))
    }
}

/// The cell of a gun that is the least way off, if any of them stands.
fn next_cell(world: &World, contest: &Contest, side: usize, from: Vec3Fp) -> Option<usize> {
    let cells = contest.cells(side as u8).iter().enumerate().filter(|(_, cell)| cell.standing() && !cell.shut);
    let (index, _) = cells.min_by_key(|(_, cell)| (cell.position - from).length_squared())?;
    Some(world.first_fixture() + side * crate::contest::CELLS + index)
}

/// Turns the stick back to a place once it gets too far from there, and keeps it from flying off.
fn stay(world: &World, me: usize, at: Vec3Fp, near: Fp, input: Input) -> Input {
    let mech = &world.mechs[me];
    // One that is being charged is let go by that, and goes nowhere much.
    let input = Input { buttons: input.buttons.without(Buttons::AFTERBURNER), ..input };
    let brakes = if world.arena.space.is_some() { Fp::lit("0.8") } else { Fp::lit("0.4") };
    let soon = mech.position + mech.velocity.scaled(brakes);
    let high = world.arena.space.is_none() && mech.position.y > at.y + near.min(fp_int(45));
    let input = if high { Input { buttons: input.buttons.without(Buttons::JUMP), ..input } } else { input };
    if world.arena.space.is_some() {
        // Nothing slows it down out there but itself, and a burst up takes it far over where it wants to be.
        let back = at - soon;
        let keep =
            |input: Input| if back.y < 30 { Input { buttons: input.buttons.without(Buttons::JUMP), ..input } } else { input };
        if back.length() <= near * 2 / 3 {
            return keep(input);
        }
        let input = Input { buttons: input.buttons.without(Buttons::QUICK_BOOST), ..input };
        return keep(space::steer(input, back.normalized()));
    }
    let back: Vec2Fp = (at - soon).flat();
    if back.length() <= near {
        return input;
    }
    let held = (at - mech.position).flat().length() > near;
    // Nor does it dash away from there.
    let input = if held { input } else { Input { buttons: input.buttons.without(Buttons::QUICK_BOOST), ..input } };
    storm::mind_the_edge(world, mech, world.tuning_of(me).energy_max, storm::steer(input, back))
}
