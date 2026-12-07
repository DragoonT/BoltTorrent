//! "Watch folders": a .torrent that lands in one of the chosen folders goes to Intake on its
//! own, like rqbit's --watch-folder. The file is renamed afterwards so it is taken only once.

use std::{path::PathBuf, sync::Arc, time::Duration};

use bolttorrent_core::{AddRequest, Kind, Source};

use crate::state::AppState;

pub async fn run(state: Arc<AppState>) {
    loop {
        tokio::time::sleep(Duration::from_secs(3)).await;
        let (on, dirs, folder) = {
            let s = state.settings.lock();
            (
                s.watch_enabled,
                s.watch_dirs.clone(),
                s.download_dir.clone(),
            )
        };
        if !on || dirs.is_empty() || !state.engine.snapshot().intake_link.is_up() {
            continue;
        }
        let entries = dirs
            .iter()
            .filter_map(|dir| std::fs::read_dir(dir).ok())
            .flat_map(|list| list.flatten());
        for entry in entries {
            let path = entry.path();
            let is_torrent = path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("torrent"));
            if !is_torrent || !path.is_file() {
                continue;
            }
            // a file still being written (a browser download) waits for the next round
            if std::fs::metadata(&path)
                .and_then(|m| m.modified())
                .is_ok_and(|t| t.elapsed().unwrap_or_default() < Duration::from_secs(2))
            {
                continue;
            }
            let ratio = state.engine.snapshot().settings.default_ratio_limit;
            let result = state
                .engine
                .add_request(AddRequest {
                    source: Source::File(path.clone()),
                    kind: Kind::Intake,
                    folder: PathBuf::from(&folder),
                    only_files: None,
                    start_paused: false,
                    ratio_limit: ratio,
                })
                .await;
            let suffix = match &result {
                Ok(_) => "added",
                Err(e) => {
                    tracing::warn!("Watch folder: could not add {}: {e:#}", path.display());
                    "error"
                }
            };
            let mut done = path.clone().into_os_string();
            done.push(format!(".{suffix}"));
            if let Err(e) = std::fs::rename(&path, &done) {
                tracing::warn!("Watch folder: could not rename {}: {e}", path.display());
            } else if result.is_ok() {
                tracing::info!("Watch folder: added {}", path.display());
            }
        }
    }
}
