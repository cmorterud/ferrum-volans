//! Where the mech stands while it is worked on, and where it is looked at from.

use super::photo::Photo;
use super::{Editor, Mark, Worn, open};
use crate::Draw;
use crate::camera::ChaseCamera;
use crate::design::Designs;
use crate::sim::{Sim, vec3};
use bevy::prelude::*;
use mech_sim::{Loadout, Slot, Weapon};

/// Up and down no further than this, in radians.
const STEEPEST: f32 = 1.2;
/// Degrees from top to bottom. Narrow, so that a mech up close still looks its size.
const LENS: f32 = 36.0;

/// The place in the arena, and which way the mech faces.
#[derive(Resource, Default)]
pub struct Stage {
    pub at: Vec3,
    pub turn: Quat,
}

/// Where the camera is just now, on its way to where it should be.
#[derive(Default)]
struct View {
    yaw: f32,
    pitch: f32,
    distance: f32,
    height: f32,
    /// How much of the way up it goes to make room for the bars under it.
    raised: f32,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Stage>()
        .add_systems(First, set.run_if(open))
        .add_systems(Update, orbit.in_set(Draw::Camera).run_if(open));
}

/// It stands where the player starts, and faces so that the sun is on the side that is looked at.
fn set(sim: Res<Sim>, sun: Query<(&DirectionalLight, &GlobalTransform)>, mut stage: ResMut<Stage>) {
    const ASIDE: f32 = 0.5;
    let brightest = sun.iter().max_by(|a, b| a.0.illuminance.total_cmp(&b.0.illuminance));
    let to_sun = brightest.map_or(Vec3::NEG_Z, |(_, place)| *place.back());
    stage.at = vec3(sim.world.arena.spawns[0].0);
    stage.turn = Quat::from_rotation_y((-to_sun.x).atan2(-to_sun.z) - ASIDE);
}

/// Degrees round from the front toward the mech's right, degrees up, meters off, and the height looked at.
fn best(slot: Option<Slot>) -> [f32; 4] {
    match slot {
        Some(Slot::Head) => [24.0, 4.0, 17.0, 15.2],
        Some(Slot::Torso) => [28.0, 3.0, 25.0, 12.0],
        Some(Slot::Arms) => [48.0, 4.0, 27.0, 10.5],
        Some(Slot::Legs) => [32.0, 3.0, 27.0, 5.0],
        Some(Slot::Engines) => [152.0, 14.0, 32.0, 11.0],
        Some(Slot::RightHand) => [38.0, 5.0, 34.0, 9.4],
        Some(Slot::LeftHand) => [-38.0, 5.0, 34.0, 9.4],
        Some(Slot::Shoulders) => [36.0, 22.0, 27.0, 13.5],
        // Their work is at the back.
        Some(Slot::Fitting1 | Slot::Fitting2 | Slot::Core) => [150.0, 12.0, 38.0, 10.0],
        None => [32.0, 5.0, 36.0, 8.6],
    }
}

/// The same for a mech that is larger than others: with a coil over its shoulder, or with a mast, a dome
/// or long legs, a sword as long as itself, or hanging in the air.
fn fitting(slot: Option<Slot>, loadout: &Loadout) -> [f32; 4] {
    let coil = loadout.weapon(Slot::RightHand) == Weapon::Coil;
    let (mast, long) = (loadout.get(Slot::Head).id == "masthead", loadout.get(Slot::Legs).id == "outrigger");
    let (dome, storm) = (loadout.get(Slot::Torso).id == "canopy", loadout.weapon(Slot::RightHand) == Weapon::Sting);
    let sword = loadout.weapon(Slot::RightHand) == Weapon::Crescent;
    let boom = loadout.weapon(Slot::Shoulders) == Weapon::Lure;
    // As high as it hangs over the ground.
    let up = if loadout.floats() { 2.7 } else { 0.0 };
    let [yaw, pitch, distance, height] = match slot {
        Some(Slot::Torso) if dome => [28.0, 4.0, 46.0, 14.0],
        Some(Slot::RightHand | Slot::LeftHand) if storm => [34.0, 5.0, 46.0, 9.6],
        None if dome => [32.0, 4.0, 56.0, 10.4],
        Some(Slot::Shoulders) if boom => [-34.0, 5.0, 38.0, 15.2],
        None if boom => [26.0, 4.0, 47.0, 10.6],
        Some(Slot::RightHand) if sword => [44.0, 5.0, 46.0, 8.6],
        None if sword => [30.0, 5.0, 44.0, 9.0],
        Some(Slot::RightHand | Slot::LeftHand) if coil => [64.0, 9.0, 40.0, 14.0],
        None if coil => [36.0, 5.0, 44.0, 11.8],
        Some(Slot::Head) if mast => [24.0, 4.0, 22.0, 16.8],
        Some(Slot::Legs) if long => [38.0, 7.0, 36.0, 6.0],
        None if mast || long => [36.0, 7.0, 45.0, 9.8],
        slot => best(slot),
    };
    [yaw, pitch, distance, height + up]
}

/// The same for a mark.
fn close(mark: Mark) -> [f32; 4] {
    match mark {
        Mark::Number => [40.0, 8.0, 20.0, 13.0],
        Mark::Name => [14.0, 4.0, 15.0, 12.5],
        Mark::Emblem => [30.0, 8.0, 23.0, 12.5],
        Mark::Victories => [72.0, 6.0, 22.0, 10.0],
    }
}

/// And for what it wears.
fn beside(worn: Worn) -> [f32; 4] {
    match worn {
        Worn::Crest => [118.0, 10.0, 20.0, 15.6],
        Worn::Antennas => [146.0, 10.0, 34.0, 14.5],
        Worn::Plates => [-52.0, 8.0, 27.0, 12.0],
        Worn::Cables => [104.0, 4.0, 26.0, 10.8],
        Worn::Fins => [132.0, 12.0, 38.0, 9.6],
        Worn::Skirts => [40.0, 4.0, 26.0, 7.4],
        Worn::Cloak => [-76.0, 6.0, 38.0, 9.0],
    }
}

fn orbit(
    time: Res<Time<Real>>,
    editor: Res<Editor>,
    designs: Res<Designs>,
    stage: Res<Stage>,
    camera: Single<(&mut Transform, &mut Projection), With<ChaseCamera>>,
    mut view: Local<View>,
) {
    let [yaw, pitch, distance, height] = match (editor.mark(), editor.worn()) {
        (Some(mark), _) => close(mark),
        (_, Some(worn)) => beside(worn),
        _ => fitting(editor.slot(), &designs.shown(editor.who).loadout),
    };
    let raised = if editor.builds().is_some() { 1.0 } else { 0.0 };
    let goal = View {
        raised,
        yaw: yaw.to_radians() + editor.orbit.x,
        pitch: (pitch.to_radians() + editor.orbit.y).clamp(-STEEPEST, STEEPEST),
        distance: distance * editor.zoom * (1.0 + 0.1 * raised),
        height: height + editor.pose().height(),
    };
    // Straight there the first time, and then smoothly.
    let share = if view.distance == 0.0 { 1.0 } else { 1.0 - (-7.0 * time.delta_secs()).exp() };
    view.yaw += (goal.yaw - view.yaw) * share;
    view.pitch += (goal.pitch - view.pitch) * share;
    view.distance += (goal.distance - view.distance) * share;
    view.height += (goal.height - view.height) * share;

    view.raised += (goal.raised - view.raised) * share;

    let middle = stage.at + Vec3::Y * view.height;
    let (sin, cos) = view.yaw.sin_cos();
    let way = Vec3::new(sin * view.pitch.cos(), view.pitch.sin(), -cos * view.pitch.cos());
    let (mut place, mut projection) = camera.into_inner();
    let mut at = middle + stage.turn * way * view.distance;
    at.y = at.y.max(stage.at.y + 1.2);
    *place = Transform::from_translation(at).looking_at(middle, Vec3::Y);
    if editor.photo == Photo::None {
        // The list on the right is wider than the one on the left.
        let aside = place.right() * view.distance * 0.05;
        let under = place.down() * view.distance * 0.055 * view.raised;
        place.translation += aside + under;
    }
    if let Projection::Perspective(lens) = &mut *projection {
        lens.fov = LENS.to_radians();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mech_sim::Place;

    /// The camera goes all the way round, so nothing may stand in its way.
    #[test]
    fn there_is_room_to_walk_round_the_mech() {
        const ROOM: f32 = 45.0;
        for arena in Place::ALL.map(Place::arena) {
            let at = vec3(arena.spawns[0].0);
            for solid in arena.solids.iter().chain(arena.props().iter().map(|prop| &prop.solid)) {
                let (min, max) = (vec3(solid.min), vec3(solid.max));
                if max.y <= at.y {
                    // It stands on this, or above it.
                    continue;
                }
                let nearest = at.clamp(min, max);
                let place = arena.place.name();
                assert!(nearest.distance(at) > ROOM, "{place}: something stands {} m away", nearest.distance(at));
            }
        }
    }
}
