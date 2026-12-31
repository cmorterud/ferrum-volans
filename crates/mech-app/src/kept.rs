//! Reads and writes the small files that the game keeps for the next time: settings, designs, records, the campaign.
//!
//! A browser has no files. There the page keeps the same text under the same names, on the player's computer and only for the
//! address that the page has.

use std::io::Result;
use std::path::Path;

/// Fails with [`std::io::ErrorKind::NotFound`] if nothing was ever kept there.
pub fn read(path: impl AsRef<Path>) -> Result<String> {
    place::read(path.as_ref())
}

/// Makes the folder too if it isn't there.
pub fn write(path: impl AsRef<Path>, text: &str) -> Result<()> {
    place::write(path.as_ref(), text)
}

/// The same in one move, so that a game that is closed right then leaves the old one or the new one.
pub fn write_whole(path: impl AsRef<Path>, text: &str) -> Result<()> {
    place::write_whole(path.as_ref(), text)
}

/// Takes it away for good.
pub fn remove(path: impl AsRef<Path>) -> Result<()> {
    place::remove(path.as_ref())
}

#[cfg(not(target_arch = "wasm32"))]
mod place {
    use super::*;

    pub fn read(path: &Path) -> Result<String> {
        std::fs::read_to_string(path)
    }

    pub fn write(path: &Path, text: &str) -> Result<()> {
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        std::fs::write(path, text)
    }

    pub fn write_whole(path: &Path, text: &str) -> Result<()> {
        let half = path.with_extension("new");
        write(&half, text)?;
        std::fs::rename(half, path)
    }

    pub fn remove(path: &Path) -> Result<()> {
        std::fs::remove_file(path)
    }
}

#[cfg(target_arch = "wasm32")]
mod place {
    use super::*;
    use std::io::{Error, ErrorKind};
    use web_sys::Storage;

    /// Other pages of the same address may keep something too.
    fn name(path: &Path) -> String {
        format!("{}/{}", crate::NAME, path.display())
    }

    /// Somebody may have forbidden it.
    fn storage() -> Result<Storage> {
        let storage = web_sys::window().and_then(|page| page.local_storage().ok().flatten());
        storage.ok_or_else(|| Error::new(ErrorKind::PermissionDenied, "this browser keeps nothing for this page"))
    }

    pub fn read(path: &Path) -> Result<String> {
        let kept = storage()?.get_item(&name(path)).map_err(|why| Error::other(format!("{why:?}")))?;
        kept.ok_or_else(|| ErrorKind::NotFound.into())
    }

    pub fn write(path: &Path, text: &str) -> Result<()> {
        storage()?.set_item(&name(path), text).map_err(|why| Error::other(format!("{why:?}")))
    }

    pub fn remove(path: &Path) -> Result<()> {
        storage()?.remove_item(&name(path)).map_err(|why| Error::other(format!("{why:?}")))
    }

    /// It never leaves half of anything.
    pub use write as write_whole;
}
