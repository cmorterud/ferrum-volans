//! The cannon that ends the falling ship, as it is drawn: how it is brought and waits, and how the player's mech
//! holds it. It is the same for every mech, and no part of any. What it does is in mech-sim's great_shot.rs, and its
//! beam in barrage.rs.

use crate::Draw;
use crate::art::Drawn;
use crate::look::{Look, Style};
use crate::sim::{PLAYER, Sim, vec3};
use bevy::prelude::*;
use mech_art::{
    aim::Burn,
    mech::Mech as Body,
    places::gravamen::{GreatCannon, Sled},
};
use mech_sim::TICKS_PER_SECOND;
use std::f32::consts::PI;

/// Where the beam leaves it, from its middle.
const MUZZLE: Vec3 = Vec3::new(0.0, 0.0, -19.8);
/// Seconds that it takes to get to where it waits.
const COMES_IN: f32 = 6.0;
/// Seconds until the empty sled is out of sight.
const LEAVES_IN: f32 = 14.0;

pub fn plugin(app: &mut App) {
    app.add_systems(Update, carry.in_set(Draw::Camera));
}

/// The way that the player's mech points it, and how far it is pushed back, once it has it.
pub fn held(sim: &Sim, part: f32) -> Option<(Vec3, f32)> {
    let mission = sim.world.mission.as_ref().filter(|_| sim.world.holds_great_cannon())?;
    let burning = f32::from(mission.shot.burning) - part;
    // It stays back for as long as it burns.
    let kick = if mission.shot.burning > 0 { 1.1 * (burning / 20.0).clamp(0.0, 1.0) } else { 0.0 };
    Some((vec3(mission.shot.way).normalize_or(Vec3::NEG_Z), kick))
}

/// The beam that comes out of it, for as long as it burns.
pub fn burns(sim: &Sim) -> Option<Burn> {
    let shot = &sim.world.mission.as_ref()?.shot;
    let (_, to, _) = shot.line?;
    Some(Burn { way: vec3(shot.way).normalize_or(Vec3::NEG_Z), to: Some(vec3(to)) })
}

/// Where its beam begins.
pub fn muzzle(body: &Body) -> Vec3 {
    body.finisher().map_or(body.at + Vec3::Y * 9.0, |held| held.transform_point3(MUZZLE))
}

/// Puts the cannon and its sled where they are in this frame.
fn carry(
    sim: Res<Sim>,
    look: Res<Look>,
    fixed: Res<Time<Fixed>>,
    bodies: Query<(&Drawn, &Body)>,
    mut cannon: Query<(&mut Transform, &mut Visibility), (With<GreatCannon>, Without<Sled>)>,
    mut sled: Query<(&mut Transform, &mut Visibility), (With<Sled>, Without<GreatCannon>)>,
    mut waited: Local<Vec3>,
) {
    if cannon.is_empty() {
        return;
    }
    let since = sim.world.mission.as_ref().map_or(0, |mission| sim.world.tick.saturating_sub(mission.since));
    let seconds = (since as f32 + fixed.overstep_fraction()) / TICKS_PER_SECOND as f32;
    // It points at what it is for.
    let turned = Quat::from_rotation_y(PI);
    let waits = sim.world.great_cannon().map(|at| {
        *waited = vec3(at);
        let left = (1.0 - seconds / COMES_IN).max(0.0).powi(2);
        let sways = Vec3::new((seconds * 0.7).sin() * 1.5, (seconds * 1.1).sin(), 0.0);
        Transform::from_translation(*waited + sways + Vec3::new(260.0, -420.0, -2_600.0) * left).with_rotation(turned)
    });
    let holds = sim.world.holds_great_cannon();
    let body = bodies.iter().find(|(drawn, _)| drawn.mech == PLAYER && holds).and_then(|(_, body)| body.finisher());
    let in_hands = body.map(|held| {
        let (_, turn, at) = held.to_scale_rotation_translation();
        Transform::from_translation(at).with_rotation(turn)
    });
    // Its work is done, and it falls behind.
    let empty = (holds && seconds < LEAVES_IN).then(|| {
        let falls = Vec3::new(0.0, -14.0, 2.0) * seconds * seconds;
        Transform::from_translation(*waited + falls).with_rotation(turned * Quat::from_rotation_x(-0.05 * seconds))
    });
    let art = look.shown == Style::Art;
    let put = |at: Option<Transform>, (mut place, mut visibility): (Mut<Transform>, Mut<Visibility>)| {
        let at = at.filter(|_| art);
        visibility.set_if_neq(if at.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        if let Some(at) = at {
            *place = at;
        }
    };
    cannon.iter_mut().for_each(|piece| put(in_hands.or(waits), piece));
    sled.iter_mut().for_each(|piece| put(waits.or(empty), piece));
}
