//! Where the game keeps what it writes: `garage/`, `logs/` and `crashes/`.
//!
//! Started with `cargo run`, that is the folder it is started from. A build that is handed to somebody (the `packaged`
//! feature) is started with a double click, and then the folder it starts in is anywhere: on a Mac it is the root of the
//! disk, where nothing can be written. So it goes to the folder that the system has for what programs keep.
//!
//! `scripts/play.sh` starts such a build from a checkout and names the checkout's folder in `FERRUM_FOLDER`. So the game
//! goes on with the same campaign, mechs and settings as with `cargo run`.

use std::path::PathBuf;

/// Before anything is read or written.
pub fn go() {
    if !cfg!(feature = "packaged") {
        return;
    }
    let Some(folder) =
        folder(std::env::consts::OS, |name| std::env::var_os(name).filter(|set| !set.is_empty()).map(PathBuf::from))
    else {
        return;
    };
    if let Err(why) = std::fs::create_dir_all(&folder).and_then(|()| std::env::set_current_dir(&folder)) {
        eprintln!("nothing will be kept, because {} can't be used: {why}", folder.display());
    }
}

fn folder(system: &str, set: impl Fn(&str) -> Option<PathBuf>) -> Option<PathBuf> {
    if let Some(named) = set("FERRUM_FOLDER") {
        return Some(named);
    }
    let from_home = |rest: &str| set("HOME").map(|home| home.join(rest));
    let all = match system {
        "windows" => set("LOCALAPPDATA").or_else(|| set("APPDATA")),
        "macos" => from_home("Library/Application Support"),
        _ => set("XDG_DATA_HOME").filter(|folder| folder.is_absolute()).or_else(|| from_home(".local/share")),
    };
    all.map(|all| all.join(crate::NAME))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_system_has_its_place_for_it() {
        let set = |name: &str| (name == "HOME").then(|| PathBuf::from("/home/ada"));
        assert_eq!(folder("macos", set).unwrap(), PathBuf::from("/home/ada/Library/Application Support/ferrum volans"));
        assert_eq!(folder("linux", set).unwrap(), PathBuf::from("/home/ada/.local/share/ferrum volans"));
        assert_eq!(folder("windows", set), None);
        assert_eq!(
            folder("windows", |name| (name == "LOCALAPPDATA").then(|| "there".into())).unwrap(),
            PathBuf::from("there").join(crate::NAME)
        );
    }

    #[test]
    fn a_folder_that_is_named_goes_first() {
        let set = |name: &str| match name {
            "FERRUM_FOLDER" => Some(PathBuf::from("/home/ada/checkout")),
            _ => Some(PathBuf::from("/home/ada")),
        };
        for system in ["windows", "macos", "linux"] {
            assert_eq!(folder(system, set).unwrap(), PathBuf::from("/home/ada/checkout"));
        }
    }
}
