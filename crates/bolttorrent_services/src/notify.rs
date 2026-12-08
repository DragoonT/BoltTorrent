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

fn localize(en: &'static str, ru: &'static str) -> &'static str {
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

/// `s` with %N, %F and %H replaced in one pass: a value that itself holds "%H" stays as it is.
fn fill(s: &str, name: &str, folder: &str, hash: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(at) = rest.find('%') {
        out.push_str(&rest[..at]);
        let after = &rest[at + 1..];
        let value = match after.as_bytes().first() {
            Some(b'N') => Some(name),
            Some(b'F') => Some(folder),
            Some(b'H') => Some(hash),
            _ => None,
        };
        match value {
            Some(v) => {
                out.push_str(v);
                rest = &after[1..];
            }
            None => {
                out.push('%');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// The program and its arguments with %N (name), %F (folder) and %H (info hash) filled in.
/// The line is split before the values go in, so a torrent's name stays one argument whatever
/// it contains.
pub fn build_command(
    template: &str,
    name: &str,
    folder: &str,
    hash: &str,
) -> Option<(String, Vec<String>)> {
    let mut parts = split_command(template.trim()).into_iter();
    let program = parts.next().filter(|p| !p.is_empty())?;
    Some((
        fill(&program, name, folder, hash),
        parts.map(|a| fill(&a, name, folder, hash)).collect(),
    ))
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
             and as BOLTTORRENT_NAME, BOLTTORRENT_FOLDER and BOLTTORRENT_HASH"
        ));
    }
    Ok(())
}

/// Starts the program and does not wait for it. A console program gets no window; a program
/// with a window of its own shows it, as the user asked for. The values also come as the
/// environment variables BOLTTORRENT_NAME, BOLTTORRENT_FOLDER and BOLTTORRENT_HASH.
pub fn run_program(template: &str, name: &str, folder: &str, hash: &str) -> std::io::Result<()> {
    check_program(template).map_err(std::io::Error::other)?;
    let Some((program, args)) = build_command(template, name, folder, hash) else {
        return Err(std::io::Error::other("The command line is empty"));
    };
    let mut cmd = std::process::Command::new(program);
    cmd.args(args)
        .env("BOLTTORRENT_NAME", name)
        .env("BOLTTORRENT_FOLDER", folder)
        .env("BOLTTORRENT_HASH", hash)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW | CREATE_NEW_PROCESS_GROUP);
    }
    cmd.spawn().map(drop)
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
    if state.background || cfg!(test) || !state.settings.lock().notify_adapter {
        return;
    }
    let adapter = &state.engine.config().interface;
    let text = format!("Air stopped: {adapter} is gone. Seeding resumes when it is back.");
    let icon = icon_file(state.engine.data_dir());
    state
        .rt
        .spawn_blocking(move || toast("BoltTorrent", &text, icon.exists().then_some(icon.as_path())));
}

/// A download finished: tell the user and run their program, as the settings say. With a folder
/// for finished downloads the engine reports the download once its move is over, so %F is the
/// new folder; when the move failed it is the old one.
pub fn on_done(state: &Arc<AppState>, e: &Event) {
    let name = e.name.clone().unwrap_or_default();
    let hash = e.info_hash.clone().unwrap_or_default();
    let snap = state.engine.snapshot();
    let row = snap.torrents.iter().find(|t| t.info_hash == hash);
    let folder = row
        .map(|t| t.folder.display().to_string())
        .unwrap_or_default();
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
        (s.notify_done, s.run_on_done.clone())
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
        match run_program(&p, &name, &folder, &hash) {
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
    fn placeholders_stay_inside_their_argument() {
        let (p, args) = build_command(
            r#"notify.exe "%N" --dir=%F %H"#,
            "Bad \" & del x",
            "D:\\Down loads\\Bad",
            "abc",
        )
        .unwrap();
        assert_eq!(p, "notify.exe");
        assert_eq!(args, ["Bad \" & del x", "--dir=D:\\Down loads\\Bad", "abc"]);
        assert!(build_command("  ", "n", "f", "h").is_none());
    }

    #[test]
    fn placeholders_are_filled_in_one_pass() {
        let (_, args) =
            build_command("x.exe %N %F %H 100% %%N %X", "Show %H %F", "D:\\%N", "abc").unwrap();
        assert_eq!(
            args,
            ["Show %H %F", "D:\\%N", "abc", "100%", "%Show %H %F", "%X"]
        );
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
            assert!(run_program(bad, "n", "f", "h").is_err(), "{bad}");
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
        run_program(&template, "My Film", "D:\\Down loads\\My Film", "abc123").unwrap();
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
        assert!(run_program("", "n", "f", "h").is_err());
    }
}
