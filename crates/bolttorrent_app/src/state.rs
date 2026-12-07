//! What the window keeps besides the engine: its own settings and the "after all downloads"
//! countdown.

use std::{
    collections::HashSet,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::Duration,
};

use parking_lot::Mutex;
use bolttorrent_core::{Engine, Kind, PauseReason, SeedState, Snapshot, TorrentRow};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};

use crate::{dto::ContentCache, sys};

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "lowercase")]
pub enum AfterDone {
    #[default]
    Nothing,
    Sleep,
    Shutdown,
}

/// The settings the window sends and receives; the last three are shown, not changed here.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct AppSettings {
    pub theme: String,
    pub after_done: AfterDone,
    pub download_dir: String,
    pub interface: String,
    pub config_path: String,
    pub data_dir: String,
    #[serde(default)]
    pub watch_enabled: bool,
    #[serde(default)]
    pub watch_dir: String,
    #[serde(default)]
    pub api_enabled: bool,
    #[serde(default = "default_api_port")]
    pub api_port: u16,
    #[serde(default = "default_log_level")]
    pub log_level: String,
}

fn default_api_port() -> u16 {
    3030
}

fn default_log_level() -> String {
    "info".to_owned()
}

/// The part kept on disk (`window.json` in the data folder). "After all downloads" is not
/// kept: shutting the computer down must not survive a restart unnoticed.
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Saved {
    theme: Option<String>,
    download_dir: Option<String>,
    watch_enabled: bool,
    watch_dir: Option<String>,
    api_enabled: bool,
    api_port: Option<u16>,
    log_level: Option<String>,
}

/// The log level the window last chose, read before anything logs.
pub fn saved_log_level(data_dir: &Path) -> String {
    std::fs::read(data_dir.join("window.json"))
        .ok()
        .and_then(|b| serde_json::from_slice::<Saved>(&b).ok())
        .and_then(|s| s.log_level)
        .unwrap_or_else(default_log_level)
}

pub struct AppState {
    pub engine: Engine,
    pub rt: tokio::runtime::Handle,
    pub settings: Mutex<AppSettings>,
    pub content: ContentCache,
    pub quiet_upload_bps: u64,
    pub offscreen: bool,
    /// Items from the command line, handed to the window once it is ready.
    pub pending: Mutex<Vec<String>>,
    /// Bumped to cancel a running countdown.
    pub after_gen: AtomicU64,
    /// Downloads seen under way and not finished yet; the countdown starts when all of them are.
    pub waiting: Mutex<HashSet<String>>,
    /// Whether the last snapshot had a download under way (rechecked when the countdown ends).
    pub busy_now: AtomicBool,
    /// A countdown is running.
    pub counting: AtomicBool,
    /// Serialises turning the local API on and off.
    pub api_lock: tokio::sync::Mutex<()>,
    pub logging: crate::logs::Logging,
    /// The loopback server for players: its port and path secret.
    pub streams: Mutex<Option<crate::server::Streams>>,
    /// The local API listener, while it is on.
    pub api_task: Mutex<Option<tokio::task::JoinHandle<()>>>,
    settings_file: PathBuf,
}

fn default_download_dir() -> String {
    std::env::var_os("USERPROFILE")
        .map(|p| PathBuf::from(p).join("Downloads"))
        .unwrap_or_else(|| PathBuf::from("."))
        .display()
        .to_string()
}

impl AppState {
    pub fn new(
        engine: Engine,
        rt: tokio::runtime::Handle,
        config_path: &Path,
        offscreen: bool,
        pending: Vec<String>,
        logging: crate::logs::Logging,
    ) -> Self {
        let data_dir = engine.data_dir().to_path_buf();
        let settings_file = data_dir.join("window.json");
        let saved: Saved = std::fs::read(&settings_file)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        let cfg = engine.config();
        let settings = AppSettings {
            theme: saved.theme.unwrap_or_else(|| "system".to_owned()),
            after_done: AfterDone::Nothing,
            download_dir: saved.download_dir.unwrap_or_else(default_download_dir),
            interface: cfg.interface.clone(),
            config_path: config_path.display().to_string(),
            data_dir: data_dir.display().to_string(),
            watch_enabled: saved.watch_enabled,
            watch_dir: saved.watch_dir.unwrap_or_default(),
            api_enabled: saved.api_enabled,
            api_port: saved.api_port.unwrap_or_else(default_api_port),
            log_level: saved.log_level.unwrap_or_else(default_log_level),
        };
        let quiet_upload_bps = u64::from(cfg.quiet_upload_kib) * 1024;
        Self {
            engine,
            rt,
            settings: Mutex::new(settings),
            content: ContentCache::default(),
            quiet_upload_bps,
            offscreen,
            pending: Mutex::new(pending),
            after_gen: AtomicU64::new(0),
            waiting: Mutex::new(HashSet::new()),
            busy_now: AtomicBool::new(false),
            counting: AtomicBool::new(false),
            api_lock: tokio::sync::Mutex::new(()),
            logging,
            streams: Mutex::new(None),
            api_task: Mutex::new(None),
            settings_file,
        }
    }

    pub fn set_settings(&self, next: AppSettings) -> anyhow::Result<()> {
        let theme = match next.theme.as_str() {
            "dark" | "light" | "system" => next.theme.clone(),
            _ => "system".to_owned(),
        };
        let mut cur = self.settings.lock();
        if cur.after_done != next.after_done {
            // a new choice starts from scratch: no countdown left from the old one
            self.after_gen.fetch_add(1, Ordering::SeqCst);
        }
        cur.theme = theme;
        cur.after_done = next.after_done;
        cur.download_dir = next.download_dir;
        cur.watch_enabled = next.watch_enabled;
        cur.watch_dir = next.watch_dir;
        cur.api_enabled = next.api_enabled;
        if next.api_port >= 1024 {
            cur.api_port = next.api_port;
        }
        if cur.log_level != next.log_level {
            self.logging.set_level(&next.log_level)?;
            cur.log_level = next.log_level;
        }
        let saved = Saved {
            theme: Some(cur.theme.clone()),
            download_dir: Some(cur.download_dir.clone()),
            watch_enabled: cur.watch_enabled,
            watch_dir: Some(cur.watch_dir.clone()),
            api_enabled: cur.api_enabled,
            api_port: Some(cur.api_port),
            log_level: Some(cur.log_level.clone()),
        };
        let tmp = self.settings_file.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(&saved)?)?;
        std::fs::rename(&tmp, &self.settings_file)?;
        Ok(())
    }
}

const COUNTDOWN: u64 = 60;

fn busy(t: &TorrentRow) -> bool {
    t.kind == Kind::Intake
        && matches!(
            t.state,
            SeedState::Downloading | SeedState::Queued | SeedState::Checking { .. }
        )
}

/// True once every download that was seen under way has really finished. Pausing a download by
/// hand takes it out of the count; removing it too. One that stopped on an error keeps the
/// countdown from starting: the computer should not sleep over a failed download.
pub fn downloads_done(waiting: &mut HashSet<String>, snap: &Snapshot) -> bool {
    for t in &snap.torrents {
        if busy(t) && !t.finished {
            waiting.insert(t.info_hash.clone());
        }
    }
    waiting.retain(|h| {
        snap.torrents
            .iter()
            .any(|t| &t.info_hash == h && t.pause_reason != Some(PauseReason::Manual))
    });
    if snap.torrents.iter().any(busy) || waiting.is_empty() {
        return false;
    }
    let all = waiting.iter().all(|h| {
        snap.torrents
            .iter()
            .any(|t| &t.info_hash == h && t.finished)
    });
    if all {
        waiting.clear();
    }
    all
}

/// Starts the countdown when the last download finished. Only judged while the adapter is up:
/// losing it stops the downloads too, and that is not "done".
pub fn watch_after_done(app: &AppHandle, state: &Arc<AppState>, snap: &Snapshot) {
    if !snap.link.is_up() {
        return;
    }
    let busy_any = snap.torrents.iter().any(busy);
    state.busy_now.store(busy_any, Ordering::SeqCst);
    // a new download during the countdown cancels it: the computer waits for that one too
    if busy_any && state.counting.swap(false, Ordering::SeqCst) {
        state.after_gen.fetch_add(1, Ordering::SeqCst);
        let _ = app.emit(
            "after-done",
            serde_json::json!({ "action": "cancelled", "seconds": 0 }),
        );
    }
    let done = downloads_done(&mut state.waiting.lock(), snap);
    let action = state.settings.lock().after_done;
    if !done || action == AfterDone::Nothing {
        return;
    }
    let generation = state.after_gen.fetch_add(1, Ordering::SeqCst) + 1;
    state.counting.store(true, Ordering::SeqCst);
    let _ = app.emit(
        "after-done",
        serde_json::json!({ "action": action, "seconds": COUNTDOWN }),
    );
    let (state, app) = (state.clone(), app.clone());
    state.rt.clone().spawn(async move {
        tokio::time::sleep(Duration::from_secs(COUNTDOWN)).await;
        // the last look before acting: nothing started, nothing waiting (a failed download
        // stays in `waiting`), the choice unchanged
        let cancelled = state.after_gen.load(Ordering::SeqCst) != generation;
        state.counting.store(false, Ordering::SeqCst);
        if cancelled
            || state.settings.lock().after_done != action
            || state.busy_now.load(Ordering::SeqCst)
            || !state.waiting.lock().is_empty()
        {
            return;
        }
        match action {
            AfterDone::Sleep => {
                if !sys::sleep() {
                    tracing::warn!("sleep was refused by Windows");
                }
            }
            AfterDone::Shutdown => {
                // save the list and stop announcing before Windows closes us
                state.engine.shutdown().await;
                if let Err(e) = sys::shutdown() {
                    tracing::warn!("shutdown failed: {e}");
                }
                app.exit(0);
            }
            AfterDone::Nothing => {}
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(hash: &str, state: SeedState, finished: bool) -> TorrentRow {
        TorrentRow {
            info_hash: hash.to_owned(),
            kind: Kind::Intake,
            state,
            finished,
            ..Default::default()
        }
    }

    fn snap(rows: Vec<TorrentRow>) -> Snapshot {
        Snapshot {
            torrents: rows,
            ..Snapshot::empty("")
        }
    }

    #[test]
    fn fires_once_when_the_downloads_finish() {
        let mut w = HashSet::new();
        assert!(!downloads_done(
            &mut w,
            &snap(vec![row("a", SeedState::Downloading, false)])
        ));
        assert!(downloads_done(
            &mut w,
            &snap(vec![row("a", SeedState::Seeding, true)])
        ));
        assert!(!downloads_done(
            &mut w,
            &snap(vec![row("a", SeedState::Seeding, true)])
        ));
    }

    #[test]
    fn pause_remove_and_error_do_not_count_as_done() {
        let mut w = HashSet::new();
        downloads_done(&mut w, &snap(vec![row("a", SeedState::Downloading, false)]));
        let mut paused = row("a", SeedState::Paused, false);
        paused.pause_reason = Some(PauseReason::Manual);
        assert!(!downloads_done(&mut w, &snap(vec![paused])));

        downloads_done(&mut w, &snap(vec![row("b", SeedState::Downloading, false)]));
        assert!(!downloads_done(&mut w, &snap(vec![])), "removed");

        downloads_done(&mut w, &snap(vec![row("c", SeedState::Downloading, false)]));
        assert!(!downloads_done(
            &mut w,
            &snap(vec![row("c", SeedState::Error, false)])
        ));
    }

    #[test]
    fn a_queue_promotion_glimpse_is_not_done() {
        let mut w = HashSet::new();
        downloads_done(
            &mut w,
            &snap(vec![
                row("a", SeedState::Downloading, false),
                row("b", SeedState::Queued, false),
            ]),
        );
        // one snapshot catches b between "queued" and "downloading"
        assert!(!downloads_done(
            &mut w,
            &snap(vec![
                row("a", SeedState::Seeding, true),
                row("b", SeedState::Paused, false)
            ])
        ));
        assert!(downloads_done(
            &mut w,
            &snap(vec![
                row("a", SeedState::Seeding, true),
                row("b", SeedState::Seeding, true)
            ])
        ));
    }

    #[test]
    fn rechecking_a_finished_download_is_not_a_download() {
        let mut w = HashSet::new();
        assert!(!downloads_done(
            &mut w,
            &snap(vec![row("a", SeedState::Checking { fraction: 0.5 }, true)])
        ));
        assert!(!downloads_done(
            &mut w,
            &snap(vec![row("a", SeedState::Seeding, true)])
        ));
    }
}
