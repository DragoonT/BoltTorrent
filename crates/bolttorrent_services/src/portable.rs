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
/// `usual`: the same of the usual place.
#[cfg_attr(not(windows), allow(dead_code))]
fn choose(own: Option<bool>, usual: bool, installed: Installed) -> Home {
    match (own, installed) {
        (None, _) => Home::Usual,
        (Some(true), _) => Home::Own,
        // The zip unpacked over the installed copy: that one stays as it is.
        (Some(false), Installed::This) => Home::Usual,
        // Whoever had the zip before this folder was in it. The list is left where it is and never copied:
        // two copies of one list would seed the same torrents twice.
        (Some(false), Installed::No) if usual => Home::UsualFirst,
        (Some(false), _) => Home::Own,
    }
}

/// `seeds.json.bak` too: BoltTorrent offers it when the list itself is gone.
#[cfg_attr(not(windows), allow(dead_code))]
fn has_list(dir: &Path) -> bool {
    ["seeds.json", "seeds.json.bak"].iter().any(|f| dir.join(f).is_file())
}

/// A config.toml alone counts, whatever is in it: it may name another folder for the list (`data_dir`), on a drive
/// that is not there now, or hold the settings of the VPN. One that cannot be read is told of at the start, as ever.
#[cfg_attr(not(windows), allow(dead_code))]
fn is_used(dir: &Path) -> bool {
    has_list(dir) || dir.join("config.toml").try_exists().unwrap_or(true)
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
    match choose(Some(is_used(&own)), is_used(&Config::default_dir()), installed) {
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

/// The folder that config.toml names for the list (`data_dir`), when there is none in it: a drive that is not
/// connected, another computer. Only for a portable copy, which is carried about: it must not begin an empty list
/// there without a word.
pub fn list_is_missing(config: &Config) -> Option<&Path> {
    if home().is_none() && WAITS.get().is_none() {
        return None;
    }
    missing_in(config, &Config::default_dir())
}

fn missing_in<'a>(config: &'a Config, default: &Path) -> Option<&'a Path> {
    config.data_dir.as_deref().filter(|dir| *dir != default && !has_list(dir))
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

    /// Each is a usual place that somebody with the old zip may have.
    #[test]
    fn whatever_the_old_zip_left_is_gone_on_with() {
        let kept = |files: &[(&str, &str)]| {
            let dir = tempfile::tempdir().unwrap();
            for (name, text) in files {
                std::fs::write(dir.path().join(name), text).unwrap();
            }
            choose(Some(false), is_used(dir.path()), Installed::No)
        };
        assert_eq!(kept(&[]), Home::Own);
        assert_eq!(kept(&[("window.json", "{}")]), Home::Own, "a demo leaves that");
        assert_eq!(kept(&[("seeds.json", "{}")]), Home::UsualFirst);
        assert_eq!(kept(&[("seeds.json.bak", "{}")]), Home::UsualFirst);
        for config in ["data_dir = \"E:\\\\bolt\"", "vpn = \"wg0.conf\"", "not a config ["] {
            assert_eq!(kept(&[("config.toml", config)]), Home::UsualFirst, "{config}");
        }
    }

    #[test]
    fn a_list_that_is_not_where_the_config_says_is_noticed() {
        let tmp = tempfile::tempdir().unwrap();
        let (usual, other) = (tmp.path().join("usual"), tmp.path().join("other"));
        std::fs::create_dir_all(&usual).unwrap();
        let file = usual.join("config.toml");
        let read = |text: String| {
            std::fs::write(&file, text).unwrap();
            Config::load_or_create(&file).unwrap()
        };
        let named = read(format!("data_dir = '{}'", other.display()));
        assert_eq!(missing_in(&named, &usual), Some(&*other), "the folder is not there");
        std::fs::create_dir_all(&other).unwrap();
        assert_eq!(missing_in(&named, &usual), Some(&*other), "an empty one is no list either");
        std::fs::write(other.join("seeds.json"), "{}").unwrap();
        assert_eq!(missing_in(&named, &usual), None);
        assert_eq!(named.data_dir(), other, "and it is the one that is used");
        assert_eq!(missing_in(&read(String::new()), &usual), None, "a first start");
        assert_eq!(missing_in(&read("data_dir = '.'".into()), &usual), None);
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
