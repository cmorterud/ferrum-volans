//! A firing range: every weapon against a mech, a wall and the deck, drawn a sixtieth of a second at
//! a time so that the pictures repeat. `art-viewer -- range <folder> [scene]`.

use crate::{Extra, Job};
use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
    time::TimeUpdateStrategy,
};
use mech_art::{
    fx::Fx,
    ice::Face,
    impacts::{Impact, Impacts, Shot, Surface, Weapon},
    loose::Loose,
    mech::{Drive, Mech},
    moves::STEP,
    places::Block,
    scars::{Mark, Scar, Scars},
};
use std::time::Duration;

/// The building to shoot at: where its foot stands and how big it is.
pub const WALL: (Vec3, Vec3) = (Vec3::new(60.0, 0.0, -40.0), Vec3::new(56.0, 60.0, 56.0));

/// The wall as a block of the arena.
pub fn wall(ice: bool) -> Block {
    let (foot, size) = WALL;
    Block { min: foot - size * Vec3::new(0.5, 0.0, 0.5), max: foot + size * Vec3::new(0.5, 1.0, 0.5), ice }
}
const TARGET: Vec3 = Vec3::new(0.0, 0.0, -34.0);

/// One shot: when, with what, and from where to where.
type Plan = (f32, Weapon, Vec3, Vec3);

/// Just after each of a row of strikes, a moment later, and once all of it is cold.
const ROW: &[f32] = &[0.15, 0.35, 1.07, 1.35, 1.96, 2.2, 2.86, 3.1, 5.0, 19.0];

#[derive(Clone, Copy, PartialEq)]
enum Camera {
    Target,
    Wounds,
    Wall,
    Deck,
    Gun,
}

struct Show {
    name: &'static str,
    camera: Camera,
    shots: Vec<Plan>,
    /// The gun the near mech fires, and until when.
    gun: Option<(Weapon, f32)>,
    /// When to take a picture, in seconds.
    pictures: &'static [f32],
}

const PLASMA: Weapon = Weapon::Plasma { warm: false };

fn shows() -> Vec<Show> {
    let from = Vec3::new(6.0, 16.0, 90.0);
    let on = |x: f32, y: f32| TARGET + Vec3::new(x, y, 0.0);
    let mut fight = vec![
        (0.7, Weapon::Beam, from, on(0.4, 11.5)),
        (1.15, PLASMA, from, on(-2.0, 5.0)),
        (1.6, Weapon::Shell, from, on(3.0, 12.0)),
    ];
    fight.extend((0..18).map(|k| {
        let k = k as f32;
        (0.1 + k * 0.083, Weapon::Rotary, from, on((k * 2.4).sin() * 2.6, 7.0 + (k * 1.7).cos() * 4.5))
    }));
    fight.extend((0..8).map(|k| {
        let k = k as f32;
        (2.1 + k * 0.04, Weapon::Missile, on(-40.0 + 10.0 * k, 40.0) + Vec3::Z * 60.0, on((k * 1.9).sin() * 3.5, 4.0 + 1.3 * k))
    }));
    let mut wounds = vec![
        (0.1, Weapon::Beam, from, on(0.9, 11.6)),
        (0.12, Weapon::Shell, from, on(-4.6, 12.6)),
        (0.14, PLASMA, from, on(2.2, 5.6)),
        (0.16, Weapon::Missile, from, on(-1.8, 6.4)),
    ];
    wounds.extend((0..14).map(|k| {
        let k = k as f32;
        (0.05 + k * 0.01, Weapon::Rotary, from, on(-2.4 + k * 0.42, 9.6 + (k * 2.1).sin() * 1.6))
    }));
    // The side of the building that faces +z.
    let face = WALL.0 + Vec3::Z * WALL.1.z / 2.0;
    let wall = |x: f32, y: f32| face + Vec3::new(x, y, 0.0);
    let gun = face + Vec3::new(-14.0, 14.0, 120.0);
    let row = |at: &dyn Fn(f32, f32) -> Vec3| {
        let mut row = vec![
            (0.1, Weapon::Beam, gun, at(-19.0, 0.0)),
            (1.0, Weapon::Shell, gun, at(-4.0, 0.0)),
            (1.9, Weapon::Missile, gun, at(11.0, 0.0)),
            (2.8, PLASMA, gun, at(22.0, 0.0)),
        ];
        row.extend((0..16).map(|k| {
            let k = k as f32;
            (0.05 + k * 0.01, Weapon::Rotary, gun, at(-24.0 + k * 3.1, 8.5 + (k * 1.9).sin() * 1.5))
        }));
        row
    };
    let ground = |x: f32, y: f32| Vec3::new(x - 4.0, 0.0, 26.0 - y);
    let mut deck = row(&ground);
    for shot in &mut deck {
        shot.2 = shot.3 + Vec3::new(10.0, 60.0, 50.0);
    }
    let show = |name, camera, shots, gun, pictures| Show { name, camera, shots, gun, pictures };
    vec![
        show("mech", Camera::Target, fight, None, &[0.2, 0.72, 0.8, 1.0, 1.2, 1.62, 1.75, 2.3, 2.7, 3.6]),
        show("wounds", Camera::Wounds, wounds, None, &[2.6, 16.0]),
        show("wall", Camera::Wall, row(&|x, y| wall(x, y + 13.0)), None, ROW),
        show("deck", Camera::Deck, deck.clone(), None, ROW),
        show("ice", Camera::Deck, deck.clone(), None, ROW),
        show("ice-wall", Camera::Wall, row(&|x, y| wall(x, y + 13.0)), None, ROW),
        show("rotary", Camera::Gun, Vec::new(), Some((Weapon::Rotary, 1.5)), &[0.36, 0.85, 1.46]),
        show("great-gun", Camera::Gun, Vec::new(), Some((Weapon::Shell, 0.4)), &[0.23, 0.3, 0.45, 0.9]),
    ]
}

#[derive(Resource)]
pub struct Range {
    shows: Vec<Show>,
    now: usize,
    t: f32,
    taken: usize,
    left: u32,
    warm: u32,
    begun: f32,
}

pub fn plugin(app: &mut App) {
    let wanted = app.world().resource::<Job>().name.clone();
    let mut shows = shows();
    if let Some(name) = wanted.strip_prefix("range ") {
        shows.retain(|show| show.name == name);
    } else {
        // Those need another place.
        shows.retain(|show| !show.name.starts_with("ice"));
    }
    assert!(!shows.is_empty(), "no such scene");
    app.insert_resource(Range { shows, now: 0, t: 0.0, taken: 0, left: 0, warm: 0, begun: 0.0 })
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(STEP)));
}

fn mark(weapon: Weapon) -> Mark {
    match weapon {
        Weapon::Rotary | Weapon::Slug => Mark::Bullet,
        Weapon::Shell => Mark::Shell,
        Weapon::Beam | Weapon::Ray => Mark::Beam,
        Weapon::Missile => Mark::Blast,
        Weapon::Plasma { warm: false } => Mark::PlasmaCool,
        Weapon::Plasma { warm: true } => Mark::PlasmaWarm,
    }
}

const COOL: Vec3 = Vec3::new(0.5, 1.7, 4.6);

pub fn run(
    mut commands: Commands,
    range: Option<ResMut<Range>>,
    job: Option<Res<Job>>,
    built: Option<Res<crate::Built>>,
    time: Res<Time>,
    mut fx: ResMut<Fx>,
    mut impacts: ResMut<Impacts>,
    mut loose: ResMut<Loose>,
    mut scars: ResMut<Scars>,
    mut mechs: ParamSet<(Query<&mut Mech, Without<Extra>>, Query<(Entity, &mut Mech), With<Extra>>, Query<&Mech>)>,
    camera: Single<(&mut Transform, &mut Projection, &mut bevy::camera::Camera)>,
    mut exit: MessageWriter<AppExit>,
    mut pace: ResMut<TimeUpdateStrategy>,
    faces: Query<(&Face, &GlobalTransform)>,
) {
    let (Some(mut range), Some(job), Some(_)) = (range, job, built) else { return };
    let range = &mut *range;
    let (mut eye, mut lens, mut film) = camera.into_inner();
    fx.now = time.elapsed_secs();
    let before = range.t;
    // The first frames only get pipelines ready.
    range.warm += 1;
    if range.warm > 6 {
        range.t += time.delta_secs();
    }
    let Some(show) = range.shows.get(range.now) else {
        range.left += 1;
        if range.left > 8 {
            exit.write(AppExit::Success);
        }
        return;
    };
    let t = range.t;
    let passed = |at: f32| before < at && t >= at;
    if t == STEP {
        range.begun = fx.now;
    }

    let mut shooter = mechs.p0();
    let mut near = shooter.single_mut().expect("the near mech");
    near.drive = Drive { aim: 1.0, barrels: 1.0, heat: 0.2, ..default() };
    near.at = if show.gun.is_some() { Vec3::new(-60.0, 0.0, 60.0) } else { Vec3::new(-300.0, 0.0, 300.0) };
    near.grounded = true;
    near.step(STEP);
    if let Some((weapon, until)) = show.gun {
        let gap = if weapon == Weapon::Rotary { 0.083 } else { 5.0 };
        let shots = |t: f32| ((t - 0.2) / gap).floor();
        if t >= 0.2 && t < until && shots(t) != shots(before) {
            let left = weapon == Weapon::Rotary;
            let (at, breech) = near.gun(left);
            let way = near.direction(if left { "gun_L" } else { "gun_R" }, Vec3::NEG_Z);
            impacts.fire(
                &mut fx,
                &mut loose,
                &Shot {
                    weapon,
                    at,
                    way,
                    carried: Vec3::ZERO,
                    breech: Some(breech),
                    floor: 0.0,
                    icy: false,
                    tint: COOL,
                    power: 1.0,
                },
            );
        }
    }

    let mut targets = mechs.p1();
    let (id, mut target) = targets.single_mut().expect("the target");
    target.at = TARGET;
    target.turn = Quat::from_rotation_y(2.75);
    target.grounded = true;
    target.drive.damage = 0.1;
    target.step(STEP);
    let mut hits = Vec::new();
    for &(_, weapon, from, to) in show.shots.iter().filter(|shot| passed(shot.0)) {
        let way = (to - from).normalize();
        let tint = if weapon == PLASMA { Vec3::new(0.25, 3.0, 2.2) } else { COOL };
        let mut impact = Impact {
            weapon,
            surface: Surface::Deck,
            at: to,
            out: Vec3::Y,
            way,
            carried: Vec3::ZERO,
            part: None,
            tint,
            power: 1.0,
        };
        let scar = |at, out, reach| Scar {
            at,
            out,
            way,
            reach,
            mark: mark(weapon),
            seed: (at.x * 7.31 + at.y * 3.7).fract().abs(),
            born: time.elapsed_secs_wrapped(),
        };
        if matches!(show.camera, Camera::Target | Camera::Wounds) {
            let Some((part, touch)) = target.first_touch(from, way, 400.0) else {
                warn!("{weapon:?} missed");
                continue;
            };
            impact = Impact { surface: Surface::Armor, at: touch.at, out: touch.out, part: Some((id, part)), ..impact };
            target.wound(&mut scars, scar(touch.at, touch.out, mark(weapon).reach(true)));
        } else {
            let ice = show.name.starts_with("ice");
            if ice {
                impact.surface = Surface::Ice;
            }
            if show.camera == Camera::Wall {
                let touch = |(face, stand): (&Face, &GlobalTransform)| face.first_touch(stand, to - way * 4.0, way, 22.0);
                impact = match faces.iter().find_map(touch) {
                    Some(touch) => Impact { at: touch.at, out: touch.out, ..impact },
                    None => Impact { surface: Surface::Plating, out: Vec3::Z, ..impact },
                };
            }
            scars.add(scar(impact.at, impact.out, mark(weapon).reach(false)));
        }
        hits.push(impact);
    }
    let all = mechs.p2();
    for impact in &hits {
        impacts.strike(&mut fx, &mut loose, &all, impact);
    }

    let face = WALL.0 + Vec3::Z * WALL.1.z / 2.0;
    let gun = Vec3::new(-60.0, 0.0, 60.0);
    let (from, at, wide) = match show.camera {
        Camera::Target => (TARGET + Vec3::new(-13.0, 11.0, 34.0), TARGET + Vec3::Y * 9.5, 46.0),
        Camera::Wounds => (TARGET + Vec3::new(-4.0, 10.5, 17.5), TARGET + Vec3::Y * 9.3, 46.0),
        Camera::Wall => (face + Vec3::new(-18.0, 13.0, 44.0), face + Vec3::new(-0.5, 16.0, 0.0), 52.0),
        Camera::Deck => (Vec3::new(-6.0, 21.0, 56.0), Vec3::new(-4.0, 0.0, 21.0), 52.0),
        Camera::Gun => {
            let side = if show.gun.is_some_and(|gun| gun.0 == Weapon::Rotary) { -1.0 } else { 1.0 };
            (gun + Vec3::new(21.0 * side, 10.0, -13.0), gun + Vec3::new(3.0 * side, 7.6, -5.0), 50.0)
        }
    };
    *eye = Transform::from_translation(from).looking_at(at, Vec3::Y);
    impacts.eye = from;
    if let Projection::Perspective(lens) = &mut *lens {
        lens.fov = f32::to_radians(wide);
    }
    // Nothing much happens while things cool.
    let quiet = show.pictures.get(range.taken).is_some_and(|picture| picture - t > 2.0) && show.gun.is_none();
    *pace = TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(if quiet && range.taken > 0 { STEP * 4.0 } else { STEP }));
    let take = show.pictures.get(range.taken).is_some_and(|picture| t >= *picture);
    // Without a graphics card, drawing is what takes the time, so only what is kept is drawn.
    film.is_active = take || range.warm < 6;
    if take {
        let file = format!("{}/{}-{}.png", job.out, show.name, range.taken + 1);
        commands.spawn(Screenshot::image(job.image.clone())).observe(save_to_disk(file));
        range.taken += 1;
    }
    if show.pictures.last().is_some_and(|last| before > *last + STEP * 1.5) {
        (range.now, range.t, range.taken) = (range.now + 1, 0.0, 0);
        scars.clear();
        impacts.clear();
        all.iter().for_each(|mech| mech.heal(&mut scars));
    }
}
