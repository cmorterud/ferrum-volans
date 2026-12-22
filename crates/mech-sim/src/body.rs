//! Moving an upright cylinder through the arena without letting it into anything.

use crate::arena::{Arena, Solid};
use crate::math::{Fp, Vec2Fp, Vec3Fp, per_tick};
use crate::mech;

/// The furthest one check moves the body. Less than its radius, so it can't skip past a wall.
const LONGEST_MOVE: Fp = Fp::lit("2");

/// What a move ran into.
pub struct Contact {
    /// Feet on something at the end of the move.
    pub grounded: bool,
    /// Downward speed at the moment of landing, if this move ended a fall.
    pub landed: Option<Fp>,
}

/// Moves one tick at `velocity`, sliding along walls and taking out the speed into them.
pub fn advance(arena: &Arena, position: &mut Vec3Fp, velocity: &mut Vec3Fp, was_grounded: bool, step_height: Fp) -> Contact {
    // Along the ground first, in pieces short enough not to pass through anything.
    let speed = per_tick(velocity.flat().length());
    let pieces = (speed / LONGEST_MOVE).to_num::<i32>() + 1;
    for _ in 0..pieces {
        let step = Vec2Fp::new(per_tick(velocity.x) / pieces, per_tick(velocity.z) / pieces);
        *position = position.with_flat(position.flat() + step);
        settle(arena, position, velocity, step_height);
    }

    // Then up or down.
    let start = position.y;
    let at = position.flat();
    let support = support(arena, at, start + step_height);
    let mut next = start + per_tick(velocity.y);
    if velocity.y > 0 {
        for solid in &arena.solids {
            if solid.min.y >= start + mech::HEIGHT && next + mech::HEIGHT > solid.min.y && solid.under(at, mech::RADIUS) {
                next = solid.min.y - mech::HEIGHT;
                velocity.y = Fp::ZERO;
            }
        }
        if next > arena.ceiling {
            next = arena.ceiling;
            velocity.y = Fp::ZERO;
        }
        // Rising past the lip of a ledge it is already over: put the feet on top of the lip.
        position.y = next.max(support);
        return Contact { grounded: false, landed: None };
    }
    // Walking off a low step follows it down instead of falling.
    let follows = was_grounded && start - support <= step_height;
    if next <= support || follows {
        let landed = (!was_grounded).then_some(-velocity.y);
        position.y = support;
        velocity.y = Fp::ZERO;
        return Contact { grounded: true, landed };
    }
    position.y = next;
    Contact { grounded: false, landed: None }
}

/// Pushes a body out of whatever walls it is in, and takes out its speed into them.
pub fn settle(arena: &Arena, position: &mut Vec3Fp, velocity: &mut Vec3Fp, step_height: Fp) {
    let mut at = position.flat();
    let mut heading = velocity.flat();
    // Twice, so that being pushed off one wall into another in a corner settles.
    for _ in 0..2 {
        for solid in &arena.solids {
            push_out(solid, position.y, step_height, &mut at, &mut heading);
        }
    }
    keep_inside(arena, &mut at, &mut heading);
    *position = position.with_flat(at);
    *velocity = velocity.with_flat(heading);
}

/// The highest top no higher than `reach` under a mech standing at `at`.
fn support(arena: &Arena, at: Vec2Fp, reach: Fp) -> Fp {
    let tops = arena.solids.iter().filter(|solid| solid.max.y <= reach && solid.under(at, mech::RADIUS));
    tops.map(|solid| solid.max.y).max().unwrap_or(Fp::ZERO).max(Fp::ZERO)
}

fn push_out(solid: &Solid, feet: Fp, step_height: Fp, at: &mut Vec2Fp, heading: &mut Vec2Fp) {
    let passes_over = solid.max.y <= feet + step_height;
    let passes_under = solid.min.y >= feet + mech::HEIGHT;
    if passes_over || passes_under || !solid.under(*at, mech::RADIUS) {
        return;
    }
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
        *at = *at + normal.scaled(depth + mech::RADIUS);
        normal
    } else {
        let normal = gap.normalized();
        *at = nearest + normal.scaled(mech::RADIUS);
        normal
    };
    stop_into(normal, heading);
}

fn keep_inside(arena: &Arena, at: &mut Vec2Fp, heading: &mut Vec2Fp) {
    let limit = arena.half - mech::RADIUS;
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
