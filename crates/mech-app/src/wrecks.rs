//! What is solid but isn't one of the arena's blocks, for whoever has to look past it or draw on it: the wrecks of open
//! space that float at an angle, and a fortress that walks.

use crate::sim::vec3;
use bevy::prelude::*;
use mech_sim::{Arena, Hulk, World};

/// How a wreck is turned.
pub fn turn(hulk: &Hulk) -> Quat {
    Quat::from_mat3(&Mat3::from_cols_array_2d(&hulk.axes.map(|axis| vec3(axis).to_array())))
}

/// One wreck, ready to be asked about places near it.
pub struct Wreck {
    middle: Vec3,
    turn: Quat,
    blocks: Vec<(Vec3, Vec3)>,
}

/// The parts of a fortress that walks, or of whatever else as large goes about, that reach to within `room` of a place.
pub fn walking(world: &World, at: Vec3, room: f32) -> Vec<Wreck> {
    let part = |(frame, solids): (mech_sim::Frame, &[mech_sim::Solid])| {
        let mut wreck = Wreck {
            middle: vec3(frame.at),
            turn: Quat::from_mat3(&Mat3::from_cols_array_2d(&frame.axes.map(|axis| vec3(axis).to_array()))),
            blocks: Vec::new(),
        };
        let (own, _) = wreck.own(at, Vec3::ZERO);
        let blocks = solids.iter().map(|solid| (vec3(solid.min), vec3(solid.max)));
        wreck.blocks = blocks.filter(|(min, max)| own.clamp(*min, *max).distance(own) < room).collect();
        (!wreck.blocks.is_empty()).then_some(wreck)
    };
    let waders = world.last_stand().into_iter().flat_map(|stand| &stand.crawlers);
    let waders = waders.map(|crawler| (crawler.frame(), crawler.solids()));
    world.giant.iter().flat_map(mech_sim::Giant::bodies).chain(waders).filter_map(part).collect()
}

/// All of both.
pub fn about(world: &World, at: Vec3, room: f32) -> Vec<Wreck> {
    let mut all = near(&world.arena, at, room);
    all.extend(walking(world, at, room));
    all
}

/// Those that reach to within `room` of a place. The ones that float level are among the arena's blocks.
pub fn near(arena: &Arena, at: Vec3, room: f32) -> Vec<Wreck> {
    let near = |hulk: &&Hulk| !hulk.level && vec3(hulk.middle).distance(at) < hulk.reach.to_num::<f32>() + room;
    let wreck = |hulk: &Hulk| Wreck {
        middle: vec3(hulk.middle),
        turn: turn(hulk),
        blocks: hulk.blocks.iter().map(|block| (vec3(block.min), vec3(block.max))).collect(),
    };
    arena.hulks.iter().filter(near).map(wreck).collect()
}

impl Wreck {
    /// A place and a way as this wreck has them.
    pub fn own(&self, at: Vec3, way: Vec3) -> (Vec3, Vec3) {
        let back = self.turn.inverse();
        (back * (at - self.middle), back * way)
    }

    /// The way out of the side that a place is on, if it is on one or within `off` of it.
    pub fn side_at(&self, at: Vec3, way: Vec3, off: f32) -> Option<Vec3> {
        let (at, way) = self.own(at, way);
        let sides = self.blocks.iter().filter_map(|(min, max)| crate::strikes::side_of(at, way, *min, *max, off));
        sides.min_by(|a, b| a.1.total_cmp(&b.1)).map(|(out, _)| self.turn * out)
    }

    pub fn blocks(&self) -> &[(Vec3, Vec3)] {
        &self.blocks
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mech_sim::{Place, Vec3Fp};

    /// What is drawn is turned as what is hit.
    #[test]
    fn a_wreck_is_turned_as_the_simulation_has_it() {
        let arena = Place::Drift.arena();
        for hulk in &arena.hulks {
            for way in [Vec3Fp::ints(10, 0, 0), Vec3Fp::ints(-3, 7, 20)] {
                let (ours, its) = (turn(hulk) * vec3(way), vec3(hulk.world(way)));
                assert!(ours.distance(its) < 0.02, "{}: {ours} and {its}", hulk.name);
            }
        }
    }

    #[test]
    fn a_shot_that_ends_on_a_wreck_is_on_one_of_its_sides() {
        let arena = Place::Drift.arena();
        let mut struck = 0;
        for hulk in arena.hulks.iter().filter(|hulk| !hulk.level) {
            let from = hulk.middle + Vec3Fp::ints(170, 160, 150);
            let way = hulk.middle - from;
            let Some(share) = hulk.first_touch(from, way) else { continue };
            let at = vec3(from) + vec3(way) * share.to_num::<f32>();
            let near = near(&arena, at, 1.0);
            let out = near.iter().find_map(|wreck| wreck.side_at(at, vec3(way), 0.4));
            assert!(out.is_some_and(|out| out.dot(vec3(way)) < 0.0), "{} at {at}", hulk.name);
            struck += 1;
        }
        assert!(struck > 10);
    }
}
