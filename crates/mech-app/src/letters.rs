//! The letters and colors that the menu, the hangar and the readouts of a fight are made of. Whatever names no face has the
//! narrow one of the menu.

use bevy::asset::{AssetId, uuid_handle};
use bevy::prelude::*;
use bevy::text::{FontSource, LineHeight};

/// Paint on a hull: bone white, and the orange of the markings on the deck.
pub const BONE: Color = Color::srgb(0.94, 0.915, 0.86);
pub const FAINT: Color = Color::srgba(0.94, 0.915, 0.86, 0.74);
pub const ORANGE: Color = Color::srgb(0.96, 0.41, 0.1);
pub const DARK: Color = Color::srgb(0.012, 0.014, 0.02);
pub const PLATE: Color = Color::srgba(0.03, 0.036, 0.048, 0.88);
pub const PLATE_LIT: Color = Color::srgba(0.1, 0.11, 0.13, 0.94);

/// The stencil as it is on hulls, for what is called out in a fight.
const STENCIL: Handle<Font> = uuid_handle!("6f0a3c5e-7d1b-4b0e-9a52-1c7e64d0b9a1");
/// Letters that are all as wide as each other, for columns of numbers that change.
const TYPED: Handle<Font> = uuid_handle!("0b7de8f4-52c9-4a37-8e61-d95a2f3c7b18");

/// What is printed on the buttons of gamepads and no other face has (tools/fonts/pad_signs.py).
const SIGNS: Handle<Font> = uuid_handle!("c1d94e07-3b6a-4f58-a2c3-74e80f1b9d26");

/// This face, with the signs of gamepads for what it lacks.
fn with_signs(font: Handle<Font>) -> FontSource {
    FontSource::List(vec![font.into(), SIGNS.into()])
}

pub fn faced(font: Handle<Font>, size: f32) -> TextFont {
    TextFont { font: with_signs(font), font_size: FontSize::Px(size), ..default() }
}

/// The narrow face of the menu.
pub fn narrow(size: f32) -> TextFont {
    faced(Handle::default(), size)
}

pub fn stencil(size: f32) -> TextFont {
    faced(STENCIL, size)
}

pub fn typed(size: f32) -> TextFont {
    faced(TYPED, size)
}

/// A stencil for names, and two weights of a narrow face for the rest.
#[derive(Resource)]
pub struct Letters {
    stencil: Handle<Font>,
    strong: Handle<Font>,
    plain: Handle<Font>,
}

impl Letters {
    fn of(&self, font: &Handle<Font>, size: f32) -> impl Bundle {
        (faced(font.clone(), size), LineHeight::RelativeToFont(1.15))
    }

    pub fn name(&self, size: f32) -> impl Bundle {
        (faced(self.stencil.clone(), size), LineHeight::RelativeToFont(0.92))
    }

    pub fn strong(&self, size: f32) -> impl Bundle {
        self.of(&self.strong, size)
    }

    pub fn plain(&self, size: f32) -> impl Bundle {
        self.of(&self.plain, size)
    }
}

const STENCILED: &[u8] = include_bytes!("../assets/fonts/SairaStencilOne-Regular.ttf");
const STRONG: &[u8] = include_bytes!("../assets/fonts/SairaCondensed-SemiBold.ttf");
const DRAWN: &[u8] = include_bytes!("../assets/fonts/PadSigns.ttf");

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, build);
    // The engine's own face has letters of one width, and comes with it.
    let mut fonts = app.world_mut().resource_mut::<Assets<Font>>();
    let typed = fonts.get(AssetId::default()).cloned();
    let [stencil, strong, signs] = [STENCILED, STRONG, DRAWN].map(|bytes| Font::from_bytes(bytes.to_vec()));
    let all = [(TYPED.id(), typed), (STENCIL.id(), Some(stencil)), (AssetId::default(), Some(strong)), (SIGNS.id(), Some(signs))];
    for (id, font) in all.into_iter().filter_map(|(id, font)| Some((id, font?))) {
        fonts.insert(id, font).expect("nobody takes these away");
    }
}

fn build(mut commands: Commands, mut fonts: ResMut<Assets<Font>>) {
    let mut font = |bytes: &[u8]| fonts.add(Font::from_bytes(bytes.to_vec()));
    commands.insert_resource(Letters {
        stencil: font(STENCILED),
        strong: font(STRONG),
        plain: font(include_bytes!("../assets/fonts/SairaCondensed-Medium.ttf")),
    });
}
