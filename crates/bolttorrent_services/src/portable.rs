//! The portable copy of Windows (issue #93): a folder `bolttorrent-data` beside `bolttorrent.exe` holds
//! everything that an installed copy keeps in `%APPDATA%\bolttorrent`. Where that is gets decided once, at
//! the start (`settle`); from then on `Config::default_dir` names the folder. The server has its own
//! folder as ever and does not ask here.

use std::{
    io,
    path::{Path, PathBuf},
    sync::OnceLock,
};

use bolttorrent_core::Config;

/// Beside the exe. On purpose not `data`: an exe that lies in Downloads must not take a strange folder
/// for its own. The zip brings it (`.github/workflows/release.yml`).
pub const FOLDER: &str = "bolttorrent-data";

/// The folder that waits while this copy still uses the list in the usual place.
static WAITS: OnceLock<PathBuf> = OnceLock::new();

/// Which BoltTorrent is installed for this user.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(windows), allow(dead_code))]
enum Installed {
    No,
    /// The very one that runs.
    This,
    Another,
}

/// Where this copy keeps its list and settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(windows), allow(dead_code))]
enum Home {
    Usual,
    /// In the folder beside the exe.
    Own,
    /// In the usual place, because the list is there; the folder beside the exe is empty.
    UsualFirst,
}

/// `own`: the folder beside the exe, `None` when there is none, else whether it holds a list or settings.
/// `usual_list`: there is a list in the usual place.
#[cfg_attr(not(windows), allow(dead_code))]
fn choose(own: Option<bool>, usual_list: bool, installed: Installed) -> Home {
    match (own, installed) {
        (None, _) => Home::Usual,
        (Some(true), _) => Home::Own,
        // The zip unpacked over the installed copy: that one stays as it is.
        (Some(false), Installed::This) => Home::Usual,
        // Whoever had the zip before this folder was in it. The list is left where it is and never copied:
        // two copies of one list would seed the same torrents twice.
        (Some(false), Installed::No) if usual_list => Home::UsualFirst,
        (Some(false), _) => Home::Own,
    }
}

/// `seeds.json.bak` too: BoltTorrent offers it when the list itself is gone.
#[cfg_attr(not(windows), allow(dead_code))]
fn has_list(dir: &Path) -> bool {
    ["seeds.json", "seeds.json.bak"].iter().any(|f| dir.join(f).is_file())
}

#[cfg_attr(not(windows), allow(dead_code))]
fn is_used(dir: &Path) -> bool {
    has_list(dir) || dir.join("config.toml").is_file()
}

/// Looks beside the exe. Once, before anything asks for `Config::default_dir`.
#[cfg(windows)]
pub fn settle() {
    let Some(exe) = std::env::current_exe().ok() else { return };
    let Some(own) = exe.parent().map(|dir| dir.join(FOLDER)).filter(|dir| dir.is_dir()) else { return };
    let installed = match crate::update::installed(&exe) {
        None => Installed::No,
        Some(true) => Installed::This,
        Some(false) => Installed::Another,
    };
    match choose(Some(is_used(&own)), has_list(&Config::default_dir()), installed) {
        Home::Usual => {}
        Home::Own => Config::keep_in(own),
        Home::UsualFirst => {
            let _ = WAITS.set(own);
        }
    }
}

/// The folder beside the exe, when this copy keeps everything in it.
pub fn home() -> Option<&'static Path> {
    Config::own_dir()
}

/// The folder beside the exe that could hold what lies in `data_dir`, once the person moves it there.
pub fn waits_for(data_dir: &Path) -> Option<&'static Path> {
    WAITS.get().map(PathBuf::as_path).filter(|_| data_dir == Config::default_dir())
}

/// Whether files can be made in this folder.
pub fn try_writing(dir: &Path) -> io::Result<()> {
    let probe = dir.join(format!("write-check-{}.tmp", std::process::id()));
    std::fs::write(&probe, b"")?;
    std::fs::remove_file(&probe)
}

/// For the log, once it is there.
pub fn log(data_dir: &Path) {
    if home().is_some_and(|own| own == data_dir) {
        tracing::info!("This is a portable copy: everything is kept beside bolttorrent.exe");
    } else if let Some(own) = waits_for(data_dir) {
        tracing::info!(
            "The list stays in {}. To keep it beside bolttorrent.exe: quit BoltTorrent, move everything from \
             that folder into {} and start BoltTorrent again",
            data_dir.display(),
            own.display()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_folder_beside_the_exe_and_the_list_that_is_there_already() {
        use Installed::{Another, No, This};
        for installed in [No, This, Another] {
            for list in [false, true] {
                assert_eq!(choose(None, list, installed), Home::Usual, "no folder: as ever");
                assert_eq!(choose(Some(true), list, installed), Home::Own, "its list is in use");
            }
        }
        assert_eq!(choose(Some(false), false, No), Home::Own, "a new computer");
        assert_eq!(choose(Some(false), true, No), Home::UsualFirst, "the old zip's list is not lost");
        assert_eq!(choose(Some(false), true, Another), Home::Own, "that list is the installed copy's");
        assert_eq!(choose(Some(false), false, Another), Home::Own);
        assert_eq!(choose(Some(false), true, This), Home::Usual, "unpacked over the installed copy");
        assert_eq!(choose(Some(false), false, This), Home::Usual);
    }

    #[test]
    fn a_readme_alone_is_an_empty_folder() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("README.txt"), "x").unwrap();
        assert!(!is_used(dir.path()));
        std::fs::write(dir.path().join("config.toml"), "").unwrap();
        assert!(is_used(dir.path()) && !has_list(dir.path()));
        std::fs::write(dir.path().join("seeds.json.bak"), "").unwrap();
        assert!(has_list(dir.path()));
    }

    #[test]
    fn a_folder_that_takes_no_files_is_noticed() {
        let dir = tempfile::tempdir().unwrap();
        try_writing(dir.path()).unwrap();
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0, "nothing is left behind");
        assert!(try_writing(&dir.path().join("not there")).is_err());
    }

    /// The zip is packed on GitHub only: its step and the note in it must name this folder.
    #[test]
    fn the_zip_brings_the_folder() {
        let pack = include_str!("../../../.github/workflows/release.yml");
        assert!(pack.contains(&format!("\"stage\\BoltTorrent\\{FOLDER}\"")));
        assert!(pack.contains("tools\\portable\\README.txt"));
        assert!(include_str!("../../../tools/portable/README.txt").contains(FOLDER));
    }
}
