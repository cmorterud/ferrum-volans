//! Fire that rolls through a ship from its stern to its bow, after whoever flies out of it. The game says how far along it
//! is, and all of this follows from that alone: where the front has just been the fire swells up, and further back it goes
//! out and is torn to shreds.
//!
//! It is made of the same solid balls as the great blasts.

use super::fireball::{Made, looks};
use super::gravamen::Descent;
use crate::fx::Dice;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::MeshTag;
use bevy::prelude::*;

/// How many balls there are, and how far apart along the ship. Together they are as long as the fire is.
const BALLS: usize = 18;
const APART: f32 = 62.0;
/// The height of the ship's axis, as in crates/mech-sim/src/places/gravamen.rs.
const LEVEL: f32 = 1_100.0;
/// Where the ship's hall ends. The fire bursts out there, and goes no further.
const BOW: f32 = -60.0;

#[derive(Component)]
struct Ball(usize);

/// What the fire throws on the walls ahead of it.
#[derive(Component)]
struct Light;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, roll);
}

pub(super) fn raise(commands: &mut Commands, parent: Entity, (paint, shapes): &Made) {
    for index in 0..BALLS {
        commands.spawn((
            Ball(index),
            Mesh3d(shapes[index % 2].clone()),
            MeshMaterial3d(paint.clone()),
            MeshTag::new(0),
            Transform::default(),
            Visibility::Hidden,
            NoFrustumCulling,
            NotShadowCaster,
            NotShadowReceiver,
            ChildOf(parent),
        ));
    }
    commands.spawn((
        Light,
        PointLight { color: Color::srgb(1.0, 0.46, 0.16), intensity: 0.0, range: 2_600.0, ..default() },
        Transform::default(),
        ChildOf(parent),
    ));
}

/// Where the ball at this place along the ship is, by how far the front is past it, and what its shader has to know.
fn ball(place: i32, past: f32) -> Option<(Transform, MeshTag)> {
    let mut dice = Dice(place.unsigned_abs() * 61 + 17);
    // Most of it fills the hall. Some of it breaks out through the hull.
    let hall = place.rem_euclid(3) != 0;
    let side = if place.rem_euclid(2) == 0 { 1.0 } else { -1.0 };
    let (at, radius) = if hall {
        (Vec2::new(dice.spread(60.0), dice.spread(150.0)), dice.range(150.0, 200.0))
    } else {
        (Vec2::new(side * dice.range(260.0, 520.0), dice.spread(260.0)), dice.range(250.0, 340.0))
    };
    let torn = (past / APART - BALLS as f32 * 0.45) / (BALLS as f32 * 0.5);
    if past <= 0.0 || torn >= 1.0 {
        return None;
    }
    let heat = 0.5 * (-past / 150.0).exp() + 0.62 * (-past / 1_500.0).exp();
    let radius = radius * (1.0 - (-past / 85.0).exp());
    let turn = Quat::from_axis_angle(dice.ball().normalize_or(Vec3::Y), place as f32 * 1.7 + past * 0.0012);
    let number = place.rem_euclid(64) as usize;
    let middle = Vec3::new(at.x, LEVEL + at.y, place as f32 * APART);
    Some((
        Transform { translation: middle, rotation: turn, scale: Vec3::splat(radius) },
        MeshTag::new(looks(heat, torn.max(0.0), number)),
    ))
}

fn roll(
    time: Res<Time>,
    descent: Res<Descent>,
    mut balls: Query<(&Ball, &mut Transform, &mut MeshTag, &mut Visibility)>,
    mut lights: Query<(&mut PointLight, &mut Transform), (With<Light>, Without<Ball>)>,
) {
    for (index, mut place, mut tag, mut visibility) in &mut balls {
        // Each is used again and again, always at the next place that the front gets to.
        let seen = descent.front.and_then(|(front, began)| {
            let first = (front / APART).ceil() as i32;
            let place = first + (index.0 as i32 - first).rem_euclid(BALLS as i32);
            let along = place as f32 * APART;
            ball(place, along - front).filter(|_| (BOW..=began).contains(&along))
        });
        visibility.set_if_neq(if seen.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        if let Some((to, looks)) = seen {
            *place = to;
            tag.set_if_neq(looks);
        }
    }
    let t = time.elapsed_secs();
    let flicker = 0.8 + 0.12 * (t * 17.0).sin() + 0.08 * (t * 41.0).sin();
    for (mut light, mut place) in &mut lights {
        // It goes out with the fire.
        let left = descent.front.map_or(0.0, |(front, _)| ((front - BOW) / 900.0 + 1.0).clamp(0.0, 1.0));
        light.intensity = 5.0e10 * flicker * left;
        if let Some((front, _)) = descent.front {
            place.translation = Vec3::new(0.0, LEVEL + 30.0, front.max(BOW) - 60.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_swells_where_the_front_has_been_and_goes_out_far_behind() {
        assert!(ball(70, -1.0).is_none() && ball(70, BALLS as f32 * APART).is_none());
        let radius = |past: f32| ball(70, past).unwrap().0.scale.x;
        assert!(radius(5.0) < 20.0 && radius(300.0) > 140.0);
    }
}
