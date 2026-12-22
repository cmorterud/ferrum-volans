//! Which way the game is drawn: with the detailed art, or plainly in grey blocks. Both show the
//! same simulation through the same camera, so F4 compares their frame times and nothing else.

use crate::Options;
use bevy::input::InputSystems;
use bevy::prelude::*;
use bevy::render::{Render, RenderApp, RenderSystems, render_resource::PipelineCache};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Art,
    Plain,
}

#[derive(Resource)]
pub struct Look {
    pub wanted: Style,
    /// What is on screen now. The art takes a while to load the first time.
    pub shown: Style,
    /// Play waits: at the start for the art to load, and whenever a look first shows for its shaders.
    pub is_loading: bool,
    /// The looks that have already waited for their shaders.
    ready: [bool; 2],
}

impl Look {
    /// From now on `style` is what the picture shows.
    pub fn show(&mut self, style: Style) {
        self.shown = style;
        self.is_loading = !self.ready[style as usize];
    }
}

/// How many shaders the graphics driver is still building. Until they are done, what needs them is
/// missing from the picture, or the whole picture is black. The renderer counts them.
#[derive(Resource, Clone, Default)]
struct Building(Arc<AtomicUsize>);

fn count_building(shaders: Res<PipelineCache>, building: Res<Building>) {
    building.0.store(shaders.waiting_pipelines().count(), Ordering::Relaxed);
}

/// Lets play start once nothing has been left to build for a few frames: the first pictures still
/// turn up new ones. It does not wait forever.
fn wait_for_shaders(
    time: Res<Time<Real>>,
    building: Res<Building>,
    mut look: ResMut<Look>,
    mut quiet: Local<u32>,
    mut waited: Local<f32>,
) {
    if !look.is_loading || look.wanted != look.shown {
        (*quiet, *waited) = (0, 0.0);
        return;
    }
    *quiet = if building.0.load(Ordering::Relaxed) == 0 { *quiet + 1 } else { 0 };
    *waited += time.delta_secs();
    if *quiet > 5 || *waited > 30.0 {
        let shown = look.shown as usize;
        look.ready[shown] = true;
        look.is_loading = false;
    }
}

/// On everything that only the plain look shows.
#[derive(Component)]
pub struct Plain;

pub fn plugin(app: &mut App) {
    let plain = app.world().resource::<Options>().plain;
    let wanted = if plain { Style::Plain } else { Style::Art };
    let building = Building::default();
    if let Some(renderer) = app.get_sub_app_mut(RenderApp) {
        renderer.insert_resource(building.clone()).add_systems(Render, count_building.in_set(RenderSystems::Cleanup));
    }
    app.insert_resource(building)
        .insert_resource(Look { wanted, shown: Style::Plain, is_loading: true, ready: [false; 2] })
        .add_systems(PreUpdate, (switch, wait_for_shaders).chain().after(InputSystems))
        .add_systems(PostUpdate, hide_plain.before(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate));
}

/// A run condition for whatever only draws the plain look.
pub fn plain_shows(look: Res<Look>) -> bool {
    look.shown == Style::Plain
}

pub fn art_shows(look: Res<Look>) -> bool {
    look.shown == Style::Art
}

fn switch(keys: Res<ButtonInput<KeyCode>>, mut look: ResMut<Look>) {
    if keys.just_pressed(KeyCode::F4) {
        look.wanted = if look.wanted == Style::Art { Style::Plain } else { Style::Art };
    }
    // The plain look is always ready. The art says for itself when it is.
    if look.wanted == Style::Plain && look.shown != Style::Plain {
        look.show(Style::Plain);
    }
}

fn hide_plain(look: Res<Look>, mut all: Query<(&mut Visibility, Ref<Plain>)>) {
    for (mut visibility, plain) in &mut all {
        if look.is_changed() || plain.is_added() {
            *visibility = if look.shown == Style::Plain { Visibility::Inherited } else { Visibility::Hidden };
        }
    }
}
