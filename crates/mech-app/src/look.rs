//! Which way the game is drawn: with the detailed art, or plainly in grey blocks. Both show the
//! same simulation through the same camera, so F4 compares their frame times and nothing else.

use crate::Options;
use bevy::camera::visibility::VisibilitySystems;
use bevy::input::InputSystems;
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
}

/// A mark on what only one look shows.
trait OnlyIn: Component {
    const STYLE: Style;
}

/// On everything that only the plain look shows.
#[derive(Component)]
pub struct Plain;

impl OnlyIn for Plain {
    const STYLE: Style = Style::Plain;
}

/// On everything outside the art's own root that only the detailed look shows.
#[derive(Component)]
pub struct Detailed;

impl OnlyIn for Detailed {
    const STYLE: Style = Style::Art;
}

pub fn plugin(app: &mut App) {
    let plain = app.world().resource::<Options>().plain;
    let wanted = if plain { Style::Plain } else { Style::Art };
    app.insert_resource(Look { wanted, shown: Style::Plain })
        .add_systems(PreUpdate, switch.after(InputSystems))
        .add_systems(PostUpdate, (hide::<Plain>, hide::<Detailed>).before(VisibilitySystems::VisibilityPropagate));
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
        look.shown = Style::Plain;
    }
}

fn hide<Mark: OnlyIn>(look: Res<Look>, mut all: Query<(&mut Visibility, Ref<Mark>)>) {
    let shows = look.shown == Mark::STYLE;
    for (mut visibility, mark) in &mut all {
        if look.is_changed() || mark.is_added() {
            *visibility = if shows { Visibility::Inherited } else { Visibility::Hidden };
        }
    }
}
