//! The light that a shot throws on whatever it flies past, and a beam on all that it runs along. `blast_light` in the F2
//! panel says how much of it there is.
//!
//! A light costs time on every dot within its reach, so only the few that show the most are real ones.

use crate::Draw;
use crate::combat;
use crate::look::{Look, Style};
use crate::resolution::Resolution;
use crate::view_tuning::ViewTuning;
use bevy::prelude::*;
use mech_art::impacts::Impacts;

const LIGHTS: usize = 5;
/// How strong one has to be for each square meter around it to be worth lighting that.
const DROWNED: f32 = 6_000.0;

#[derive(Clone, Copy)]
struct Glow {
    at: Vec3,
    color: Vec3,
    strength: f32,
}

/// What glows in this frame.
#[derive(Resource, Default)]
pub struct Passing(Vec<Glow>);

#[derive(Component)]
struct Lamp(usize);

pub fn plugin(app: &mut App) {
    app.init_resource::<Passing>()
        .add_systems(Startup, build)
        .add_systems(Update, (clear.before(combat::draw).in_set(Draw::Effects), shine.after(combat::draw).in_set(Draw::Effects)));
}

fn build(mut commands: Commands) {
    for index in 0..LIGHTS {
        let light = PointLight { intensity: 0.0, range: 1.0, radius: 1.0, ..default() };
        commands.spawn((Lamp(index), light, Transform::default(), Visibility::Hidden));
    }
}

fn clear(set: Res<ViewTuning>, resolution: Res<Resolution>, mut passing: ResMut<Passing>, mut impacts: ResMut<Impacts>) {
    passing.0.clear();
    impacts.bold = set.blast_light * resolution.spare();
}

impl Passing {
    /// `strength` is that of a light in lumens.
    pub fn shot(&mut self, at: Vec3, color: Vec3, strength: f32) {
        if strength > 0.0 {
            self.0.push(Glow { at, color, strength });
        }
    }

    /// A beam from one place to another, seen from `eye`. Lights stand along the part of it that is close by.
    pub fn beam(&mut self, from: Vec3, to: Vec3, eye: Vec3, color: Vec3, strength: f32) {
        let long = from.distance(to);
        let near = (eye - from).dot((to - from).normalize_or(Vec3::X)).clamp(0.0, long);
        for ahead in [25.0, 85.0, 170.0] {
            if near + ahead < long {
                self.shot(from + (to - from) * ((near + ahead) / long), color, strength);
            }
        }
    }
}

fn shine(
    mut passing: ResMut<Passing>,
    (look, resolution): (Res<Look>, Res<Resolution>),
    camera: Single<&Transform, (With<crate::camera::ChaseCamera>, Without<Lamp>)>,
    mut lights: Query<(&Lamp, &mut PointLight, &mut Transform, &mut Visibility)>,
) {
    let spare = resolution.spare();
    if look.shown != Style::Art || spare <= 0.0 {
        passing.0.clear();
    }
    // What lights the most of what is seen comes first.
    let eye = camera.translation;
    let shows = |glow: &Glow| glow.strength / (eye.distance_squared(glow.at) + 2_500.0);
    passing.0.sort_by(|a, b| shows(b).total_cmp(&shows(a)));
    for (Lamp(index), mut light, mut at, mut visibility) in &mut lights {
        let Some(glow) = passing.0.get(*index) else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        at.translation = glow.at;
        light.intensity = glow.strength * spare;
        light.range = (light.intensity / DROWNED).sqrt().clamp(4.0, 130.0);
        let color = glow.color.normalize_or_zero();
        light.color = Color::linear_rgb(color.x, color.y, color.z);
    }
}
