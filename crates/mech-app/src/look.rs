//! Which way the game is drawn: with the detailed art, or plainly in grey blocks. Both show the
//! same simulation through the same camera, so F4 compares their frame times and nothing else.

use crate::Options;
use bevy::prelude::*;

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
    /// Play waits: at the start for the art to load, and whenever it first shows for its shaders.
    pub is_loading: bool,
}

/// On everything that only the plain look shows.
#[derive(Component)]
pub struct Plain;

pub fn plugin(app: &mut App) {
    let plain = app.world().resource::<Options>().plain;
    let wanted = if plain { Style::Plain } else { Style::Art };
    app.insert_resource(Look { wanted, shown: Style::Plain, is_loading: true })
        .add_systems(PreUpdate, switch)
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
    if look.wanted == Style::Plain && (look.shown != Style::Plain || look.is_loading) {
        look.shown = Style::Plain;
        look.is_loading = false;
    }
}

fn hide_plain(look: Res<Look>, mut all: Query<(&mut Visibility, Ref<Plain>)>) {
    for (mut visibility, plain) in &mut all {
        if look.is_changed() || plain.is_added() {
            *visibility = if look.shown == Style::Plain { Visibility::Inherited } else { Visibility::Hidden };
        }
    }
}
