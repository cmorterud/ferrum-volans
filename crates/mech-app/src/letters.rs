//! The letters and colors that the menu and the hangar are made of.

use bevy::prelude::*;
use bevy::text::LineHeight;

/// Paint on a hull: bone white, and the orange of the markings on the deck.
pub const BONE: Color = Color::srgb(0.94, 0.915, 0.86);
pub const FAINT: Color = Color::srgba(0.94, 0.915, 0.86, 0.74);
pub const ORANGE: Color = Color::srgb(0.96, 0.41, 0.1);
pub const DARK: Color = Color::srgb(0.012, 0.014, 0.02);
pub const PLATE: Color = Color::srgba(0.03, 0.036, 0.048, 0.88);
pub const PLATE_LIT: Color = Color::srgba(0.1, 0.11, 0.13, 0.94);

/// A stencil for names, and two weights of a narrow face for the rest.
#[derive(Resource)]
pub struct Letters {
    stencil: Handle<Font>,
    strong: Handle<Font>,
    plain: Handle<Font>,
}

impl Letters {
    fn of(&self, font: &Handle<Font>, size: f32) -> impl Bundle {
        (TextFont { font: font.clone().into(), font_size: FontSize::Px(size), ..default() }, LineHeight::RelativeToFont(1.15))
    }

    pub fn name(&self, size: f32) -> impl Bundle {
        let font = TextFont { font: self.stencil.clone().into(), font_size: FontSize::Px(size), ..default() };
        (font, LineHeight::RelativeToFont(0.92))
    }

    pub fn strong(&self, size: f32) -> impl Bundle {
        self.of(&self.strong, size)
    }

    pub fn plain(&self, size: f32) -> impl Bundle {
        self.of(&self.plain, size)
    }
}

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, build);
}

fn build(mut commands: Commands, mut fonts: ResMut<Assets<Font>>) {
    let mut font = |bytes: &[u8]| fonts.add(Font::from_bytes(bytes.to_vec()));
    commands.insert_resource(Letters {
        stencil: font(include_bytes!("../assets/fonts/SairaStencilOne-Regular.ttf")),
        strong: font(include_bytes!("../assets/fonts/SairaCondensed-SemiBold.ttf")),
        plain: font(include_bytes!("../assets/fonts/SairaCondensed-Medium.ttf")),
    });
}
