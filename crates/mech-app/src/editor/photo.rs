//! Showing the mech off: the poses it can stand in, and pictures of it without the lists around it.

use super::{Editor, open};
use crate::design::GARAGE;
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use std::path::{Path, PathBuf};

/// How the mech stands in the hangar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Pose {
    #[default]
    Ease,
    Aim,
    Knee,
    Skate,
    Launch,
    Hover,
    Flight,
}

impl Pose {
    pub const ALL: &[Self] = &[Self::Ease, Self::Aim, Self::Knee, Self::Skate, Self::Launch, Self::Hover, Self::Flight];

    pub fn name(self) -> &'static str {
        match self {
            Self::Ease => "At ease",
            Self::Aim => "Taking aim",
            Self::Knee => "Just landed",
            Self::Skate => "Boosting",
            Self::Launch => "About to launch",
            Self::Hover => "Hovering",
            Self::Flight => "In full flight",
        }
    }

    /// How far off the ground, in meters.
    pub fn height(self) -> f32 {
        match self {
            Self::Hover => 5.0,
            Self::Flight => 9.0,
            _ => 0.0,
        }
    }
}

/// How far a picture has come.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Photo {
    #[default]
    None,
    Asked,
    /// The lists are gone, and the camera has this many frames left to come round.
    Waits(u8),
}

pub fn plugin(app: &mut App) {
    app.add_systems(Last, take.run_if(open));
}

/// The first name in this folder that isn't taken.
fn free(folder: &Path, name: &str) -> PathBuf {
    let name: String = name.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect();
    let at = |count: u32| folder.join(format!("{name}-{count}.png"));
    (1..).map(at).find(|path| !path.exists()).expect("one of them is free")
}

fn take(mut commands: Commands, mut editor: ResMut<Editor>, designs: Res<crate::design::Designs>) {
    /// Enough for the smoothed edges to settle after the lists are gone.
    const SETTLES: u8 = 12;
    let next = match editor.photo {
        Photo::None => return,
        Photo::Asked => Photo::Waits(SETTLES),
        Photo::Waits(0) => {
            let design = &designs.chosen[editor.who];
            let painted = design.marks.name.as_ref().filter(|name| !name.is_empty());
            let folder = Path::new(GARAGE).join("pictures");
            editor.note = match std::fs::create_dir_all(&folder) {
                Ok(()) => {
                    let path = free(&folder, painted.unwrap_or(&design.name));
                    let note = format!("Saved as {}", path.display());
                    commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
                    note
                }
                Err(why) => format!("could not make {}: {why}", folder.display()),
            };
            Photo::None
        }
        Photo::Waits(left) => Photo::Waits(left - 1),
    };
    editor.photo = next;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_never_takes_the_place_of_another() {
        let folder = std::env::temp_dir().join(format!("ferrum-volans-{}-pictures", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let first = free(&folder, "OLD THUNDER/2");
        assert_eq!(first, folder.join("old-thunder-2-1.png"));
        std::fs::write(&first, "").unwrap();
        assert_eq!(free(&folder, "OLD THUNDER/2"), folder.join("old-thunder-2-2.png"));
        std::fs::remove_dir_all(folder).unwrap();
    }
}
