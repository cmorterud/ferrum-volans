//! Draws everything that an arena can show once while it loads, too small to see.
//!
//! A graphics card needs a step of its own prepared for each kind of paint on each kind of shape, and that
//! is only asked for when such a thing is first drawn. Until it is done the thing is missing, so whatever first
//! shows in the middle of a fight would come late: light mechs that come out of a fortress, scraps, the red
//! edge when the player is hit. `loading.rs` names what still does.

use crate::art::Root;
use crate::loading::Loading;
use crate::look::art_shows;
use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::pbr::Material;
use bevy::platform::collections::HashSet;
use bevy::prelude::*;
use bevy::ui::Display;
use mech_art::background::BackgroundMaterial;
use mech_art::models::Rehearsal;
use mech_art::places::{
    self, black_hole, bulkhead, candlemas, cantonment, cape, drift, drum, fireball, forge, frozen_sea, glacier, gravamen,
    halyard, headlong, hearthside, karman, keelrest, reentry, refinery, spaceport, tether, umbra,
};
use mech_art::room;
use mech_art::shadows::TakeOver;
use mech_art::surfaces::{BattleMaterial, ColonyMaterial, FrostMaterial};
use mech_art::{
    cloak::ClothMaterial, fx::FxMaterial, heavens::HeavensMaterial, severed::CutMaterial, sky::EarthMaterial,
    voyage::VoyageMaterial,
};

const TINY: f32 = 1e-4;

pub fn plugin(app: &mut App) {
    app.add_systems(Update, make_room.run_if(resource_exists::<Root>).run_if(art_shows));
    // By then it is known who casts a shadow of their own.
    app.add_systems(
        PostUpdate,
        (
            (
                all::<StandardMaterial>,
                all::<BattleMaterial>,
                all::<ColonyMaterial>,
                all::<FrostMaterial>,
                all::<FxMaterial>,
                all::<ClothMaterial>,
                all::<CutMaterial>,
            ),
            (all::<EarthMaterial>, all::<HeavensMaterial>, all::<VoyageMaterial>, all::<places::SteamMaterial>),
            (all::<drum::DrumMaterial>, all::<drum::GaleMaterial>, all::<bulkhead::GustMaterial>, all::<refinery::CloudMaterial>),
            (all::<glacier::DuskMaterial>, all::<forge::StarMaterial>, all::<forge::HeatMaterial>),
            (all::<tether::TetherMaterial>, all::<drift::OrbitMaterial>, all::<cape::CapeMaterial>),
            (all::<black_hole::HoleMaterial>, all::<frozen_sea::SeaMaterial>, all::<frozen_sea::MirrorMaterial>),
            (all::<headlong::RushMaterial>, all::<headlong::StreakMaterial>, all::<headlong::TrackMaterial>),
            (
                all::<gravamen::DescentMaterial>,
                all::<gravamen::PlasmaMaterial>,
                all::<candlemas::BlazeMaterial>,
                all::<spaceport::AscentMaterial>,
                all::<fireball::FireballMaterial>,
                all::<reentry::ScorchMaterial>,
                all::<reentry::WakeMaterial>,
            ),
            (
                all::<halyard::NightMaterial>,
                all::<halyard::RendMaterial>,
                all::<umbra::DarkMaterial>,
                all::<umbra::FloodMaterial>,
            ),
            (all::<cantonment::PlungeMaterial>, all::<karman::FallMaterial>, all::<BackgroundMaterial>),
            (
                all::<hearthside::SnowMaterial>,
                all::<hearthside::FlurryMaterial>,
                all::<hearthside::SquallMaterial>,
                all::<hearthside::ShieldMaterial>,
            ),
            (
                all::<keelrest::SeabedMaterial>,
                all::<keelrest::MotesMaterial>,
                all::<keelrest::ShaftMaterial>,
                all::<keelrest::FathomsMaterial>,
                all::<keelrest::PensMaterial>,
            ),
            readouts,
        )
            .after(TakeOver)
            .run_if(resource_exists::<Root>)
            .run_if(art_shows)
            .run_if(in_loading),
    );
}

fn in_loading(loading: Res<Loading>) -> bool {
    !loading.ready
}

/// Holds room for what a fight may bring, as the last thing while the arena loads.
fn make_room(
    loading: Res<Loading>,
    root: Res<Root>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut taken: Local<(Option<Entity>, Vec<Handle<Mesh>>)>,
) {
    if loading.ready {
        taken.1.clear();
    } else if loading.nearly() && taken.0 != Some(root.0) {
        *taken = (Some(root.0), room::take(&mut meshes));
        info!("made room for models of {} makes", taken.1.len());
    }
}

/// Something to be drawn once that isn't in the arena yet, and its shadow, as scraps cast one.
pub fn once<M: Material>(commands: &mut Commands, mesh: Handle<Mesh>, paint: Handle<M>) {
    let place = Transform::from_scale(Vec3::splat(TINY));
    // With no parent it gets no shadow made for it.
    commands.spawn((Rehearsal, NoFrustumCulling, place, Mesh3d(mesh), MeshMaterial3d(paint)));
}

/// What matters of a thing for how it is drawn.
type Drawn<'a, M> = (&'a Mesh3d, &'a MeshMaterial3d<M>, Option<&'a RenderLayers>, Has<NotShadowCaster>, Has<NotShadowReceiver>);
type Known<M> = (AssetId<Mesh>, AssetId<M>, Option<Vec<usize>>, bool, bool);

/// One of each kind that there is, whether it shows or not, and wherever it is.
fn all<M: Material>(
    mut commands: Commands,
    (root, loading): (Res<Root>, Res<Loading>),
    things: Query<Drawn<M>, Without<Rehearsal>>,
    mut known: Local<(Option<(Entity, u32)>, HashSet<Known<M>>)>,
) {
    let round = Some((root.0, loading.rounds));
    if known.0 != round {
        *known = (round, HashSet::default());
    }
    for (mesh, paint, layers, no_shadow, no_shade) in &things {
        // What a model covers is drawn on no layer.
        if mesh.0 == Handle::default() || layers.is_some_and(|layers| *layers == RenderLayers::none()) {
            continue;
        }
        let on = layers.map(|layers| layers.iter().collect());
        if !known.1.insert((mesh.0.id(), paint.0.id(), on, no_shadow, no_shade)) {
            continue;
        }
        let place = Transform::from_scale(Vec3::splat(TINY));
        let mut one = commands.spawn((Rehearsal, NoFrustumCulling, place, mesh.clone(), MeshMaterial3d(paint.0.clone())));
        if let Some(layers) = layers {
            one.insert(layers.clone());
        }
        if no_shadow {
            one.insert(NotShadowCaster);
        }
        if no_shade {
            one.insert(NotShadowReceiver);
        }
    }
}

/// Of the readouts, only the red edge needs a step that nothing else has asked for.
fn readouts(mut commands: Commands, root: Res<Root>, mut done: Local<Option<Entity>>) {
    if done.replace(root.0) == Some(root.0) {
        return;
    }
    let faint = Color::srgba(0.0, 0.0, 0.0, 0.004);
    let edge =
        RadialGradient { stops: vec![ColorStop::new(faint, percent(0)), ColorStop::new(faint, percent(100))], ..default() };
    let dot = Node { position_type: PositionType::Absolute, display: Display::Block, width: px(1), height: px(1), ..default() };
    commands.spawn((Rehearsal, dot, BackgroundGradient(vec![edge.into()])));
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    /// The names of all paints that have shaders of their own, by where they are made known to Bevy.
    fn paints(folder: &Path, found: &mut Vec<String>) {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                paints(&path, found);
            } else if path.extension().is_some_and(|kind| kind == "rs") {
                let text = std::fs::read_to_string(&path).unwrap();
                let names = text.split(concat!("MaterialPlugin", "::<")).skip(1).filter_map(|rest| rest.split_once('>'));
                found.extend(names.map(|(name, _)| name.rsplit("::").next().unwrap().to_string()));
            }
        }
    }

    #[test]
    fn every_paint_is_made_ready_while_the_game_loads() {
        let mut found = Vec::new();
        for folder in ["src", "../mech-paints/src", "../mech-art/src"] {
            paints(&Path::new(env!("CARGO_MANIFEST_DIR")).join(folder), &mut found);
        }
        assert!(found.len() > 15, "{found:?}");
        let here = include_str!("rehearse.rs");
        for name in found {
            assert!(
                here.contains(&format!("{name}>")),
                "rehearse.rs needs all::<{name}>, or it first shows with a moment's delay"
            );
        }
    }
}
