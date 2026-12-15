//! What is installed now: the Settings > Apps entry, the record the setup leaves in the install
//! folder (`install.json`), and the options as Windows has them (shortcuts, the Run entry, the
//! handlers).

use std::path::{Path, PathBuf};

use bolttorrent_winint::{self as winint};
use serde::{Deserialize, Serialize};

use crate::{
    payload::FileEntry,
    sys::{System, is_under},
};

/// HKCU\Software\<this>: the Settings > Apps entry.
pub const UNINSTALL_KEY: &str = "Microsoft\\Windows\\CurrentVersion\\Uninstall\\BoltTorrent";
pub const APP_EXE: &str = "bolttorrent.exe";
pub const CLASSIC_EXE: &str = "bolttorrent-classic.exe";
/// The copy of the setup kept in the install folder: Settings > Apps runs it to uninstall,
/// change or repair.
pub const SETUP_EXE: &str = "bolttorrent-setup.exe";
pub const RECORD: &str = "install.json";
/// What tools\deploy.ps1 installed before the setup existed.
pub const LEGACY_UNINSTALL: &str = "uninstall.ps1";
pub const SHORTCUT: &str = "BoltTorrent.lnk";
/// Text files the release puts next to the exes (the payload carries them; uninstall removes
/// them even from a folder without a record).
pub const DOCS: [&str; 3] = ["LICENSE", "NOTICE", "THIRD-PARTY-NOTICES.md"];

/// The choices on the «Options» page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Options {
    pub desktop_shortcut: bool,
    /// Start with Windows (the app's own setting: `"<exe>" --minimized` under the Run key).
    pub autostart: bool,
    /// Open .torrent files.
    pub torrent: bool,
    /// Open magnet links.
    pub magnet: bool,
}

impl Default for Options {
    /// A first install: a desktop shortcut, the handlers on (a torrent client is expected to open
    /// torrents; uninstall gives them back), no start with Windows (the app's own default).
    fn default() -> Self {
        Options {
            desktop_shortcut: true,
            autostart: false,
            torrent: true,
            magnet: true,
        }
    }
}

impl Options {
    pub fn assoc(&self) -> winint::Assoc {
        winint::Assoc {
            torrent: self.torrent,
            magnet: self.magnet,
        }
    }
}

/// `install.json`: what this setup put in the folder.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    pub version: String,
    #[serde(default)]
    pub built: Option<u64>,
    pub files: Vec<FileEntry>,
    pub options: Options,
    /// yyyymmdd of the first install.
    #[serde(default)]
    pub installed: String,
}

/// An installed BoltTorrent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Installed {
    pub dir: PathBuf,
    /// From the record, else from the Apps entry; none when neither says.
    pub version: Option<String>,
    pub built: Option<u64>,
    pub record: Option<Record>,
    /// Installed by tools\deploy.ps1 (its uninstall.ps1 is the Apps entry's command).
    pub by_script: bool,
    /// bolttorrent.exe is missing: only Repair or Uninstall make sense.
    pub broken: bool,
}

impl Installed {
    pub fn app_exe(&self) -> PathBuf {
        self.dir.join(APP_EXE)
    }
}

/// The folder an existing Apps entry names, else the default one.
pub fn install_dir(sys: &System) -> PathBuf {
    sys.reg()
        .get(&sys.root.at(UNINSTALL_KEY), "InstallLocation")
        .filter(|s| !s.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| sys.paths.install.clone())
}

pub fn read_record(sys: &System, dir: &Path) -> Option<Record> {
    let bytes = sys.fs.read(&dir.join(RECORD)).ok()?;
    serde_json::from_slice(&bytes).ok()
}

/// The installed BoltTorrent, if there is one: an Apps entry or a bolttorrent.exe in the folder.
pub fn detect(sys: &System) -> Option<Installed> {
    let key = sys.root.at(UNINSTALL_KEY);
    let reg = sys.reg();
    let entry = reg.exists(&key);
    let dir = install_dir(sys);
    let exe = sys.fs.exists(&dir.join(APP_EXE));
    if !entry && !exe {
        return None;
    }
    let by_script = reg
        .get(&key, "UninstallString")
        .is_some_and(|u| u.to_lowercase().contains(LEGACY_UNINSTALL));
    let record = read_record(sys, &dir);
    // tools\deploy.ps1 run after the setup replaces the exes and the entry but leaves the
    // setup's record behind: then the entry, not the record, says what is installed
    let trusted = record.as_ref().filter(|_| !by_script);
    let version = trusted
        .map(|r| r.version.clone())
        .or_else(|| reg.get(&key, "DisplayVersion"))
        .filter(|v| !v.is_empty());
    let built = match trusted {
        Some(r) => r.built,
        None if by_script => None,
        None => reg
            .get(&key, "BoltTorrentBuild")
            .and_then(|b| b.trim().parse().ok()),
    };
    Some(Installed {
        dir,
        version,
        built,
        record,
        by_script,
        broken: !exe,
    })
}

/// The options as Windows has them for this install.
pub fn current_options(sys: &System, inst: &Installed) -> Options {
    let exe = inst.app_exe();
    let desktop = sys.paths.desktop.join(SHORTCUT);
    let desktop_shortcut = sys.fs.exists(&desktop)
        && sys
            .shell
            .read_shortcut(&desktop)
            .is_none_or(|s| is_under(&s.target, &inst.dir));
    let autostart = winint::autostart_command(&sys.root)
        .is_some_and(|c| c.to_lowercase().contains(&exe.display().to_string().to_lowercase()));
    let assoc = winint::registered(&sys.root, &exe);
    Options {
        desktop_shortcut,
        autostart,
        torrent: assoc.torrent,
        magnet: assoc.magnet,
    }
}

/// yyyymmdd of today (UTC: the Apps entry only shows the day).
pub fn today() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let days = (secs / 86_400) as i64;
    // civil from days (Howard Hinnant's algorithm)
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}{m:02}{d:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn today_is_a_date() {
        let t = today();
        assert_eq!(t.len(), 8);
        assert!(t.starts_with("20"));
    }
}
