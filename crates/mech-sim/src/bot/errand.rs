//! What a bot does in a battle with something to fight over, once it is sent somewhere: it goes there, and then it fights whoever
//! is around without leaving again. Who is sent where is in contest/errands.rs.

use super::{Bot, keep_out_of_the_fire, leap};
use crate::contest::{Contest, Errand, Job};
use crate::math::{Fp, Vec2Fp, Vec3Fp, fp_int, turn_per_tick};
use crate::mech::{Buttons, Input, stick_direction};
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
                    // The cells stand on the ground, and from high over them nobody sees more than one.
                    let low = world.arena.space.is_some() || mech.position.y < at.y + fp_int(8);
                    let input = if low { input } else { Input { buttons: input.buttons.without(Buttons::JUMP), ..input } };
                    let input = if leaves(world, me, at, contest.field, input) {
                        Input { buttons: input.buttons.without(Buttons::QUICK_BOOST), ..input }
                    } else {
                        input
                    };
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
        // Whoever guards a gun goes for the one that is the nearest to it, not to itself.
        let target = if errand.job == Job::Guard { intruder(world, me, at, near + NEARLY).or(target) } else { target };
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
        // Over a storm the straight way mostly ends at an edge, and the bridges lead there too. Nobody stays on them who jumps.
        let bridges = way_over_the_decks(world, mech.position, at);
        // Only over what stands in the way.
        let blocked = mech.velocity.flat().length() < 20;
        if let Some(next) = bridges {
            input = storm::steer(input, next);
            input.buttons = input.buttons.without(Buttons::JUMP);
            if blocked {
                input = storm::climb(world, mech, input);
            }
        }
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
        let input = storm::mind_the_edge(world, mech, tuning.energy_max, world.keeps_to_the_deck(me, input));
        // Nor does it leap over an edge that it only passes by.
        let passes = bridges.is_some() && !blocked;
        if passes { Input { buttons: input.buttons.without(Buttons::JUMP), ..input } } else { input }
    }
}

/// Where the decks lead from here on the way to a place, if this is over a storm, with one of them underfoot and the place on another.
fn way_over_the_decks(world: &World, from: Vec3Fp, to: Vec3Fp) -> Option<Vec2Fp> {
    let deck = world.arena.storm.and_then(|_| world.arena.deck_under(from.flat(), from.y + fp_int(4)))?;
    let next = world.arena.next_deck(Vec3Fp::new(from.x, deck, from.z), to.flat())?;
    Some(next - from.flat()).filter(|way| way.length() > 4)
}

/// The full mech of the other side that is the nearest to a place, if one is this near.
fn intruder(world: &World, me: usize, at: Vec3Fp, near: Fp) -> Option<usize> {
    let foes = (0..world.mechs.len()).filter(|other| world.mechs[*other].alive() && world.side(*other) != world.side(me));
    let far = |other: &usize| (world.mechs[*other].position - at).length();
    foes.filter(|other| far(other) < near).min_by_key(far)
}

/// The cell of a gun that is the least way off, if any of them stands.
fn next_cell(world: &World, contest: &Contest, side: usize, from: Vec3Fp) -> Option<usize> {
    let cells = contest.cells(side as u8).iter().enumerate().filter(|(_, cell)| cell.standing() && !cell.shut);
    let (index, _) = cells.min_by_key(|(_, cell)| (cell.position - from).length_squared())?;
    Some(world.first_fixture() + side * crate::contest::CELLS + index)
}

/// Whether a dash where the stick points would end outside a field round this place.
fn leaves(world: &World, me: usize, at: Vec3Fp, field: Fp, input: Input) -> bool {
    /// How far one takes it, or nearly.
    const DASH: Fp = fp_int(45);
    let way = stick_direction(input);
    let end = world.mechs[me].position.flat() + way.scaled(DASH);
    world.arena.space.is_none() && way != Vec2Fp::ZERO && (end - at.flat()).length() > field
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
