//! Moving an upright cylinder through the arena without letting it into anything.

use crate::arena::{Arena, Solid};
use crate::math::{Fp, Vec2Fp, Vec3Fp, per_tick};
use crate::props::Ground;
use crate::units::Size;

/// The furthest one check moves the body. Less than its radius, so it can't skip past a wall.
const LONGEST_MOVE: Fp = Fp::lit("2");

/// What a move ran into.
pub struct Contact {
    /// Feet on something at the end of the move.
    pub grounded: bool,
    /// Downward speed at the moment of landing, if this move ended a fall.
    pub landed: Option<Fp>,
}

/// Moves one tick at `velocity`, sliding along walls and taking out the speed into them. Props
/// it is fast enough for are broken instead, and cost it a little speed.
pub fn advance(
    ground: &mut Ground,
    position: &mut Vec3Fp,
    velocity: &mut Vec3Fp,
    was_grounded: bool,
    step_height: Fp,
) -> Contact {
    // Along the ground first, in pieces short enough not to pass through anything.
    let speed = per_tick(velocity.flat().length());
    let pieces = (speed / LONGEST_MOVE).to_num::<i32>() + 1;
    for _ in 0..pieces {
        let step = Vec2Fp::new(per_tick(velocity.x) / pieces, per_tick(velocity.z) / pieces);
        *position = position.with_flat(position.flat() + step);
        settle(ground, position, velocity, step_height);
    }

    // Then up or down.
    let size = ground.size;
    let start = position.y;
    let at = position.flat();
    let mut next = start + per_tick(velocity.y);
    let mut below = support(ground, at, start + step_height);
    // Coming down hard on something that can't take it.
    while next <= below.0 && !was_grounded && ground.smash(below.1, -velocity.y, *velocity) {
        below = support(ground, at, start + step_height);
    }
    let support = below.0;
    if velocity.y > 0 {
        ground.break_out(at, start + size.height, next + size.height, *velocity);
        ground.break_up(at, start + size.height, next + size.height, *velocity);
        for (solid, _) in ground.arena.standing(ground.props) {
            if solid.min.y >= start + size.height && next + size.height > solid.min.y && solid.under(at, size.radius) {
                next = solid.min.y - size.height;
                velocity.y = Fp::ZERO;
            }
        }
        if next > ground.arena.ceiling {
            next = ground.arena.ceiling;
            velocity.y = Fp::ZERO;
        }
        // Rising past the lip of a ledge it is already over: put the feet on top of the lip.
        position.y = next.max(support);
        if support > next {
            settle(ground, position, velocity, step_height);
        }
        slow_down(ground, velocity);
        return Contact { grounded: false, landed: None };
    }
    // Walking off a low step follows it down instead of falling.
    let follows = was_grounded && start - support <= step_height;
    if next <= support || follows {
        let landed = (!was_grounded).then_some(-velocity.y);
        position.y = support;
        velocity.y = Fp::ZERO;
        // Up onto a ledge can be up into a roof too low to stand under.
        if support > start {
            settle(ground, position, velocity, step_height);
        }
        slow_down(ground, velocity);
        return Contact { grounded: true, landed };
    }
    position.y = next;
    slow_down(ground, velocity);
    Contact { grounded: false, landed: None }
}

/// What going through props costs, once a tick however many there were.
fn slow_down(ground: &Ground, velocity: &mut Vec3Fp) {
    if !ground.smashed.is_empty() {
        *velocity = velocity.with_flat(velocity.flat().scaled(Fp::ONE - ground.tuning.smash_slows / 100));
    }
}

/// Nobody sees a body that is this deep in a wall.
const SETTLED: Fp = Fp::lit("0.005");

/// Pushes a body out of whatever walls it is in, and takes out its speed into them.
pub fn settle(ground: &mut Ground, position: &mut Vec3Fp, velocity: &mut Vec3Fp, step_height: Fp) {
    let mut at = position.flat();
    let mut heading = velocity.flat();
    let size = ground.size;
    // Twice, so that being pushed off one wall into another in a corner settles. Between two blocks that leave
    // less room than it needs it can still be in one of them, and that takes a few more.
    for pass in 1..=8 {
        let least = if pass > 2 { SETTLED } else { Fp::ZERO };
        let mut furthest = Fp::ZERO;
        for solid in &ground.arena.solids {
            furthest = furthest.max(push_out(solid, size, position.y, step_height, least, &mut at, &mut heading));
        }
        for (index, prop) in ground.arena.props().iter().enumerate() {
            if ground.props[index].broken || !in_the_way(&prop.solid, size, position.y, step_height, at) {
                continue;
            }
            // The speed straight into it is what counts, so that a mech can slide along a stack.
            let into = heading.dot((prop.solid.nearest(at) - at).normalized());
            if !ground.smash(Some(index), into, velocity.with_flat(heading)) {
                furthest = furthest.max(push_out(&prop.solid, size, position.y, step_height, least, &mut at, &mut heading));
            }
        }
        if pass >= 2 && furthest <= SETTLED {
            break;
        }
    }
    keep_inside(ground.arena, size.radius, &mut at, &mut heading);
    *position = position.with_flat(at);
    *velocity = velocity.with_flat(heading);
}

/// The highest top no higher than `reach` under a body standing at `at`, and which prop that is
/// if it is one. Of several as high, one that doesn't break.
fn support(ground: &Ground, at: Vec2Fp, reach: Fp) -> (Fp, Option<usize>) {
    let tops =
        ground.arena.standing(ground.props).filter(|(solid, _)| solid.max.y <= reach && solid.under(at, ground.size.radius));
    let floor = (ground.arena.floor, None);
    tops.map(|(solid, prop)| (solid.max.y, prop)).chain([floor]).max_by_key(|(top, prop)| (*top, prop.is_none())).unwrap_or(floor)
}

/// Whether a body of this size standing at `at` is in this block, and can't step over or pass under it.
fn in_the_way(solid: &Solid, size: Size, feet: Fp, step_height: Fp, at: Vec2Fp) -> bool {
    let passes_over = solid.max.y <= feet + step_height;
    let passes_under = solid.min.y >= feet + size.height;
    !passes_over && !passes_under && solid.under(at, size.radius)
}

/// Says how far it had to push. Leaves a body alone that is no deeper in than `least`.
fn push_out(solid: &Solid, size: Size, feet: Fp, step_height: Fp, least: Fp, at: &mut Vec2Fp, heading: &mut Vec2Fp) -> Fp {
    let deep = Size { radius: size.radius - least, ..size };
    if !in_the_way(solid, deep, feet, step_height, *at) {
        return Fp::ZERO;
    }
    let before = *at;
    let nearest = solid.nearest(*at);
    let gap = *at - nearest;
    let normal = if gap == Vec2Fp::ZERO {
        // The middle is inside: leave by the nearest face.
        let faces = [
            (at.x - solid.min.x, Vec2Fp::new(Fp::NEG_ONE, Fp::ZERO)),
            (solid.max.x - at.x, Vec2Fp::new(Fp::ONE, Fp::ZERO)),
            (at.z - solid.min.z, Vec2Fp::new(Fp::ZERO, Fp::NEG_ONE)),
            (solid.max.z - at.z, Vec2Fp::new(Fp::ZERO, Fp::ONE)),
        ];
        let (depth, normal) = faces.into_iter().min_by_key(|(depth, _)| *depth).expect("four faces");
        *at = *at + normal.scaled(depth + size.radius);
        normal
    } else {
        let normal = gap.normalized();
        *at = nearest + normal.scaled(size.radius);
        normal
    };
    stop_into(normal, heading);
    (*at - before).length()
}

fn keep_inside(arena: &Arena, radius: Fp, at: &mut Vec2Fp, heading: &mut Vec2Fp) {
    let limit = arena.half - radius;
    if at.x.abs() > limit {
        at.x = at.x.clamp(-limit, limit);
        heading.x = Fp::ZERO;
    }
    if at.z.abs() > limit {
        at.z = at.z.clamp(-limit, limit);
        heading.z = Fp::ZERO;
    }
}

/// Takes out the part of `heading` that goes against `normal`.
fn stop_into(normal: Vec2Fp, heading: &mut Vec2Fp) {
    let into = heading.dot(normal);
    if into < 0 {
        *heading = *heading - normal.scaled(into);
    }
}
