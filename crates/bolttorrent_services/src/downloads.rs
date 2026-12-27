//! The user's "Downloads" folder: it may be on another drive, or have a name in their language.

use std::path::{Path, PathBuf};

/// Where the system says it is, else `Downloads` in the home folder.
pub fn downloads_folder() -> Option<PathBuf> {
    of_system().or_else(|| Some(std::env::home_dir()?.join("Downloads")))
}

/// The download folder while none was chosen in Settings: the one downloads went to until now
/// (`before`), and at a first start the user's "Downloads" (issue #145).
pub(crate) fn when_none_is_chosen(before: Option<&Path>) -> PathBuf {
    let before = before.filter(|dir| dir.is_dir()).map(Path::to_owned);
    before.or_else(downloads_folder).unwrap_or_else(|| PathBuf::from("."))
}

#[cfg(windows)]
fn of_system() -> Option<PathBuf> {
    use std::os::windows::ffi::OsStringExt;
    use windows_sys::Win32::{
        System::Com::CoTaskMemFree,
        UI::Shell::{FOLDERID_Downloads, KF_FLAG_DONT_VERIFY, SHGetKnownFolderPath},
    };
    let mut text: *mut u16 = std::ptr::null_mut();
    // SAFETY: the shell gives a string that ends with a zero, or none, and it is ours to free
    // whatever the answer. DONT_VERIFY: also when the folder is not there yet.
    unsafe {
        let answer = SHGetKnownFolderPath(
            &FOLDERID_Downloads,
            KF_FLAG_DONT_VERIFY as u32,
            std::ptr::null_mut(),
            &mut text,
        );
        let path = (answer == 0 && !text.is_null()).then(|| {
            let len = (0..).take_while(|&i| *text.add(i) != 0).count();
            PathBuf::from(std::ffi::OsString::from_wide(std::slice::from_raw_parts(text, len)))
        });
        CoTaskMemFree(text.cast());
        path.filter(|p| p.is_absolute())
    }
}

#[cfg(target_os = "linux")]
fn of_system() -> Option<PathBuf> {
    let config = bolttorrent_core::flatpak::user_dir("XDG_CONFIG_HOME", ".config")?;
    let said = std::fs::read_to_string(config.join("user-dirs.dirs")).ok()?;
    in_user_dirs(&said, &std::env::home_dir()?)
}

#[cfg(not(any(windows, target_os = "linux")))]
fn of_system() -> Option<PathBuf> {
    None
}

/// `XDG_DOWNLOAD_DIR` of a `user-dirs.dirs`: `"$HOME/…"` or `"/…"`, as xdg-user-dirs writes it. The
/// home folder itself there means that the user has no such folder.
#[cfg(any(target_os = "linux", test))]
fn in_user_dirs(text: &str, home: &Path) -> Option<PathBuf> {
    let value = text.lines().rev().find_map(|line| {
        let value = line.trim().strip_prefix("XDG_DOWNLOAD_DIR")?.trim_start().strip_prefix('=')?;
        value.trim().strip_prefix('"')?.strip_suffix('"')
    })?;
    let mut path = String::new();
    let mut chars = value.chars();
    while let Some(c) = chars.next() {
        path.extend(if c == '\\' { chars.next() } else { Some(c) });
    }
    let dir = match path.strip_prefix("$HOME") {
        Some(rest) if rest.is_empty() || rest.starts_with('/') => home.join(rest.trim_matches('/')),
        _ if path.starts_with('/') => PathBuf::from(path),
        _ => return None,
    };
    (dir != home).then_some(dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_downloads_of_user_dirs_are_read() {
        let home = Path::new("/home/ann");
        let read = |line: &str| {
            let text = format!("# written by xdg-user-dirs-update\nXDG_DESKTOP_DIR=\"$HOME/Desktop\"\n{line}\nXDG_MUSIC_DIR=\"$HOME/m\"\n");
            in_user_dirs(&text, home)
        };
        for (line, dir) in [
            (r#"XDG_DOWNLOAD_DIR="$HOME/Загрузки""#, Some("/home/ann/Загрузки")),
            (r#" XDG_DOWNLOAD_DIR = "$HOME/a/b/" "#, Some("/home/ann/a/b")),
            (r#"XDG_DOWNLOAD_DIR="/mnt/big \"one\" \$5""#, Some("/mnt/big \"one\" $5")),
            // none, not what the specification has, or not there
            (r#"XDG_DOWNLOAD_DIR="$HOME/""#, None),
            (r#"XDG_DOWNLOAD_DIR="$HOME""#, None),
            (r#"XDG_DOWNLOAD_DIR="$HOMES/x""#, None),
            (r#"XDG_DOWNLOAD_DIR="down""#, None),
            (r#"#XDG_DOWNLOAD_DIR="$HOME/x""#, None),
            (r#"XDG_DOWNLOAD_DIR=""#, None),
            ("", None),
        ] {
            assert_eq!(read(line).as_deref(), dir.map(Path::new), "{line}");
        }
    }

    /// Those who have it already keep the folder their downloads go to; a first start asks the system.
    #[tokio::test]
    async fn only_a_first_start_takes_the_folder_of_the_system() {
        let dir = tempfile::tempdir().unwrap();
        let state = crate::testserver::offline_state(dir.path());
        let first = state.settings.lock().download_dir.clone();
        assert_eq!(Some(PathBuf::from(first)), downloads_folder());
        #[cfg(windows)]
        assert!(of_system().is_some_and(|d| d.is_absolute()));

        let before = dir.path().join("before");
        std::fs::create_dir(&before).unwrap();
        state.engine.set_save_path(Some(before.clone())).await.unwrap();
        let again = crate::state::AppState::new(
            state.engine.clone(),
            tokio::runtime::Handle::current(),
            &dir.path().join("config.toml"),
            crate::RunMode::Check,
            crate::logs::Logging::install("info"),
        );
        assert_eq!(PathBuf::from(again.settings.lock().download_dir.clone()), before);
        // Moved since, or the list of another computer: the folder is not there.
        std::fs::remove_dir(&before).unwrap();
        assert_eq!(Some(when_none_is_chosen(Some(&before))), downloads_folder());
    }
}
