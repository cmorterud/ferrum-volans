//! Storm clouds in place of ground. What is down in them can't be seen or locked on to, so sinking into
//! them is a way out. Sink too far and lightning strikes: it costs armor, fills the energy tank,
//! and throws the mech back up, high enough to reach any deck near by.

use crate::arena::{Arena, Solid};
use crate::math::{Fp, Vec2Fp, Vec3Fp, fp_int, mul};
use crate::mech::{self, Buttons, Input, Mech, forward, stick_direction};
use crate::world::{EventKind, World};

/// What one strike costs. A tenth of the standard mech.
const DAMAGE: Fp = fp_int(240);
/// How fast it throws a mech up: about 180 m high.
const THROW: Fp = fp_int(150);

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Storm {
    /// Where the clouds end.
    pub top: Fp,
    /// Feet this low, and lightning strikes.
    pub strikes: Fp,
}

impl Storm {
    /// Whether the clouds hide one of these from the other.
    pub(crate) fn hides(&self, from: Vec3Fp, to: Vec3Fp) -> bool {
        from.y.min(to.y) < self.top
    }
}

impl World {
    /// Strikes every mech that has sunk too far.
    pub(crate) fn strike_the_fallen(&mut self) {
        let Some(storm) = self.arena.storm else { return };
        for index in 0..self.mechs.len() {
            let mech = &mut self.mechs[index];
            if !mech.alive() || mech.position.y > storm.strikes {
                continue;
            }
            mech.position.y = storm.strikes;
            mech.velocity.y = THROW;
            (mech.grounded, mech.burn_ticks, mech.charging) = (false, 0, false);
            mech.energy = self.rigs[index].body.energy_max;
            self.tell(index, EventKind::Struck { damage: DAMAGE });
            // Nobody's kill, like a mech that blows itself up.
            self.hurt(index, index, DAMAGE, Fp::ZERO, Vec2Fp::ZERO);
        }
    }
}

impl Arena {
    /// The height of what is to stand on under `at`, looking down from `from`. Nothing over a storm.
    pub fn deck_under(&self, at: Vec2Fp, from: Fp) -> Option<Fp> {
        let tops = self.solids.iter().filter(|solid| solid.max.y <= from && solid.under(at, Fp::ONE)).map(|solid| solid.max.y);
        tops.max().or(if self.storm.is_none() { Some(Fp::ZERO) } else { None })
    }
}

/// Keeps a bot's mech on the decks, or brings it back to one: `input` is what it wanted to do.
/// It still goes over an edge when there is another deck to get to, and enough energy for it.
pub(crate) fn mind_the_edge(world: &World, mech: &Mech, energy_max: Fp, mut input: Input) -> Input {
    /// How far ahead it looks, in seconds of its speed and in metres of its stick.
    const SOON: Fp = Fp::lit("0.55");
    const STEP: Fp = fp_int(16);
    /// The furthest it leaps on purpose.
    const LEAP: i32 = 200;
    if world.arena.storm.is_none() || !mech.alive() || mech.burn_ticks > 0 {
        return input;
    }
    let arena = &*world.arena;
    let (at, feet) = (mech.position.flat(), mech.position.y);
    let reach = feet + fp_int(4);
    let want = stick_direction(input);
    let ahead = at + mech.velocity.flat().scaled(SOON) + want.scaled(STEP);
    // A lower deck will do.
    if arena.deck_under(at, reach).is_some() && arena.deck_under(ahead, reach).is_some() {
        return input;
    }
    let full = mech.energy / energy_max.max(Fp::ONE);
    if arena.deck_under(at, reach).is_some() {
        let across = |metres: i32| arena.deck_under(at + want.scaled(fp_int(metres)), feet + fp_int(50));
        let other_side = want != Vec2Fp::ZERO && (2..=LEAP / 20).any(|part| across(part * 20).is_some());
        if other_side && full > Fp::lit("0.8") && !mech.burnout {
            input.buttons = input.buttons.without(Buttons::AFTERBURNER);
            return climb(world, mech, input);
        }
        // Back to the middle of what it stands on.
        let under = arena.solids.iter().filter(|solid| solid.max.y <= reach && solid.under(at, mech::RADIUS));
        if let Some(deck) = under.max_by_key(|solid| solid.max.y) {
            input.buttons = input.buttons.without(Buttons::QUICK_BOOST);
            return steer(input, inward(deck, at, fp_int(30)) - at);
        }
        return input;
    }

    // Over nothing: to the nearest deck, or the nearest that it can still get up to.
    input.buttons = input.buttons.without(Buttons::AFTERBURNER);
    let soon = at + mech.velocity.flat().scaled(SOON);
    let cost = |solid: &&Solid| {
        let up = (solid.max.y - feet).max(Fp::ZERO);
        (solid.nearest(soon) - soon).length() + up + up / 2
    };
    let decks = arena.solids.iter().filter(|solid| {
        let wide = (solid.max.x - solid.min.x).min(solid.max.z - solid.min.z);
        wide >= 40 && solid.min.y > 0 && solid.max.y - solid.min.y < 20
    });
    let Some(deck) = decks.min_by_key(cost) else { return input };
    // Whatever is overhead has to be got out from under first.
    let lid = arena.solids.iter().filter(|solid| solid.min.y >= feet + mech::HEIGHT && solid.under(at, mech::RADIUS * 2));
    if let Some(lid) = lid.min_by_key(|solid| solid.min.y).filter(|lid| lid.min.y < deck.max.y) {
        let faces = [
            (at.x - lid.min.x, Vec2Fp::new(Fp::NEG_ONE, Fp::ZERO)),
            (lid.max.x - at.x, Vec2Fp::new(Fp::ONE, Fp::ZERO)),
            (at.z - lid.min.z, Vec2Fp::new(Fp::ZERO, Fp::NEG_ONE)),
            (lid.max.z - at.z, Vec2Fp::new(Fp::ZERO, Fp::ONE)),
        ];
        let out = faces.into_iter().min_by_key(|(depth, _)| *depth).map_or(want, |(_, out)| out);
        return steer(input, out.scaled(fp_int(100)));
    }
    input = steer(input, inward(deck, at, fp_int(12)) - at);
    // High enough by the time it gets there, without wasting any on more.
    let gap = (deck.nearest(at) - at).length();
    let sinks = if mech.velocity.y < 0 { -mech.velocity.y / 2 } else { Fp::ZERO };
    let spare = mul(gap, Fp::lit("0.3")).min(fp_int(40)) + sinks;
    if feet < deck.max.y + fp_int(5) + spare { climb(world, mech, input) } else { input }
}

/// The nearest place on a deck that is `room` from its edge, or its middle if it is that small.
fn inward(deck: &Solid, at: Vec2Fp, room: Fp) -> Vec2Fp {
    let part = |at: Fp, min: Fp, max: Fp| {
        if max - min < room * 2 { (min + max) / 2 } else { at.clamp(min + room, max - room) }
    };
    Vec2Fp::new(part(at.x, deck.min.x, deck.max.x), part(at.z, deck.min.z, deck.max.z))
}

/// Holds jump, letting go now and then on the ground since a jump takes a new press.
fn climb(world: &World, mech: &Mech, mut input: Input) -> Input {
    if !(mech.grounded && world.tick.is_multiple_of(12)) {
        input.buttons = input.buttons.with(Buttons::JUMP);
    }
    input
}

/// The stick pushed all the way toward `way`, as seen along the input's own yaw.
fn steer(input: Input, way: Vec2Fp) -> Input {
    if way.length() < 1 {
        return Input { move_right: 0, move_forward: 0, ..input };
    }
    let (way, ahead) = (way.normalized(), forward(input.yaw));
    let right = Vec2Fp::new(-ahead.z, ahead.x);
    let stick = |share: Fp| (share * 127).to_num::<i32>().clamp(-127, 127) as i8;
    Input { move_right: stick(way.dot(right)), move_forward: stick(way.dot(ahead)), ..input }
}
