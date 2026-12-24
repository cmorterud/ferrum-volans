//! The flight to a place, frame by frame or a few moments of it. There is nothing here but the flight.
//!
//!     cargo run --release -p art-viewer -- flight <folder> <place>             all of it, 30 pictures a second
//!     cargo run --release -p art-viewer -- flight <folder> <place> 0.6 2.4 5   only these seconds of it

use bevy::{
    mesh::MeshTag,
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
};
use mech_art::{
    extras::Extras,
    fx::{Burns, FxMaterial},
    kit::{Kit, ZONES},
    marks::Marks,
    mech::Mech,
    models::Workshop,
    places::Place,
    sky::SkyImages,
    surfaces::{LIONFISH, Livery},
    voyage::{self, Goal, Piece, Voyage, VoyageMaterial},
};

use crate::Job;

const FRAME: f32 = 1.0 / 30.0;

/// The seconds to draw, or all if there are none, and how far it is.
#[derive(Resource)]
pub struct Flight {
    pub place: Place,
    pub moments: Vec<f32>,
    pub time: f32,
}

#[derive(Component)]
struct Rides(usize);

pub fn place(name: &str) -> Place {
    match name {
        "drum" => Place::Drum,
        "bulkhead" => Place::Bulkhead,
        "refinery" => Place::Refinery,
        "forge" => Place::Forge,
        "tether" => Place::Tether,
        "drift" => Place::Drift,
        "headlong" => Place::Headlong,
        "candlemas" => Place::Candlemas,
        "gravamen" => Place::Gravamen,
        "glacier" => Place::Glacier,
        "shipfall" => Place::Shipfall,
        "frozen-sea" => Place::FrozenSea,
        "cape" => Place::Cape,
        "spaceport" => Place::Spaceport,
        "outskirts" => Place::Outskirts,
        _ => Place::Colony,
    }
}

pub fn plugin(app: &mut App) {
    app.add_systems(Update, (raise, fly).chain());
}

fn raise(
    mut commands: Commands,
    flight: Res<Flight>,
    voyage: Option<Res<Voyage>>,
    mut workshop: Workshop,
    sky: Res<SkyImages>,
    mut skies: ResMut<Assets<VoyageMaterial>>,
    mut effects: ResMut<Assets<FxMaterial>>,
    mut images: ResMut<Assets<Image>>,
    camera: Single<Entity, With<Camera3d>>,
) {
    if voyage.is_some() || !workshop.models.is_ready() {
        return;
    }
    commands.entity(*camera).insert((voyage::layers(), sky.camera().1));
    let goal = Goal::of(flight.place);
    let mut voyage = Voyage::new(goal);
    let root = voyage::raise(&mut commands, &goal, &mut workshop, &sky, &mut skies, (&mut effects, &mut images));
    let grey = Livery { armor: Vec3::new(0.3, 0.31, 0.3), accent: Vec3::new(0.07, 0.16, 0.3), ..LIONFISH };
    for (index, livery) in [LIONFISH, grey, grey].into_iter().enumerate() {
        let kit = Kit::default();
        let mech = workshop.mech(&mut commands, root, &[livery; ZONES], &kit, &Marks::default(), &Extras::default());
        commands.entity(mech).insert(Rides(index));
        voyage.joins(Burns::default());
    }
    commands.insert_resource(voyage);
}

fn fly(
    mut commands: Commands,
    mut job: ResMut<Job>,
    mut flight: ResMut<Flight>,
    voyage: Option<ResMut<Voyage>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut skies: ResMut<Assets<VoyageMaterial>>,
    mut mechs: Query<(&mut Mech, &Rides)>,
    mut camera: Single<(&mut Transform, &mut Projection), With<Camera3d>>,
    mut pieces: Query<
        (&Piece, &mut Transform, Option<&Mesh3d>, Option<&MeshMaterial3d<VoyageMaterial>>, Option<&mut PointLight>),
        Without<Camera3d>,
    >,
    mut parts: Query<&mut Transform, (Without<Camera3d>, Without<Piece>)>,
    children: Query<&Children>,
    mut tags: Query<&mut MeshTag>,
    mut exit: MessageWriter<AppExit>,
) {
    let Some(mut voyage) = voyage.filter(|_| !mechs.is_empty()) else { return };
    // A few frames first, so that nothing is missing in what is kept.
    job.warm += 1;
    if flight.time < 0.0 {
        job.asked += 1;
        if job.asked > 12 {
            exit.write(AppExit::Success);
        }
        return;
    }
    let step = if job.warm > 4 { FRAME } else { 0.0 };
    // What nobody asked for is flown but not drawn.
    let mut first = true;
    let wanted = loop {
        if !std::mem::take(&mut first) {
            let (view, _) = voyage.view();
            voyage.flames(&view, &camera.1, step);
        }
        flight.time += step;
        voyage.go_on(step, true);
        for (mut mech, rides) in &mut mechs {
            voyage.ride(rides.0, &mut mech, step);
        }
        let time = flight.time;
        let wanted = flight.moments.is_empty() || flight.moments.iter().any(|at| (at - time).abs() < FRAME * 0.5);
        if wanted || step == 0.0 || voyage.is_over() {
            break wanted && step > 0.0;
        }
    };
    for (mech, _) in &mechs {
        for (name, entity, place) in mech.placed() {
            if let Ok(mut at) = parts.get_mut(entity) {
                *at = place;
            }
            for child in children.get(entity).into_iter().flatten() {
                if let Ok(mut tag) = tags.get_mut(*child) {
                    tag.set_if_neq(MeshTag::new(mech.tag(name)));
                }
            }
        }
    }
    let (view, wide) = voyage.view();
    *camera.0 = view;
    if let Projection::Perspective(lens) = &mut *camera.1 {
        lens.fov = wide;
    }
    for (piece, mut place, mesh, paint, light) in &mut pieces {
        match piece {
            Piece::Sky => {
                place.translation = view.translation;
                if let Some(mut paint) = paint.and_then(|paint| skies.get_mut(paint)) {
                    paint.skies = voyage.skies();
                }
            }
            Piece::Thing => *place = voyage.thing().unwrap_or_default(),
            Piece::Flames => {
                let flames = voyage.flames(&view, &camera.1, step);
                let _ = meshes.insert(mesh.expect("it has one").id(), flames);
            }
            Piece::EngineLight => {
                let first = mechs.iter().find(|(_, rides)| rides.0 == 0).expect("somebody flies");
                let (at, strong) = voyage.shine(first.0);
                place.translation = at;
                light.expect("it is one").intensity = strong;
            }
        }
    }
    let time = flight.time;
    if wanted {
        job.asked = 1;
        job.frame += 1;
        let file = format!("{}/{:04}.jpg", job.out, (time / FRAME).round() as u32);
        commands.spawn(Screenshot::image(job.image.clone())).observe(save_to_disk(file));
        info!("{time:.2}, covered {:.2}", voyage.covered());
    }
    if voyage.is_over() {
        flight.time = -1.0;
    }
}
