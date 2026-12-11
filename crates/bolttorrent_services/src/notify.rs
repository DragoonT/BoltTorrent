//! When a download finishes: a Windows notification and the user's own program, both optional
//! and both off in background checks (`--offscreen`), so tests never show or start anything.

use std::{
    collections::HashSet,
    path::{Path, PathBuf},
    sync::Arc,
};

use bolttorrent_core::{Event, EventKind, Kind};

use crate::state::AppState;

/// The id Windows files our notifications under.
pub const APP_ID: &str = "dev.bolttorrent.app";

type Translate = fn(&'static str, &'static str) -> &'static str;
static TRANSLATE: std::sync::OnceLock<Translate> = std::sync::OnceLock::new();

pub fn set_notification_localizer(translate: Translate) {
    let _ = TRANSLATE.set(translate);
}

pub(crate) fn localize(en: &'static str, ru: &'static str) -> &'static str {
    TRANSLATE.get().map_or(en, |translate| translate(en, ru))
}

/// Picks the downloads that finished since the last look out of the engine's events, each once,
/// and none from before the window started.
pub struct DoneWatch {
    since: u64,
    rev: Option<u64>,
    seen: HashSet<(String, u64)>,
}

impl DoneWatch {
    pub fn new(since_unix: u64) -> Self {
        Self {
            since: since_unix,
            rev: None,
            seen: HashSet::new(),
        }
    }

    pub fn take(&mut self, events_rev: u64, events: impl FnOnce() -> Vec<Event>) -> Vec<Event> {
        if self.rev == Some(events_rev) {
            return Vec::new();
        }
        self.rev = Some(events_rev);
        let events = events();
        let mut out = Vec::new();
        for e in events.iter().rev() {
            if e.kind != EventKind::DownloadDone || e.at_unix < self.since {
                continue;
            }
            let key = (e.info_hash.clone().unwrap_or_default(), e.at_unix);
            if self.seen.insert(key) {
                out.push(e.clone());
            }
        }
        // the engine keeps the last few hundred events; forget what fell out of them
        let live: HashSet<(String, u64)> = events
            .iter()
            .map(|e| (e.info_hash.clone().unwrap_or_default(), e.at_unix))
            .collect();
        self.seen.retain(|k| live.contains(k));
        out
    }
}

/// Splits a command line the way Windows programs do: spaces separate, double quotes group,
/// backslashes before a quote escape it.
pub fn split_command(line: &str) -> Vec<String> {
    let chars: Vec<char> = line.chars().collect();
    let mut args = Vec::new();
    let mut cur = String::new();
    let (mut quoted, mut started) = (false, false);
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '\\' {
            let n = chars[i..].iter().take_while(|&&c| c == '\\').count();
            if chars.get(i + n) == Some(&'"') {
                cur.extend(std::iter::repeat_n('\\', n / 2));
                if n % 2 == 1 {
                    cur.push('"');
                    i += n + 1;
                } else {
                    i += n;
                }
            } else {
                cur.extend(std::iter::repeat_n('\\', n));
                i += n;
            }
            started = true;
            continue;
        }
        if c == '"' {
            if quoted && chars.get(i + 1) == Some(&'"') {
                cur.push('"');
                i += 2;
                continue;
            }
            quoted = !quoted;
            started = true;
        } else if c.is_whitespace() && !quoted {
            if started {
                args.push(std::mem::take(&mut cur));
                started = false;
            }
        } else {
            cur.push(c);
            started = true;
        }
        i += 1;
    }
    if started {
        args.push(cur);
    }
    args
}

/// Shells that would read a torrent's name as commands of their own.
const SHELLS: [&str; 6] = [
    "cmd",
    "cmd.exe",
    "powershell",
    "powershell.exe",
    "pwsh",
    "pwsh.exe",
];

/// Refuses a command line whose program is cmd, PowerShell or pwsh (any case, with or without a
/// path): a name like `x & del /q *` would run as a command there. A .cmd/.bat file is fine:
/// Windows passes it the values escaped.
pub fn check_program(template: &str) -> Result<(), String> {
    let Some(program) = split_command(template.trim()).into_iter().next() else {
        return Ok(());
    };
    let file = program
        .rsplit(['\\', '/'])
        .next()
        .unwrap_or(&program)
        .trim()
        .to_ascii_lowercase();
    if SHELLS.contains(&file.as_str()) {
        return Err(format!(
            "BoltTorrent does not start {program} for you: it would read the torrent's name as commands. \
             Point it at an .exe or a .cmd/.bat file instead; that file gets the values as arguments \
             and as BOLTTORRENT_NAME, BOLTTORRENT_FOLDER, BOLTTORRENT_HASH, BOLTTORRENT_CONTENT, \
             BOLTTORRENT_CATEGORY and BOLTTORRENT_TAGS"
        ));
    }
    Ok(())
}

/// A plain notification (the alerts of `alerts.rs`); nothing in background checks.
pub(crate) fn show(state: &AppState, title: &'static str, text: String) {
    if state.background || cfg!(test) {
        return;
    }
    let icon = icon_file(state.engine.data_dir());
    state
        .rt
        .spawn_blocking(move || toast(title, &text, icon.exists().then_some(icon.as_path())));
}

/// The picture shown in notifications, written next to the data when notifications are turned on.
fn icon_file(data_dir: &Path) -> PathBuf {
    data_dir.join("notify-icon.png")
}

pub const ICON_PNG: &[u8] = include_bytes!("../icons/icon.png");

#[cfg(windows)]
fn make_toast(title: &str, text: &str, icon: Option<&Path>) -> tauri_winrt_notification::Toast {
    use tauri_winrt_notification::{IconCrop, Toast};
    let mut t = Toast::new(APP_ID).title(title).text1(text);
    if let Some(icon) = icon {
        t = t.icon(icon, IconCrop::Square, "BoltTorrent");
    }
    t
}

#[cfg(windows)]
fn show_toast(t: tauri_winrt_notification::Toast) {
    if let Err(e) = t.show() {
        tracing::warn!("Could not show the notification: {e}");
    }
}

#[cfg(windows)]
fn toast(title: &str, text: &str, icon: Option<&Path>) {
    show_toast(make_toast(title, text, icon));
}

#[cfg(not(windows))]
fn toast(_title: &str, _text: &str, _icon: Option<&Path>) {}

#[cfg(windows)]
pub fn on_disk_guard(state: &AppState, volume: &str) {
    if !state.alerts.get().show {
        return;
    }
    let title = localize("Low disk space", "Мало места на диске");
    let text = format!(
        "{volume} · {}",
        localize(
            "Intake downloads are paused until there is enough free space.",
            "Загрузки Приёмной приостановлены, пока не освободится место.",
        ),
    );
    let icon = icon_file(state.engine.data_dir());
    state.rt.spawn_blocking(move || {
        toast(title, &text, icon.exists().then_some(icon.as_path()));
    });
}

pub fn register_sender(state: &AppState, on: bool) {
    if state.background || cfg!(test) {
        return;
    }
    let root = crate::winint::Root::user();
    if crate::winint::notifications(&root, APP_ID) == on {
        return;
    }
    let icon = icon_file(state.engine.data_dir());
    if on && !icon.exists() {
        let _ = std::fs::write(&icon, ICON_PNG);
    }
    let icon = icon.exists().then_some(icon);
    if let Err(e) = crate::winint::set_notifications(&root, on, APP_ID, icon.as_deref()) {
        tracing::warn!("Could not register the notification sender: {e}");
    }
}

pub fn on_adapter_lost(state: &AppState) {
    if state.background
        || cfg!(test)
        || !state.settings.lock().notify_adapter
        || !state.alerts.get().show
    {
        return;
    }
    let adapter = &state.engine.config().interface;
    let text = format!("Air stopped: {adapter} is gone. Seeding resumes when it is back.");
    let icon = icon_file(state.engine.data_dir());
    state
        .rt
        .spawn_blocking(move || toast("BoltTorrent", &text, icon.exists().then_some(icon.as_path())));
}

/// A download finished: tell the user, run their program and send the e-mail, as the settings
/// say. With a folder for finished downloads the engine reports the download once its move is
/// over, so %D and %F are in the new folder; when the move failed, in the old one.
pub fn on_done(state: &Arc<AppState>, e: &Event) {
    let name = e.name.clone().unwrap_or_default();
    let hash = e.info_hash.clone().unwrap_or_default();
    let snap = state.engine.snapshot();
    let row = snap.torrents.iter().find(|t| t.info_hash == hash);
    let folder = row
        .map(|t| t.folder.display().to_string())
        .unwrap_or_default();
    let alerts = state.alerts.get();
    if let Some(row) = row {
        crate::alerts::mail_done(state, row);
    }
    let not_moved = match (row, snap.settings.move_completed_to.as_ref()) {
        (Some(t), Some(target)) if t.kind == Kind::Intake && !t.folder.starts_with(target) => {
            Some(target.clone())
        }
        _ => None,
    };
    if state.background || cfg!(test) {
        return;
    }
    let (notify, program) = {
        let s = state.settings.lock();
        (s.notify_done && alerts.show, s.run_on_done.clone())
    };
    if notify {
        if !crate::winint::notifications(&crate::winint::Root::user(), APP_ID) {
            tracing::warn!(
                "Windows does not know BoltTorrent as a sender and may drop the notification: \
                 switch notifications off and on in Settings"
            );
        }
        let icon = icon_file(state.engine.data_dir());
        let icon = icon.exists().then_some(icon);
        let text = name.clone();
        let title = localize("Download complete", "Загрузка завершена");
        #[cfg(windows)]
        {
            let folder = row.map(|t| t.folder.clone());
            let events = state.events.clone();
            state.rt.spawn_blocking(move || {
                let mut toast = make_toast(title, &text, icon.as_deref());
                if folder.is_some() {
                    toast = toast.add_button(localize("Open folder", "Открыть папку"), "folder");
                }
                show_toast(
                    toast
                        .add_button(localize("Show", "Показать"), "show")
                        .on_activated(move |action| {
                            match action.as_deref() {
                                Some("folder") => {
                                    if let Some(folder) = &folder
                                        && let Err(e) = crate::sys::reveal(folder)
                                    {
                                        tracing::warn!("Could not open {}: {e}", folder.display());
                                    }
                                }
                                Some("show") => {
                                    let _ = events.send(crate::ServiceEvent::ShowRequested);
                                }
                                _ => {}
                            }
                            Ok(())
                        }),
                );
            });
        }
        #[cfg(not(windows))]
        state
            .rt
            .spawn_blocking(move || toast(title, &text, icon.as_deref()));
    }
    if let Some(p) = program.filter(|p| !p.trim().is_empty()) {
        if let Some(target) = not_moved {
            tracing::warn!(
                "\"{name}\" could not be moved to {}: the program gets its old folder {folder}",
                target.display()
            );
        }
        let values = row.map_or_else(
            || crate::programs::Values {
                name: name.clone(),
                save_path: folder.clone(),
                content_path: folder.clone(),
                id: hash.clone(),
                hash_v1: hash.clone(),
                hash_v2: "-".into(),
                ..Default::default()
            },
            |row| crate::programs::Values::of(&state.engine, row),
        );
        match crate::programs::run(&p, &values, alerts.console) {
            Ok(()) => tracing::info!("Started the program for \"{name}\""),
            Err(e) => tracing::warn!("Could not start the program for \"{name}\": {e}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ev(kind: EventKind, hash: &str, at: u64) -> Event {
        Event {
            at_unix: at,
            kind,
            scope: None,
            info_hash: Some(hash.to_owned()),
            name: Some(format!("n{hash}")),
            text: String::new(),
        }
    }

    #[test]
    fn each_finished_download_once_and_none_from_before() {
        let mut w = DoneWatch::new(100);
        // newest first, as the engine keeps them
        let list = vec![
            ev(EventKind::DownloadDone, "b", 120),
            ev(EventKind::Added, "c", 110),
            ev(EventKind::DownloadDone, "a", 50),
        ];
        let got = w.take(1, || list.clone());
        assert_eq!(
            got.iter()
                .map(|e| e.info_hash.as_deref().unwrap())
                .collect::<Vec<_>>(),
            ["b"]
        );
        assert!(
            w.take(1, || panic!("same revision: not read again"))
                .is_empty()
        );
        assert!(w.take(2, || list.clone()).is_empty());
        let mut more = list.clone();
        more.insert(0, ev(EventKind::DownloadDone, "d", 130));
        let got = w.take(3, || more);
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].name.as_deref(), Some("nd"));
    }

    #[test]
    fn command_lines_split_like_windows() {
        assert_eq!(
            split_command(r#""C:\Program Files\x.exe" -a "two words" end"#),
            ["C:\\Program Files\\x.exe", "-a", "two words", "end"]
        );
        assert_eq!(split_command(r#"a\\b "q\"x" """#), ["a\\\\b", "q\"x", ""]);
        assert_eq!(split_command("   "), Vec::<String>::new());
    }

    #[test]
    fn shells_are_refused_as_the_program() {
        for bad in [
            "cmd /c echo %N",
            "CMD.EXE /c x",
            r"C:\Windows\System32\cmd.exe /c x",
            "powershell -c x",
            "PowerShell.exe -File x.ps1",
            r#""C:\Program Files\PowerShell\7\pwsh.exe" -c x"#,
            "pwsh",
        ] {
            let err = check_program(bad).unwrap_err();
            assert!(
                err.contains(".exe") && err.contains(".cmd/.bat"),
                "{bad}: {err}"
            );
            let v = crate::programs::Values::default();
            assert!(crate::programs::run(bad, &v, false).is_err(), "{bad}");
        }
        for fine in [
            "notify.exe %N",
            r"C:\Tools\cmdtool.exe",
            r#""C:\Tools\done.cmd" "%N" "%F""#,
            "pwsh-helper.bat",
            "",
        ] {
            assert!(check_program(fine).is_ok(), "{fine}");
        }
    }

    #[cfg(windows)]
    #[test]
    fn the_program_starts_hidden_and_gets_the_values_as_variables() {
        let dir = tempfile::tempdir().unwrap();
        let script = dir.path().join("done.cmd");
        std::fs::write(
            &script,
            "@echo off\r\n\
             >\"%~dp0%~1.txt\" echo %BOLTTORRENT_NAME%\r\n\
             >>\"%~dp0%~1.txt\" echo %BOLTTORRENT_FOLDER%\r\n\
             >>\"%~dp0%~1.txt\" echo %BOLTTORRENT_HASH%\r\n",
        )
        .unwrap();
        let file = dir.path().join("abc123.txt");
        let template = format!("\"{}\" %H", script.display());
        let v = crate::programs::Values {
            name: "My Film".into(),
            save_path: "D:\\Down loads\\My Film".into(),
            id: "abc123".into(),
            ..Default::default()
        };
        crate::programs::run(&template, &v, false).unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        let mut text = String::new();
        while std::time::Instant::now() < deadline {
            text = std::fs::read_to_string(&file).unwrap_or_default();
            if text.lines().count() >= 3 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        assert_eq!(
            text.lines().collect::<Vec<_>>(),
            ["My Film", "D:\\Down loads\\My Film", "abc123"],
            "the program ran with %H filled in and the values in its environment"
        );
        assert!(crate::programs::run("", &v, false).is_err());
    }
}
