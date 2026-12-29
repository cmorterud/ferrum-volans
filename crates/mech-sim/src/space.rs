//! Open space in place of ground: nothing falls, and whoever isn't standing on a wreck flies.
//!
//! The stick pushes the way the mech looks, up and down included. The button that climbs does here what it does
//! over ground: a burst straight up, and a fast climb for as long as it is held. The one that hovers pushes gently
//! down. The mech always stays upright, so up is up for everybody. Flying is as good as free, but what has got going
//! keeps going: letting go only slows it gently, and a heavy mech takes longer over every change. Bursts up, quick
//! boosts and the afterburner cost what they always do, and what is left of a burst up goes soon, so that a tap is a
//! step up of a known height.
//!
//! On the deck of a wreck that floats level it stands, walks and skates as on any ground.
//!
//! y still begins at 0: play is between there and the arena's ceiling, with nothing under it.

use crate::arena::Arena;
use crate::math::{Fp, Vec2Fp, Vec3Fp, approach, fp_int, mul, per_tick, wide_mul};
use crate::mech::{self, Buttons, Input, Mech, look, stick_direction};
use crate::props::PropState;
use crate::tuning::Tuning;
use crate::units::{Size, Unit};
use crate::world::{EventKind, World};

/// Where play ends, and how that is felt.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Space {
    /// So far from every edge of play, a mech that goes on outward is slowed, down to nothing at the edge itself.
    pub edge: Fp,
}

/// Nothing goes faster than this.
const FASTEST: Fp = fp_int(420);
/// How hard the edge pushes back.
const PUSH: Fp = fp_int(60);
/// A body going round something keeps this far off it.
const ROOM: Fp = fp_int(26);

impl Space {
    /// How far a place is into the edge, from 0 to 1.
    pub fn at_the_edge(&self, arena: &Arena, at: Vec3Fp) -> Fp {
        let middle = arena.ceiling / 2;
        let in_x = arena.half - at.x.abs().max(at.z.abs());
        let in_y = middle - (at.y - middle).abs();
        (Fp::ONE - in_x.min(in_y) / self.edge).clamp(Fp::ZERO, Fp::ONE)
    }

    /// Slows what is on its way out.
    fn hold(&self, arena: &Arena, at: &mut Vec3Fp, velocity: &mut Vec3Fp) {
        let hold = |at: &mut Fp, speed: &mut Fp, least: Fp, most: Fp| {
            for (inside, out) in [(most - *at, Fp::ONE), (*at - least, Fp::NEG_ONE)] {
                if inside < self.edge {
                    let left = (inside / self.edge).max(Fp::ZERO);
                    let outward = (*speed * out).min(mul(FASTEST, left)) - per_tick(mul(PUSH, Fp::ONE - left));
                    *speed = outward * out;
                }
            }
            *at = (*at).clamp(least, most);
        };
        hold(&mut at.x, &mut velocity.x, -arena.half, arena.half);
        hold(&mut at.y, &mut velocity.y, Fp::ZERO, arena.ceiling);
        hold(&mut at.z, &mut velocity.z, -arena.half, arena.half);
    }
}

impl Arena {
    /// Keeps a body that has just moved out of the wrecks and inside the edges, if this is open space.
    pub(crate) fn keep_clear(&self, size: Size, at: &mut Vec3Fp, velocity: &mut Vec3Fp) {
        let Some(space) = &self.space else { return };
        // Twice, so that being pushed off one into another settles.
        for _ in 0..2 {
            self.tilted().for_each(|hulk| hulk.push_out(size, at, velocity));
        }
        space.hold(self, at, velocity);
    }

    /// Whether there is nothing within `room` of a place in open space.
    pub(crate) fn is_open(&self, at: Vec3Fp, room: Fp) -> bool {
        let far = |solid: &crate::Solid| {
            let gap = solid.closest(at) - at;
            gap.x.abs().max(gap.y.abs()).max(gap.z.abs()) >= room || gap.length_squared() >= wide_mul(room, room)
        };
        let whole = vec![PropState::default(); self.props().len()];
        self.standing(&whole).all(|(solid, _)| far(solid)) && !self.tilted().any(|hulk| hulk.is_near(at, room))
    }

    /// Where to fly to next on the way from one place to another: there, if nothing big stands in between, and
    /// otherwise past the side of what does.
    pub(crate) fn way_round(&self, from: Vec3Fp, to: Vec3Fp) -> Vec3Fp {
        let way = to - from;
        let solids = self.solids.iter().map(|solid| (solid.first_touch(from, way), solid.middle(), solid.max - solid.middle()));
        let solids = solids.filter_map(|(share, middle, half)| Some((share?, middle, half.length())));
        let hulks = self.tilted().filter_map(|hulk| Some((hulk.first_touch(from, way)?, hulk.middle, hulk.reach)));
        let Some((_, middle, reach)) = solids.chain(hulks).min_by_key(|(share, ..)| *share) else { return to };
        // Eight ways past it, across the line to the goal.
        let ahead = way.normalized();
        let side = Vec2Fp::new(-ahead.z, ahead.x);
        let side = if side == Vec2Fp::ZERO { Vec2Fp::new(Fp::ONE, Fp::ZERO) } else { side.normalized() };
        let side = Vec3Fp::ZERO.with_flat(side);
        let up = cross(side, ahead);
        const SLANT: Fp = Fp::lit("0.7071");
        let slant = |a: Vec3Fp, b: Vec3Fp| (a + b).scaled(SLANT);
        let ways = [side, up, slant(side, up), slant(side, -up)];
        let open = self.half - fp_int(40);
        let places = ways.into_iter().flat_map(|way| [way, -way]).map(|way| {
            let at = middle + way.scaled(reach + ROOM);
            let inside = at.y.clamp(fp_int(30), self.ceiling - fp_int(40));
            Vec3Fp::new(at.x.clamp(-open, open), inside, at.z.clamp(-open, open))
        });
        let cost = |at: &Vec3Fp| {
            let blocked = |from: Vec3Fp, to: Vec3Fp| self.tilted().any(|hulk| hulk.first_touch(from, to - from).is_some());
            let shut = if blocked(from, *at) { fp_int(900) } else { Fp::ZERO };
            (*at - from).length() + (to - *at).length() + shut
        };
        places.min_by_key(cost).unwrap_or(to)
    }

    /// The way a body in open space should go to get to `goal`, round what is close in front of it. `hand` makes
    /// different ones choose different ways round.
    pub(crate) fn feel_ahead(&self, states: &[PropState], from: Vec3Fp, goal: Vec3Fp, feeler: Fp, hand: usize) -> Vec3Fp {
        let way = (goal - from).normalized();
        let clear = |way: &Vec3Fp| self.first_touch_nearby(states, from, way.scaled(feeler)).is_none();
        if way == Vec3Fp::ZERO || clear(&way) {
            return way;
        }
        let side = Vec2Fp::new(-way.z, way.x);
        let side = if side == Vec2Fp::ZERO { Vec2Fp::new(Fp::ONE, Fp::ZERO) } else { side.normalized() };
        let side = Vec3Fp::ZERO.with_flat(side);
        let sides = [side, cross(side, way), -side, -cross(side, way)];
        // Off the straight way by 35, 70 and 100 degrees, as its cosine and sine.
        const OFF: [(Fp, Fp); 3] =
            [(Fp::lit("0.82"), Fp::lit("0.57")), (Fp::lit("0.34"), Fp::lit("0.94")), (Fp::lit("-0.17"), Fp::lit("0.98"))];
        for (ahead, off) in OFF {
            let tries = (0..4).map(|turn| way.scaled(ahead) + sides[(turn + hand) % 4].scaled(off));
            if let Some(found) = tries.into_iter().find(clear) {
                return found;
            }
        }
        -way
    }
}

pub(crate) fn cross(a: Vec3Fp, b: Vec3Fp) -> Vec3Fp {
    let part = |a: Fp, b: Fp, c: Fp, d: Fp| mul(a, b) - mul(c, d);
    Vec3Fp::new(part(a.y, b.z, a.z, b.y), part(a.z, b.x, a.x, b.z), part(a.x, b.y, a.y, b.x))
}

/// Which way a mech that flies is told to go, no longer than 1.
pub(crate) fn push(input: Input, tuning: &Tuning) -> Vec3Fp {
    let part = |value: i8| Fp::from_bits(i32::from(value.max(-127)) * 65_536 / 127);
    let side = stick_direction(Input { move_forward: 0, ..input });
    let held = |button| Fp::from_num(u8::from(input.buttons.has(button)));
    let rise = (held(Buttons::JUMP) - held(Buttons::HOVER)) * (tuning.climb_speed / tuning.boost_speed).min(Fp::ONE);
    let way = look(input.yaw, input.pitch).scaled(part(input.move_forward)) + Vec3Fp::up(rise).with_flat(side);
    if way.length_squared() > 1 { way.normalized() } else { way }
}

/// The sticks and buttons that push a mech `way`, however it looks.
pub(crate) fn steer(mut input: Input, way: Vec3Fp) -> Input {
    let ahead = look(input.yaw, input.pitch);
    let flat = mech::forward(input.yaw);
    let right = Vec2Fp::new(-flat.z, flat.x);
    // As far ahead as it takes to cover the level part, and the buttons for what is left up or down.
    let level = ahead.flat().length().max(Fp::lit("0.3"));
    let forward = (way.flat().dot(flat) / level).clamp(Fp::NEG_ONE, Fp::ONE);
    let rise = way.y - mul(forward, ahead.y);
    let stick = |share: Fp| (share.clamp(Fp::NEG_ONE, Fp::ONE) * 127).to_num::<i32>() as i8;
    (input.move_right, input.move_forward) = (stick(way.flat().dot(right)), stick(forward));
    input.buttons = input.buttons.without(Buttons::JUMP).without(Buttons::HOVER);
    if rise.abs() > Fp::lit("0.2") {
        input.buttons = input.buttons.with(if rise > 0 { Buttons::JUMP } else { Buttons::HOVER });
    }
    input
}

/// Flies a bot's mech round what is in its way, and makes use of up and down. `input` is what it wanted to
/// do, and `sees` whether it sees its target.
pub(crate) fn pilot(world: &World, me: usize, target: &Unit, sees: bool, mut input: Input) -> Input {
    /// How far ahead it looks. No more than a square of the arena's grid.
    const AHEAD: Fp = fp_int(60);
    let (arena, mech) = (&*world.arena, &world.mechs[me]);
    let Some(space) = &arena.space else { return input };
    if mech.burn_ticks > 0 {
        return input;
    }
    let tuning = &world.tuning;
    // It thinks of climbing only. Down is as good, and it leaves its height to the fight. But up is twice as fast, and
    // so that they don't all end up at the top it only goes there from the lower half.
    let beat = world.tick / 90 + me as u32 * 3;
    let high = mech.position.y > arena.ceiling / 2;
    if input.buttons.has(Buttons::JUMP) && (high || beat.is_multiple_of(2)) {
        input.buttons = input.buttons.without(Buttons::JUMP).with(Buttons::HOVER);
    }
    // So is a dodge that goes up or down as well as aside.
    if input.buttons.has(Buttons::QUICK_BOOST) {
        // One that is held keeps to its way for a while.
        let turn = if tuning.dash_holds > 0 { world.tick / 45 + me as u32 } else { world.tick };
        let which = [Buttons::JUMP, Buttons::HOVER, Buttons::default()][(turn % 3) as usize];
        input.buttons = input.buttons.without(Buttons::JUMP).without(Buttons::HOVER).with(which);
        if mech.dash_ticks == 0 {
            return input;
        }
    }
    let from = mech.middle();
    if !sees {
        let next = arena.way_round(from, target.middle());
        let way = arena.feel_ahead(&world.props, from, next, AHEAD, me);
        return steer(input, way);
    }
    let want = push(input, tuning);
    if want == Vec3Fp::ZERO {
        return input;
    }
    if space.at_the_edge(arena, mech.position) > Fp::lit("0.3") {
        // Back in, whatever else it had in mind.
        let middle = Vec3Fp::up(arena.ceiling / 2);
        return steer(input, (middle - from).normalized());
    }
    let way = arena.feel_ahead(&world.props, from, from + want.scaled(AHEAD), AHEAD, me);
    if (way - want.normalized()).length_squared() < Fp::lit("0.01") {
        return input;
    }
    // A burst up is for going over something, and not for each small bend round it: it throws the aim off.
    let bursts = input.buttons.has(Buttons::JUMP) || way.y > Fp::lit("0.7");
    let round = steer(input, way);
    if bursts { round } else { Input { buttons: round.buttons.without(Buttons::JUMP), ..round } }
}

impl Mech {
    /// Moves a mech that flies in open space: thrust in any direction, and nothing that pulls it down. `push` is the
    /// way that `input` tells it to go.
    pub(crate) fn drift(&mut self, push: Vec3Fp, input: Input, tuning: &Tuning, event: &mut impl FnMut(EventKind)) {
        (self.hovering, self.climbing, self.ledge_grace) = (false, false, 0);
        if self.quick_ticks > 0 || self.dash_ticks > 0 {
            self.burst_up(tuning, event);
            let going = self.velocity;
            let next = if self.quick_ticks > 0 {
                let speed = mul(tuning.quick_speed, self.heat_share(tuning)).max(self.carried);
                toward(going, self.dash_way().scaled(speed), per_tick(self.quick_kick(tuning)))
            } else {
                self.dash(going, push, tuning, event)
            };
            // A burst up holds its speed on top of the dash, which takes over what is left of it.
            let least = if self.vault_ticks > 0 { going.y } else { next.y };
            self.velocity = Vec3Fp { y: next.y.max(least), ..next };
            self.flung = false;
            return;
        }
        if self.gliding {
            self.velocity = Self::glide(self.velocity, push, tuning.glide_brake / 3, tuning);
            self.flung = false;
            return;
        }
        let top = if self.braced() {
            tuning.burn_brace_speed
        } else if self.boosting {
            tuning.boost_speed
        } else {
            tuning.walk_speed
        };
        // While the climb sees to up and down, the rest is for going along only.
        let stick = self::push(Input { buttons: input.buttons.without(Buttons::JUMP), ..input }, tuning);
        let rises = self.rise(mul(stick.y, top), tuning, event);
        let level = |way: Vec3Fp| Vec3Fp::ZERO.with_flat(way.flat());
        let (going, push) = if rises { (level(self.velocity), level(stick)) } else { (self.velocity, push) };
        let speed = going.length();
        let extra = speed > tuning.boost_speed.max(top);
        self.coasting &= extra;
        let mut rate = if extra {
            if self.coasting { tuning.burn_coast_brake } else { tuning.quick_brake }
        } else if self.braced() {
            tuning.burn_brace_brake
        } else if push == Vec3Fp::ZERO {
            tuning.space_brake
        } else {
            let kick = tuning.boost_kick / 100;
            mul(tuning.space_accel, kick + mul(Fp::ONE - kick, self.thrust))
        };
        rate = self.air_brakes(rate, push == Vec3Fp::ZERO, speed, tuning);
        if self.stagger_ticks > 0 {
            rate = mul(rate, tuning.landing_grip / 100);
        }
        let next = toward(going, push.scaled(top), per_tick(rate));
        self.velocity = if rises { self.velocity.with_flat(next.flat()) } else { next };
    }

    /// A dash that goes up has just begun, or is about to.
    fn dashes_up(&self) -> bool {
        (self.quick_ticks > 0 || self.quick_windup > 0) && self.quick_rise > 0
    }

    /// Starts a burst up on a press for one, and goes on with one that is under way. False if there is none.
    fn burst_up(&mut self, tuning: &Tuning, event: &mut impl FnMut(EventKind)) -> bool {
        if self.dashes_up() {
            // That press was for the dash.
            self.jump_pressed = 0;
        }
        if tuning.dash_holds > 0 && self.jump_pressed > 0 && self.vault_rest == 0 && !self.burnout {
            self.jump_pressed = 0;
            let jump = self.jump_speed(tuning);
            self.vault(jump, tuning, event);
        }
        self.climbing = self.vault_ticks > 0;
        self.climbing
    }

    /// Sees to its way up while it bursts or climbs, and until what is left of that is gone. Then it is false, and
    /// up is a way like any other. `leans` is how fast the stick alone would take it up.
    fn rise(&mut self, leans: Fp, tuning: &Tuning, event: &mut impl FnMut(EventKind)) -> bool {
        if tuning.dash_holds == 0 || self.braced() {
            self.flung = false;
            return false;
        }
        if self.burst_up(tuning, event) {
            return true;
        }
        let sinks = self.held.has(Buttons::HOVER);
        if self.climbs() && !sinks && !self.dashes_up() {
            self.velocity.y = self.climb(self.velocity.y, tuning, event);
            return true;
        }
        let up = if sinks { leans } else { leans.max(tuning.jump_speed / 2) };
        self.flung &= self.velocity.y > up;
        if self.flung {
            let rate = if self.coasting { tuning.burn_coast_brake } else { tuning.quick_brake };
            self.velocity.y = approach(self.velocity.y, up, per_tick(rate));
        }
        self.flung
    }
}

/// `from` moved toward `to` by at most `step`.
pub(crate) fn toward(from: Vec3Fp, to: Vec3Fp, step: Fp) -> Vec3Fp {
    let gap = to - from;
    if gap.length_squared() <= wide_mul(step, step) { to } else { from + gap.normalized().scaled(step) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Bot, Loadout, Place};

    /// Nobody ends up inside a tilted wreck, or outside the field.
    #[test]
    fn everybody_flies_round_the_wrecks() {
        let side = [Loadout::default(); 3];
        for seed in 1..3 {
            let mut world = World::for_battle(Place::Drift.arena(), Tuning::default(), [&side, &side], 15);
            let mut bots: Vec<Bot> = (0..6).map(|index| Bot::new(seed * 10 + index, 0)).collect();
            let mut slow = 0;
            for _ in 0..3_600 {
                let inputs: Vec<Input> = bots.iter_mut().enumerate().map(|(index, bot)| bot.think(&world, index)).collect();
                world.step(&inputs);
                for (index, unit) in world.units().filter(|(_, unit)| unit.alive) {
                    let arena = &world.arena;
                    let middle = unit.position + Vec3Fp::up(unit.size.height / 2);
                    let inside = arena.tilted().find(|hulk| hulk.is_near(middle, unit.size.radius - Fp::ONE));
                    assert!(inside.is_none(), "{index} is in {:?} at {:?}", inside.unwrap().name, unit.position);
                    assert!(unit.position.x.abs().max(unit.position.z.abs()) <= arena.half);
                    assert!(unit.position.y >= 0 && unit.position.y <= arena.ceiling);
                    slow += u32::from(unit.velocity.length() < 3);
                }
            }
            println!("seed {seed}: {}% of the time standing still", slow / 1_296);
        }
    }

    #[test]
    fn a_way_round_leads_to_the_other_side() {
        let arena = Place::Drift.arena();
        let mut worst = 0;
        // From all round the field to all round it, in hops of 20 m.
        for from in 0..24_u16 {
            for to in 0..24_u16 {
                let place = |index: u16| {
                    let (cos, sin) = crate::math::cos_sin(index * (0x1_0000_u32 / 24) as u16);
                    let up = fp_int(200 + i32::from(index * 7 % 11) * 30);
                    Vec3Fp::up(up).with_flat(Vec2Fp::new(cos * 500, sin * 500))
                };
                let (mut at, goal) = (place(from), place(to));
                if !arena.is_open(at, fp_int(14)) || !arena.is_open(goal, fp_int(14)) {
                    continue;
                }
                let mut hops = 0;
                while (goal - at).length() > 30 {
                    let next = arena.way_round(at, goal);
                    let way = arena.feel_ahead(&vec![PropState::default(); arena.props().len()], at, next, fp_int(45), 0);
                    at = at + way.scaled(fp_int(20));
                    let mut still = Vec3Fp::ZERO;
                    arena.keep_clear(Size::MECH, &mut at, &mut still);
                    hops += 1;
                    assert!(hops < 400, "it never got from {:?} to {goal:?}, and is at {at:?}", place(from));
                }
                worst = worst.max(hops);
            }
        }
        println!("at most {worst} hops");
    }
}
