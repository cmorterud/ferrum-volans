//! What a base is defended by, as it is drawn: guns that turn to what they aim at, generators, and the
//! lighthouse's lamp. And what becomes of each when it is destroyed.

use crate::Draw;
use crate::art::Root;
use crate::beacon::Toppled;
use crate::camera::ChaseCamera;
use crate::combat::Combat;
use crate::halyard;
use crate::look::{Look, Plain, Style};
use crate::ostinato::Stride;
use crate::outrush;
use crate::sim::{Happened, Shown, Sim, vec3};
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use mech_art::{
    fx::{Dice, Fx, Kind, Puff},
    loose::{Loose, Thing},
    models::Workshop,
    places::bulkhead::Outrush,
    places::halyard::Rending,
    places::spaceport::Ascent,
};
use mech_sim::{EventKind, Fixture, FixtureKind, Place};

/// A piece of one of them, by its place in the simulation's list.
#[derive(Component)]
struct Piece {
    of: usize,
    moves: Moves,
    /// How far over the foot of the whole thing it is.
    up: f32,
    /// Whether it is there when the thing is destroyed.
    stays: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Moves {
    /// It stands still, or goes where the whole thing does.
    Along,
    /// It turns the way that the whole thing goes.
    Round,
    /// It turns to wherever the gun points.
    Points,
}

/// How long a gunship that was shot down is seen falling behind the rocket, in seconds.
const FALLS: f32 = 5.0;

/// One that has been destroyed goes on burning, and the largest go up in several blasts.
struct Fire {
    at: Vec3,
    /// How large it is, next to a gun.
    size: f32,
    since: f32,
    /// Blasts still to come, and when the next one does.
    blasts: u32,
    next: f32,
    smoke: f32,
    /// Seconds that it smokes.
    burns: f32,
}

#[derive(Resource)]
struct Fires {
    all: Vec<Fire>,
    dice: Dice,
    last_tick: u32,
}

pub fn plugin(app: &mut App) {
    app.insert_resource(Fires { all: Vec::new(), dice: Dice(41), last_tick: 0 })
        .add_systems(Update, put_up.in_set(Draw::Mech))
        .add_systems(Update, (point, (catch_fire, blaze).chain()).in_set(Draw::Effects));
}

fn size(fixture: &Fixture) -> (f32, f32) {
    match fixture.kind {
        FixtureKind::Needle | FixtureKind::Scythe | FixtureKind::Rake => (9.0, 18.0),
        FixtureKind::Generator => (20.0, 36.0),
        FixtureKind::Dynamo => (20.0, 40.0),
        FixtureKind::Brace => (17.0, 36.0),
        FixtureKind::Hinge => (13.0, 26.0),
        FixtureKind::Lamp => (34.0, 60.0),
        FixtureKind::Drive => (100.0, 290.0),
        FixtureKind::Heart => (110.0, 220.0),
        FixtureKind::Anchor => (16.0, 34.0),
        FixtureKind::Ram => (20.0, 44.0),
        FixtureKind::Lifter => (22.0, 44.0),
        FixtureKind::Breaker => (32.0, 52.0),
        FixtureKind::Gunship | FixtureKind::Raider | FixtureKind::Spotter => (32.0, 34.0),
        FixtureKind::Rocket => (0.1, 0.1),
        FixtureKind::Ankle => (19.0, 43.0),
        FixtureKind::Lock => (12.0, 29.0),
        FixtureKind::Furnace => (30.0, 100.0),
        FixtureKind::Mast => (5.0, 52.0),
        FixtureKind::Stay => (8.0, 16.0),
        FixtureKind::Shelf => (15.0, 12.0),
        FixtureKind::Glare => (6.0, 12.0),
        FixtureKind::Mine | FixtureKind::Cradle => (5.0, 10.0),
        // stakes.rs draws those.
        FixtureKind::OurCell | FixtureKind::TheirCell => (5.0, 11.0),
    }
}

/// The plain look: a drum for each and a bar that points.
fn put_up(
    mut commands: Commands,
    sim: Res<Sim>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut built: Local<Option<(Place, Entity)>>,
) {
    if built.is_some_and(|(place, _)| place == sim.place()) {
        return;
    }
    if let Some((_, old)) = built.take() {
        commands.entity(old).despawn();
    }
    let root = commands.spawn((Plain, Transform::default(), Visibility::default())).id();
    *built = Some((sim.place(), root));
    let paint = |color: Color| StandardMaterial { base_color: color, perceptual_roughness: 0.8, ..default() };
    // What a battle is fought over isn't of the place, and stakes.rs has it.
    let of_the_place = sim.world.fixtures().iter().enumerate().filter(|_| sim.world.contest.is_none());
    for (of, fixture) in of_the_place {
        let (radius, height) = size(fixture);
        let color = if fixture.kind.is_gun() { Color::srgb(0.5, 0.16, 0.1) } else { Color::srgb(0.62, 0.42, 0.1) };
        let material = MeshMaterial3d(materials.add(paint(color)));
        let foot = vec3(fixture.position);
        let drum = meshes.add(Cylinder::new(radius, height));
        let piece = |moves, up| Piece { of, moves, up, stays: false };
        let middle = Transform::from_translation(foot + Vec3::Y * height / 2.0);
        commands.spawn((piece(Moves::Along, height / 2.0), Mesh3d(drum), material.clone(), middle, ChildOf(root)));
        if fixture.kind.is_gun() {
            let bar = meshes
                .add(Cuboid::new(radius * 0.3, radius * 0.3, radius * 2.6).mesh().build().translated_by(Vec3::NEG_Z * radius));
            let place = Transform::from_translation(vec3(fixture.muzzle()));
            commands.spawn((piece(Moves::Points, place.translation.y - foot.y), Mesh3d(bar), material, place, ChildOf(root)));
        }
    }
}

/// The detailed look. Runs when the place is built.
pub fn dress(mut commands: Commands, sim: Res<Sim>, root: Res<Root>, mut workshop: Workshop) {
    use Moves::{Along, Points, Round};
    // What a gun stood on in space drifts away with the rest.
    let grounded = !sim.in_space();
    for (of, fixture) in sim.world.fixtures().iter().enumerate() {
        let base = grounded && !is_on_the_ship(&sim, fixture) && sim.world.last_stand().is_none();
        let parts: &[(&str, Moves, bool)] = match fixture.kind {
            FixtureKind::Needle => &[("gun_base", Along, base), ("needle", Points, false)],
            FixtureKind::Scythe => &[("gun_base", Along, base), ("scythe", Points, false)],
            FixtureKind::Rake => &[("gun_base", Along, base), ("rake", Points, false)],
            FixtureKind::Generator => &[("generator", Along, false)],
            // Their shells, the braces themselves and all that falls with the lamp are in beacon.rs.
            FixtureKind::Dynamo => &[("dynamo", Along, true), ("dynamo_heart", Along, false)],
            FixtureKind::Brace => &[("brace_foot", Along, true)],
            FixtureKind::Hinge => &[("hinge", Along, false)],
            FixtureKind::Lamp => &[("lamp_house", Along, false), ("lamp_lens", Points, false)],
            FixtureKind::Drive => &[("drive", Along, false)],
            FixtureKind::Heart => &[("heart", Along, false)],
            FixtureKind::Breaker => &[("breaker", Round, false), ("breaker_gun", Points, false)],
            FixtureKind::Gunship | FixtureKind::Raider | FixtureKind::Spotter => {
                &[("gunship", Round, false), ("gunship_gun", Points, false)]
            }
            FixtureKind::Anchor => &[("anchor", Along, false)],
            FixtureKind::Ram => &[("ram", Along, false)],
            FixtureKind::Ankle => &[("ankle", Along, false)],
            FixtureKind::Lock => &[("lock", Along, false)],
            FixtureKind::Furnace => &[("furnace", Along, false)],
            FixtureKind::Mast => &[("mast", Round, false)],
            FixtureKind::Stay => &[("stay", Along, false)],
            // It is a part of what the place is made of.
            FixtureKind::Rocket
            | FixtureKind::Lifter
            | FixtureKind::Shelf
            | FixtureKind::Glare
            | FixtureKind::Mine
            | FixtureKind::Cradle => &[],
            // They come down in the middle of a battle. stakes.rs has them.
            FixtureKind::OurCell | FixtureKind::TheirCell => &[],
        };
        for &(name, moves, stays) in parts {
            let at = vec3(if moves == Points { fixture.muzzle() } else { fixture.position });
            let Some(pieces) = workshop.pieces(name) else {
                warn!("no model for {name}. art/blender/cape.py, gravamen.py, spaceport.py and ostinato.py make them.");
                continue;
            };
            for (mesh, slot) in pieces {
                let paint = workshop.paint(&slot);
                // The heart is as large as the head that it is in, about its own middle.
                let (scale, sinks) = if fixture.kind == FixtureKind::Heart { (1.5, 55.0) } else { (1.0, 0.0) };
                let piece = Piece { of, moves, up: (at - vec3(fixture.position)).y - sinks, stays };
                let place = Transform::from_translation(at - Vec3::Y * sinks).with_scale(Vec3::splat(scale));
                let mut spawned = commands.spawn((piece, Mesh3d(mesh), MeshMaterial3d(paint), place, ChildOf(root.0)));
                if slot.starts_with("beacon") || matches!(slot.as_str(), "grave_hot" | "tread_hot") {
                    spawned.insert(NotShadowCaster);
                }
            }
        }
    }
}

/// What falls out of the sky once it is shot down.
fn flies(kind: FixtureKind) -> bool {
    matches!(kind, FixtureKind::Gunship | FixtureKind::Raider | FixtureKind::Spotter)
}

/// Whether it is on the ship that waits for a rocket, and comes and goes with that.
fn is_on_the_ship(sim: &Sim, fixture: &Fixture) -> bool {
    sim.world.rocket().is_some() && fixture.position.z < -1_500 && fixture.position.y > 1_000
}

/// Turns every gun to where it points, a little behind it, and takes away what has been destroyed.
fn point(
    time: Res<Time>,
    (sim, all_shown): (Res<Sim>, Res<Shown>),
    (ascent, air, stride, rending, toppled): (Res<Ascent>, Res<Outrush>, Res<Stride>, Res<Rending>, Res<Toppled>),
    mut pieces: Query<(&Piece, &mut Transform, &mut Visibility)>,
    mut fell: Local<Vec<Option<f32>>>,
) {
    let now = time.elapsed_secs();
    // Since when each of them has been gone.
    fell.resize(sim.world.fixtures().len(), None);
    for (fell, fixture) in fell.iter_mut().zip(sim.world.fixtures()) {
        *fell = if fixture.standing() { None } else { fell.or(Some(now)) };
    }
    let share = 1.0 - (-time.delta_secs() * 14.0).exp();
    let on_the_ground = sim.world.rocket().is_none_or(|launch| launch.lifted.is_none());
    for (piece, mut place, mut visibility) in &mut pieces {
        let Some(fixture) = sim.world.fixtures().get(piece.of) else { continue };
        // On something that walks they lean with it.
        if let Some(on) = stride.under(&sim.world, piece.of) {
            place.translation = on.transform_point(Vec3::Y * piece.up);
            let mut to = on.rotation;
            if piece.moves == Moves::Points {
                let way = on.rotation.inverse() * vec3(fixture.points());
                to *= Transform::default().looking_to(way, Vec3::Y).rotation;
                to = if fixture.standing() { place.rotation.slerp(to, share) } else { place.rotation };
            }
            place.rotation = to;
            visibility.set_if_neq(if (fixture.standing() || piece.stays) && stride.stands() {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
            continue;
        }
        // The lamp of a lighthouse goes where that goes.
        if let Some(moved) = toppled.moved(fixture) {
            let to = Transform::default().looking_to(vec3(fixture.points()), Vec3::Y).rotation;
            let stood = Transform::from_translation(vec3(fixture.position) + Vec3::Y * piece.up);
            *place = moved * stood.with_rotation(if piece.moves == Moves::Points { to } else { Quat::IDENTITY });
            visibility.set_if_neq(Visibility::Inherited);
            continue;
        }
        // Some of them fall.
        let mut foot = all_shown.0.get(sim.world.first_fixture() + piece.of).map_or(vec3(fixture.position), |at| at.position);
        let falls = fell[piece.of].map(|since| now - since).filter(|_| flies(fixture.kind));
        let shows = if is_on_the_ship(&sim, fixture) {
            foot += ascent.ship_off().unwrap_or_default();
            fixture.standing() && ascent.ship.is_some() && ascent.wrecked.is_none()
        } else {
            match fixture.kind {
                // They come up from below, and are gone some seconds after they were shot down.
                FixtureKind::Gunship => {
                    ascent.engines > 0.0 && !on_the_ground && !fixture.shut && falls.is_none_or(|since| since < FALLS)
                }
                // These lie where they came down, which is not for long.
                FixtureKind::Raider | FixtureKind::Spotter => on_the_ground && !fixture.shut && foot.y > -30.0,
                FixtureKind::Breaker => fixture.standing() && on_the_ground,
                // It goes with what it held up.
                FixtureKind::Stay => {
                    let before = sim.world.fixtures()[..piece.of].iter().filter(|other| other.kind == FixtureKind::Stay);
                    fixture.standing() && sim.world.over_the_gun(before.count()).is_some_and(|(_, stands)| stands)
                }
                _ => {
                    let there = outrush::has_come(&air) && halyard::carries(&rending, &sim.world, foot);
                    (fixture.standing() || piece.stays) && there
                }
            }
        };
        visibility.set_if_neq(if shows { Visibility::Inherited } else { Visibility::Hidden });
        if place.translation != foot + Vec3::Y * piece.up {
            place.translation = foot + Vec3::Y * piece.up;
        }
        if piece.moves == Moves::Round {
            let ahead = Quat::from_rotation_y(f32::from(fixture.yaw) / 65_536.0 * std::f32::consts::TAU);
            // One that was shot down goes over on its side.
            let over =
                falls.map_or(Quat::IDENTITY, |since| Quat::from_rotation_z(0.9 * since) * Quat::from_rotation_x(-0.5 * since));
            place.rotation = ahead * over;
        }
        if piece.moves == Moves::Points && fixture.standing() {
            let to = Transform::default().looking_to(vec3(fixture.points()), Vec3::Y).rotation;
            if place.rotation.angle_between(to) > 0.0005 {
                place.rotation = place.rotation.slerp(to, share);
            }
        }
    }
}

fn catch_fire(time: Res<Time>, sim: Res<Sim>, mut happened: MessageReader<Happened>, mut fires: ResMut<Fires>) {
    // What burned on the ground is left behind there.
    let lifts = sim.world.rocket().and_then(|launch| launch.lifted).is_some_and(|tick| fires.last_tick <= tick);
    if sim.world.tick < fires.last_tick || lifts {
        fires.all.clear();
    }
    fires.last_tick = sim.world.tick;
    let now = time.elapsed_secs();
    for Happened(event) in happened.read() {
        let EventKind::Destroyed { .. } = event.kind else { continue };
        let Some(index) = event.mech.checked_sub(sim.world.first_fixture()) else { continue };
        let Some(fixture) = sim.world.fixtures().get(index) else { continue };
        /// How long most of them smoke.
        const BURNS: f32 = 40.0;
        let (size, blasts, burns) = match fixture.kind {
            FixtureKind::Lamp => (5.0, 26, BURNS),
            FixtureKind::Generator => (2.6, 9, BURNS),
            FixtureKind::Dynamo => (3.0, 12, BURNS),
            FixtureKind::Brace => (2.2, 8, BURNS),
            FixtureKind::Hinge => (3.0, 12, 5.0),
            // They break away, and leave nothing behind that could smoke.
            FixtureKind::Drive => (9.0, 24, 5.0),
            // Most of its end is in descent.rs.
            FixtureKind::Heart => (7.0, 6, 3.0),
            FixtureKind::Anchor => (2.4, 8, 8.0),
            FixtureKind::Ram => (3.0, 12, 8.0),
            // It leaves with the carrier, on fire or not.
            FixtureKind::Lifter => (3.2, 14, 14.0),
            FixtureKind::Breaker => (3.4, 12, BURNS),
            FixtureKind::Gunship | FixtureKind::Raider | FixtureKind::Spotter => (2.4, 7, 1.6),
            // It has an end of its own, in liftoff.rs.
            FixtureKind::Rocket => continue,
            // What walks on leaves its smoke behind. ostinato.rs has the rest.
            FixtureKind::Ankle => (3.4, 9, 6.0),
            FixtureKind::Lock => (2.2, 6, 5.0),
            FixtureKind::Furnace => (5.0, 14, 12.0),
            FixtureKind::Mast => (1.8, 7, 2.0),
            FixtureKind::Stay => (1.6, 6, 5.0),
            // The rest of the gun goes up soon after the last of them.
            FixtureKind::OurCell | FixtureKind::TheirCell => (1.5, 4, 4.0),
            _ => (1.0, 2, if sim.in_space() { 5.0 } else { BURNS }),
        };
        let up = match fixture.kind {
            FixtureKind::Drive => 168.0,
            FixtureKind::Heart => 110.0,
            FixtureKind::Ram => 22.0,
            FixtureKind::Furnace => 50.0,
            _ => 5.0 * size,
        };
        fires.all.push(Fire {
            at: vec3(fixture.position) + Vec3::Y * up,
            size,
            since: now,
            blasts,
            next: now,
            smoke: now,
            burns,
        });
    }
}

fn blaze(
    time: Res<Time>,
    look: Res<Look>,
    view: Single<&Transform, With<ChaseCamera>>,
    mut fires: ResMut<Fires>,
    mut fx: ResMut<Fx>,
    mut loose: ResMut<Loose>,
    mut combat: ResMut<Combat>,
) {
    /// How far off the smoke of one is still seen.
    const FAR: f32 = 3_200.0;
    let now = time.elapsed_secs();
    let art = look.shown == Style::Art;
    let Fires { all, dice, .. } = &mut *fires;
    all.retain(|fire| now - fire.since < fire.burns);
    for fire in all.iter_mut() {
        let first = fire.next == fire.since;
        while fire.blasts > 0 && fire.next <= now {
            // The first is where it stood, and the rest are all over it.
            let off = if first && fire.blasts > 1 { Vec3::ZERO } else { dice.ball() * Vec3::new(9.0, 8.0, 9.0) * fire.size };
            let power = fire.size * dice.range(0.6, 1.0);
            fire.blasts -= 1;
            fire.next += dice.range(0.06, 0.22) * fire.size.sqrt();
            let at = fire.at + off;
            if art {
                fx.explosion(at, 13.0 * power, dice);
                for _ in 0..5 {
                    let away = (dice.ball() + Vec3::Y * 0.6) * dice.range(20.0, 60.0) * fire.size.sqrt();
                    let born = fx.now;
                    loose.throw(Thing::Shard, at + dice.ball() * 3.0, away, dice.range(0.9, 2.2) * fire.size.sqrt(), true, born);
                }
            } else {
                combat.explode(at, 3.2 * power, Vec3::new(2.8, 1.4, 0.6));
            }
            combat.flash(at, Vec3::new(1.0, 0.62, 0.3), 3.0e8 * power * power, 0.5);
        }
        if !art || fire.smoke > now || fire.at.distance(view.translation) > FAR {
            continue;
        }
        fire.smoke = now + 0.2;
        let left = 1.0 - (now - fire.since) / fire.burns;
        let born = fx.now;
        let smoke = Puff {
            kind: Kind::Smoke,
            born,
            life: dice.range(2.6, 3.8),
            at: fire.at + dice.ball() * 3.0 * fire.size - Vec3::Y * 3.0 * fire.size,
            velocity: Vec3::new(9.0 + dice.spread(2.0), dice.range(12.0, 18.0) * fire.size.sqrt(), 3.0),
            drag: 0.25,
            size: Vec2::new(3.0, 14.0) * fire.size,
            color: Vec3::splat(0.045),
            hide: 0.62 * left.min(0.5) * 2.0,
            seed: dice.unit(),
            weight: 0.0,
        };
        fx.puff(smoke);
        fx.puff(Puff {
            kind: Kind::Fire,
            life: dice.range(0.5, 0.9),
            size: Vec2::new(3.6, 2.0) * fire.size,
            color: Vec3::splat(1.1),
            velocity: smoke.velocity * 0.6,
            hide: 0.9 * left,
            ..smoke
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_gun_has_its_models() {
        let file = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../mech-assets/assets/models/cape.glb")).unwrap();
        let length = u32::from_le_bytes(file[12..16].try_into().unwrap()) as usize;
        let text = std::str::from_utf8(&file[20..20 + length]).unwrap();
        for name in ["gun_base", "needle", "scythe", "rake", "lamp_house", "lamp_lens", "gate", "rim"] {
            assert!(text.contains(&format!("\"{name}\"")), "art/blender/cape.py has to make {name}");
        }
        let file = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../mech-assets/assets/models/keep.glb")).unwrap();
        let length = u32::from_le_bytes(file[12..16].try_into().unwrap()) as usize;
        let text = std::str::from_utf8(&file[20..20 + length]).unwrap();
        for name in ["dynamo", "dynamo_heart", "brace_foot", "hinge"] {
            assert!(text.contains(&format!("\"{name}\"")), "art/blender/keep.py has to make {name}");
        }
        let file = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../mech-assets/assets/models/spaceport.glb")).unwrap();
        let length = u32::from_le_bytes(file[12..16].try_into().unwrap()) as usize;
        let text = std::str::from_utf8(&file[20..20 + length]).unwrap();
        let guns = ["gun_base", "needle", "scythe", "rake", "generator", "breaker", "breaker_gun", "gunship", "gunship_gun"];
        for name in guns {
            assert!(text.contains(&format!("\"{name}\"")), "art/blender/spaceport.py has to make {name}");
        }
    }
}
