//! Starts the automation (RSS, the speed schedule, what happens when a download finishes, the
//! tray) and holds the window's commands for the parts that touch Windows: the settings kept in
//! the registry, pause and resume all, file associations.

use std::{sync::Arc, time::Duration};

use bolttorrent_core::{EventKind, PauseReason};
use tauri::{AppHandle, Emitter, State};

use crate::{
    files::now_unix,
    notify::{self, DoneWatch},
    state::AppState,
    tray,
    winint::{self, Assoc, Root},
};

type St<'a> = State<'a, Arc<AppState>>;
type Res<T> = Result<T, String>;

pub fn start(app: &AppHandle, state: &Arc<AppState>) {
    let rt = state.rt.clone();
    rt.spawn(crate::rss::run(state.clone()));
    rt.spawn(crate::schedule::run(state.clone()));

    // `rss-changed` to the window, a burst of changes as one event
    let (h, mut rx) = (app.clone(), state.rss.changed.subscribe());
    rt.spawn(async move {
        while rx.changed().await.is_ok() {
            tokio::time::sleep(Duration::from_millis(250)).await;
            rx.borrow_and_update();
            let _ = h.emit("rss-changed", ());
        }
    });

    let starts_with_notifications = {
        let settings = state.settings.lock();
        settings.notify_done || settings.notify_adapter
    };
    if starts_with_notifications {
        notify::register_sender(state, true);
    }
    let st = state.clone();
    let mut adapter_rev = st.engine.snapshot().events_rev;
    rt.spawn(async move {
        let mut done = DoneWatch::new(now_unix());
        let mut rx = st.engine.subscribe();
        loop {
            let rev = rx.borrow_and_update().events_rev;
            for e in done.take(rev, || st.engine.events()) {
                tracing::info!(
                    "Download complete: {}",
                    e.name.as_deref().unwrap_or_default()
                );
                notify::on_done(&st, &e);
            }
            if rev > adapter_rev {
                let (latest, events) = st.engine.events_since(adapter_rev);
                adapter_rev = latest;
                for e in events.iter().rev() {
                    if e.kind == EventKind::AdapterLost {
                        notify::on_adapter_lost(&st);
                    }
                }
            }
            if rx.changed().await.is_err() {
                break;
            }
        }
    });

    tray::sync(app, state);
}

/// Pauses every torrent, or resumes every one paused by hand. Returns how many changed.
pub async fn pause_everything(state: &Arc<AppState>, pause: bool) -> usize {
    let snap = state.engine.snapshot();
    let targets: Vec<String> = snap
        .torrents
        .iter()
        .filter(|t| (t.pause_reason == Some(PauseReason::Manual)) != pause)
        .map(|t| t.info_hash.clone())
        .collect();
    let mut changed = 0;
    for hash in &targets {
        match state.engine.set_paused(hash, pause).await {
            Ok(()) => changed += 1,
            Err(e) => tracing::warn!(
                "Could not {} {hash}: {e:#}",
                if pause { "pause" } else { "resume" }
            ),
        }
    }
    tracing::info!(
        "{} {changed} of {} torrents",
        if pause { "Paused" } else { "Resumed" },
        targets.len()
    );
    changed
}

/// Keeps the settings, then changes what lives in Windows only where the user changed it:
/// "start with Windows" and the notification sender's name in the registry, the tray icon.
pub fn apply_settings(
    app: &AppHandle,
    state: &Arc<AppState>,
    incoming: serde_json::Value,
) -> anyhow::Result<()> {
    let (cur, next) = state.update_settings(incoming)?;
    let mut problem = None;
    if !state.offscreen {
        let root = Root::user();
        if next.start_with_windows != cur.start_with_windows {
            let exe = std::env::current_exe()?;
            if let Err(e) = winint::set_autostart(&root, next.start_with_windows, &exe) {
                problem = Some(format!("Could not change \"Start with Windows\": {e}"));
            }
            state.settings.lock().start_with_windows = winint::autostart(&root);
        }
        if next.notify_done != cur.notify_done || next.notify_adapter != cur.notify_adapter {
            notify::register_sender(state, next.notify_done || next.notify_adapter);
        }
    }
    tray::sync(app, state);
    state.schedule.wake.notify_one();
    if next.rss_refresh_mins != cur.rss_refresh_mins {
        state.rss.wake.notify_one();
    }
    match problem {
        Some(p) => anyhow::bail!(p),
        None => Ok(()),
    }
}

#[tauri::command]
pub async fn pause_all(state: St<'_>) -> Res<()> {
    pause_everything(state.inner(), true).await;
    Ok(())
}

#[tauri::command]
pub async fn resume_all(state: St<'_>) -> Res<()> {
    pause_everything(state.inner(), false).await;
    Ok(())
}

fn exe() -> Res<std::path::PathBuf> {
    std::env::current_exe().map_err(|e| format!("Could not find BoltTorrent's own file: {e}"))
}

#[tauri::command]
pub fn associations() -> Res<Assoc> {
    Ok(winint::associations(&Root::user(), &exe()?))
}

#[tauri::command]
pub fn set_associations(state: St, torrent: bool, magnet: bool) -> Res<Assoc> {
    if state.offscreen {
        return Err("Not changed in a background check".to_owned());
    }
    let (root, exe) = (Root::user(), exe()?);
    winint::set_associations(&root, &exe, Assoc { torrent, magnet })
        .map_err(|e| format!("Could not change the file associations: {e}"))?;
    winint::refresh_shell();
    tracing::info!("File associations: .torrent {torrent}, magnet {magnet}");
    Ok(winint::associations(&root, &exe))
}
