//! Cuts mechs in two while somebody films it: `art-viewer -- sliced <folder> [scene]`. A sixtieth of a second at a
//! time, so that the pictures repeat. The scene is `row`, `0` to `3` for one of the row
//! from near by, or `hole` for holes blown into a building. With `few` in
//! front of it there are only a few pictures, to see how it comes along.

use crate::{Extra, Job};
use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
    time::TimeUpdateStrategy,
};
use mech_art::{
    fx::Dice,
    fx::Fx,
    mech::{Drive, Mech},
    moves::STEP,
    severed::{self, Bench, Breakable, Goes, Made, Severing, Standing, lump},
    shadows::Caster,
    slice::Plane,
    surfaces::{ColonyMaterial, FrostMaterial},
};
use std::time::Duration;

/// When the blade goes through, and when the film ends, in seconds.
const CUT: f32 = 0.35;
const ENDS: f32 = 3.6;

#[derive(Resource, Default)]
pub struct Film {
    t: f32,
    warm: u32,
    frame: u32,
    after: u32,
    cut: bool,
    holes: usize,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Film>().insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(STEP)));
}

/// The building that holes are blown into in the scene `hole`, as the corners of its box.
pub const TOWER: (Vec3, Vec3) = (Vec3::new(-28.0, 0.0, -96.0), Vec3::new(28.0, 95.0, -40.0));
/// When each hole is, its middle, and half its size: two of the great shell gun's and one of the two-handed beam's.
const HOLES: [(f32, Vec3, Vec3); 3] = [
    (CUT, Vec3::new(-13.0, 9.0, -47.0), Vec3::new(7.0, 10.0, 9.0)),
    (1.3, Vec3::new(10.0, 30.0, -47.0), Vec3::new(7.0, 7.0, 9.0)),
    (2.3, Vec3::new(12.0, 11.0, -49.0), Vec3::new(11.0, 12.0, 11.0)),
];

/// How each of the row is cut: a place on it, and the way out of the plane.
const CUTS: [(Vec3, Vec3); 4] = [
    (Vec3::new(0.0, 9.6, 0.0), Vec3::new(0.62, 1.0, 0.1)),
    (Vec3::new(0.35, 9.0, 0.0), Vec3::new(1.0, 0.13, 0.06)),
    (Vec3::new(0.0, 8.1, 0.0), Vec3::new(-0.05, 1.0, 0.22)),
    (Vec3::new(0.0, 11.0, 0.0), Vec3::new(-1.0, 0.75, 0.0)),
];

pub fn run(
    mut commands: Commands,
    film: Option<ResMut<Film>>,
    job: Option<Res<Job>>,
    built: Option<Res<crate::Built>>,
    time: Res<Time>,
    mut fx: ResMut<Fx>,
    mut bench: Bench,
    made: Made,
    mut mechs: Query<(Entity, &mut Mech, &ChildOf, Has<Extra>)>,
    mut severing: Query<&mut Severing>,
    standing: Standing,
    mut tower: Query<&mut Breakable>,
    camera: Single<
        (&mut Transform, &mut Projection, &mut Camera),
        (Without<MeshMaterial3d<ColonyMaterial>>, Without<MeshMaterial3d<FrostMaterial>>, Without<Caster>),
    >,
    mut exit: MessageWriter<AppExit>,
) {
    let (Some(mut film), Some(job), Some(_)) = (film, job, built) else { return };
    fx.now = time.elapsed_secs();
    let close = job.name.chars().last().and_then(|last| last.to_digit(10)).map(|one| one as usize % CUTS.len());
    film.warm += 1;
    if film.warm > 8 {
        film.t += time.delta_secs();
    }
    let t = film.t;
    let ends = if job.name.ends_with("hole") { 6.4 } else { ENDS };
    let row: Vec<Vec3> = (0..CUTS.len()).map(|i| Vec3::new(-39.0 + 26.0 * i as f32, 0.0, -20.0)).collect();
    let hole = job.name.ends_with("hole");
    if hole {
        film.cut = true;
        for (index, (_, mut mech, ..)) in mechs.iter_mut().enumerate() {
            // One stands beside it to show how large it is. The others are out of the picture.
            mech.at = Vec3::new(if index == 0 { -31.0 } else { 300.0 }, 0.0, if index == 0 { -26.0 } else { 300.0 });
            mech.turn = Quat::from_rotation_y(-0.7);
            (mech.grounded, mech.drive) = (true, Drive { aim: 0.6, ..default() });
            mech.step(STEP);
        }
        if let Some((at, middle, half)) = HOLES.get(film.holes)
            && t >= *at
        {
            film.holes += 1;
            let mut dice = Dice(film.holes as u32 * 77 + 5);
            fx.explosion(*middle + Vec3::Z * 8.0, half.x * 1.8, &mut dice);
            // The first and the last go down to the ground.
            let down = if middle.y < 20.0 { 3.0 } else { 0.0 };
            let one = (lump(*middle - Vec3::Y * down, *half + Vec3::Y * down, &mut dice), Goes::Bursts(Vec3::NEG_Z));
            if let Ok(mut tower) = tower.single_mut() {
                tower.waiting.push(one);
            } else if let Some(mut tower) = standing.at(((TOWER.0 + TOWER.1) / 2.0).with_y(0.0)) {
                tower.waiting.push(one);
                commands.spawn((tower, Transform::default(), Visibility::default()));
            }
        }
    }
    if !film.cut {
        for (index, (_, mut mech, ..)) in mechs.iter_mut().enumerate() {
            mech.at = row[index];
            mech.turn = Quat::from_rotation_y(2.9 - 0.18 * index as f32);
            mech.grounded = true;
            mech.drive = Drive { damage: 0.12, aim: 0.6, ..default() };
            mech.step(STEP);
        }
    }
    if t >= CUT && !film.cut {
        film.cut = true;
        for (entity, mech, parent, _) in &mechs {
            let pieces = made.pieces(mech, &mut bench.meshes);
            let (owner, severing) = severed::begin(&mut commands, &mut bench, parent.0, pieces, Vec3::ZERO);
            commands.entity(owner).insert(severing);
            commands.entity(entity).insert(Visibility::Hidden);
        }
    }
    for (index, mut severing) in severing.iter_mut().enumerate() {
        if !severing.is_cut() {
            let (at, out) = CUTS[index];
            let plane = Plane::new(row[index] + at, out);
            severing.along(plane, out.cross(Vec3::NEG_Z).normalize(), 0.22);
        }
    }
    let (mut eye, mut lens, mut shows) = camera.into_inner();
    let (from, at, wide) = if hole {
        (Vec3::new(17.0, 12.0, 20.0), Vec3::new(-2.0, 16.5, -44.0), 52.0)
    } else if let Some(one) = close {
        let aside = if one % 2 == 0 { 9.0 } else { -9.0 };
        (row[one] + Vec3::new(aside, 11.0, 25.0), row[one] + Vec3::new(0.0, 7.2, 0.0), 44.0)
    } else {
        (Vec3::new(4.0, 13.0, 34.0), Vec3::new(0.0, 6.8, -20.0), 50.0)
    };
    *eye = Transform::from_translation(from).looking_at(at, Vec3::Y);
    if let Projection::Perspective(lens) = &mut *lens {
        lens.fov = f32::to_radians(wide);
    }
    // Thirty pictures a second.
    let apart = if job.name.contains("few") { 16 } else { 2 };
    let every = ((t / STEP).round() as u32).is_multiple_of(apart);
    let take = film.warm > 8 && every && t < ends;
    shows.is_active = take || film.warm < 8;
    if take {
        film.frame += 1;
        let file = format!("{}/{:04}.png", job.out, film.frame);
        commands.spawn(Screenshot::image(job.image.clone())).observe(save_to_disk(file));
    }
    if t >= ends {
        film.after += 1;
        if film.after > 10 {
            exit.write(AppExit::Success);
        }
    }
}
