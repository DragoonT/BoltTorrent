//! What the window can ask. Errors travel as one line of plain text.

use std::{path::PathBuf, sync::Arc, time::Duration};

use bolttorrent_core::{AddRequest, EngineOptions, Source, SpeedMode};
use tauri::{AppHandle, Emitter, State, WebviewWindow};
use tauri_plugin_dialog::DialogExt;

use crate::{
    dto::{
        self, AddDto, CategoryDto, DayDto, EventDto, FileDto, FilePriorityDto, HavesDto,
        HistoryDto, KindDto, PreviewDto, SnapshotDto, SourceDto, TorrentInfoDto, TrackerEntryDto,
        WindowShareDto,
    },
    state::{AppSettings, AppState},
    sys,
};

type Res<T> = Result<T, String>;
type St<'a> = State<'a, Arc<AppState>>;

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

fn source(s: SourceDto) -> Source {
    match s {
        SourceDto::File(f) => Source::File(PathBuf::from(f)),
        SourceDto::Magnet(m) => Source::Magnet(m),
    }
}

/// What the biggest chosen file of a torrent is (video, audio…), computed once per torrent.
pub fn content_hint(state: &AppState, t: &bolttorrent_core::TorrentRow) -> &'static str {
    state.content.get_or(&t.info_hash, || {
        let files = state.engine.files(&t.info_hash).ok()?;
        let list: Vec<_> = files
            .into_iter()
            .filter(|f| f.included)
            .map(|f| (f.path, f.length))
            .collect();
        Some(dto::content_of(&list))
    })
}

pub fn snapshot_dto(state: &AppState) -> SnapshotDto {
    let snap = state.engine.snapshot();
    dto::snapshot(&snap, state.quiet_upload_bps, state.engine.network(), |t| {
        content_hint(state, t)
    })
}

#[tauri::command]
pub fn snapshot(state: St) -> SnapshotDto {
    snapshot_dto(&state)
}

#[tauri::command]
pub fn history(state: St) -> HistoryDto {
    state.engine.history().into()
}

#[tauri::command]
pub fn window_shares(state: St, from_unix: u64, to_unix: u64) -> Vec<WindowShareDto> {
    state
        .engine
        .window(from_unix, to_unix)
        .into_iter()
        .map(Into::into)
        .collect()
}

#[tauri::command]
pub fn events(state: St) -> Vec<EventDto> {
    state.engine.events().into_iter().map(Into::into).collect()
}

#[tauri::command]
pub fn daily(state: St) -> Vec<DayDto> {
    state
        .engine
        .daily()
        .into_iter()
        .map(|(date, d)| DayDto {
            date,
            up: d.up,
            down: d.down,
        })
        .collect()
}

#[tauri::command]
pub fn files(state: St, hash: String) -> Res<Vec<FileDto>> {
    Ok(state
        .engine
        .files(&hash)
        .map_err(err)?
        .into_iter()
        .map(|f| FileDto {
            index: f.index,
            path: f.path,
            length: f.length,
            have_bytes: f.have_bytes,
            included: f.included,
            priority: f.priority.into(),
        })
        .collect())
}

#[tauri::command]
pub fn haves(state: St, hash: String) -> Res<HavesDto> {
    let (bits, pieces) = state.engine.haves(&hash).map_err(err)?;
    Ok(HavesDto { bits, pieces })
}

#[tauri::command]
pub async fn preview(
    state: St<'_>,
    source: SourceDto,
    air_folder: Option<String>,
    kind: KindDto,
) -> Res<PreviewDto> {
    let p = state
        .engine
        .preview_for(
            kind.into(),
            self::source(source),
            air_folder.map(PathBuf::from),
        )
        .await
        .map_err(|e| format!("{e:#}"))?;
    Ok(p.into())
}

#[tauri::command]
pub async fn add(state: St<'_>, req: AddDto) -> Res<String> {
    let req = AddRequest {
        source: source(req.source),
        kind: req.kind.into(),
        folder: PathBuf::from(req.folder),
        only_files: req.only_files,
        start_paused: req.start_paused,
        ratio_limit: req.ratio_limit,
    };
    state
        .engine
        .add_request(req)
        .await
        .map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub async fn set_paused(state: St<'_>, hash: String, paused: bool) -> Res<()> {
    state
        .engine
        .set_paused(&hash, paused)
        .await
        .map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub async fn recheck(state: St<'_>, hash: String) -> Res<()> {
    state
        .engine
        .recheck(&hash)
        .await
        .map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub async fn remove(state: St<'_>, hash: String, delete_files: bool) -> Res<()> {
    state
        .engine
        .remove(&hash, delete_files)
        .await
        .map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub async fn set_files(state: St<'_>, hash: String, files: Vec<usize>) -> Res<()> {
    state
        .engine
        .set_only_files(&hash, files)
        .await
        .map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub async fn move_in_queue(state: St<'_>, hash: String, pos: usize) -> Res<()> {
    state
        .engine
        .move_in_queue(&hash, pos)
        .await
        .map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub async fn set_ratio(state: St<'_>, hash: String, ratio: Option<f32>) -> Res<()> {
    state
        .engine
        .set_ratio_limit(&hash, ratio)
        .await
        .map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub async fn set_speed_mode(state: St<'_>, mode: String) -> Res<()> {
    let mode = match mode.as_str() {
        "quiet" => SpeedMode::Quiet,
        _ => SpeedMode::Full,
    };
    state
        .engine
        .set_speed_mode(mode)
        .await
        .map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub async fn set_max_active(state: St<'_>, n: u32) -> Res<()> {
    state
        .engine
        .set_max_active(n.clamp(1, 10))
        .await
        .map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub async fn set_default_ratio(state: St<'_>, ratio: Option<f32>) -> Res<()> {
    state
        .engine
        .set_default_ratio(ratio)
        .await
        .map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub fn app_settings(state: St) -> AppSettings {
    state.settings.lock().clone()
}

/// Takes the settings as sent; keys the page leaves out keep their values.
#[tauri::command]
pub async fn set_app_settings(
    app: AppHandle,
    state: St<'_>,
    settings: serde_json::Value,
) -> Res<()> {
    crate::automation::apply_settings(&app, state.inner(), settings)
        .map_err(|e| format!("{e:#}"))?;
    crate::sync_api(state.inner().clone())
        .await
        .map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub async fn free_space(path: String) -> Option<u64> {
    tauri::async_runtime::spawn_blocking(move || sys::free_space(&PathBuf::from(path)))
        .await
        .ok()
        .flatten()
}

#[tauri::command]
pub async fn pick_torrent(app: AppHandle) -> Option<String> {
    tauri::async_runtime::spawn_blocking(move || {
        app.dialog()
            .file()
            .set_title("Choose a .torrent file")
            .add_filter("Torrent files", &["torrent"])
            .blocking_pick_file()
            .and_then(|p| p.into_path().ok())
            .map(|p| p.display().to_string())
    })
    .await
    .ok()
    .flatten()
}

#[tauri::command]
pub async fn pick_folder(app: AppHandle, start: Option<String>) -> Option<String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut d = app.dialog().file().set_title("Choose a folder");
        if let Some(dir) = start
            .as_deref()
            .and_then(|s| sys::existing(&PathBuf::from(s)))
        {
            d = d.set_directory(dir);
        }
        d.blocking_pick_folder()
            .and_then(|p| p.into_path().ok())
            .map(|p| p.display().to_string())
    })
    .await
    .ok()
    .flatten()
}

#[tauri::command]
pub async fn reveal(path: String) -> Res<()> {
    tauri::async_runtime::spawn_blocking(move || sys::reveal(&PathBuf::from(path)))
        .await
        .map_err(err)?
        .map_err(err)
}

#[tauri::command]
pub fn cancel_after_done(state: St) {
    state
        .after_gen
        .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    state
        .counting
        .store(false, std::sync::atomic::Ordering::SeqCst);
}

/// The first frame is painted: show the window (without taking focus in a background check)
/// and hand over what came on the command line.
#[tauri::command]
pub fn ui_ready(app: AppHandle, window: WebviewWindow, state: St) {
    if state.offscreen {
        #[cfg(windows)]
        if let Ok(h) = window.hwnd() {
            sys::show_offscreen(h.0);
        }
    } else {
        crate::tray::first_show(&window, &state);
    }
    let items = std::mem::take(&mut *state.pending.lock());
    if !items.is_empty() {
        // give the page a moment to subscribe
        state.rt.spawn(async move {
            tokio::time::sleep(Duration::from_millis(600)).await;
            let _ = app.emit("open", items);
        });
    }
}

// ---- rqbit's features ------------------------------------------------------------------------

#[tauri::command]
pub fn peers(state: St, hash: String) -> Res<Vec<crate::dto2::PeerDetailDto>> {
    Ok(state
        .engine
        .peers(&hash)
        .map_err(|e| format!("{e:#}"))?
        .into_iter()
        .map(Into::into)
        .collect())
}

#[tauri::command]
pub fn session_stats(state: St) -> crate::dto2::SessionStatsDto {
    crate::dto2::stats(&state.engine.session_stats())
}

#[tauri::command]
pub async fn set_limits(
    state: St<'_>,
    upload_kib: Option<u32>,
    download_kib: Option<u32>,
) -> Res<()> {
    state
        .engine
        .set_limits(upload_kib, download_kib)
        .await
        .map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub async fn set_ports(state: St<'_>, air: Option<i64>, intake: Option<i64>) -> Res<()> {
    state.engine.set_ports(air, intake).await.map_err(err)
}

#[tauri::command]
pub fn adapters(state: St<'_>) -> Res<Vec<bolttorrent_core::AdapterRow>> {
    state.engine.adapters().map_err(err)
}

#[tauri::command]
pub async fn set_intake_adapter(state: St<'_>, name: Option<String>) -> Res<()> {
    state.engine.set_intake_adapter(name).await.map_err(err)
}

#[tauri::command]
pub async fn set_network(
    state: St<'_>,
    kind: KindDto,
    dht: bool,
    utp: bool,
    lsd: bool,
    upnp: bool,
) -> Res<()> {
    state
        .engine
        .set_network(kind.into(), dht, utp, lsd, upnp)
        .await
        .map_err(|e| format!("{e:#}"))
}

/// `mode`: "prefer", "require", "allow" or "off". Restarts that tab's session.
#[tauri::command]
pub async fn set_encryption(state: St<'_>, kind: KindDto, mode: String) -> Res<()> {
    let mode = mode.parse().map_err(|e| format!("{e:#}"))?;
    state
        .engine
        .set_encryption(kind.into(), mode)
        .await
        .map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub async fn set_super_seeding(state: St<'_>, hash: String, on: bool) -> Res<()> {
    state
        .engine
        .set_super_seeding(&hash, on)
        .await
        .map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub async fn add_peers(state: St<'_>, hash: String, peers: Vec<String>) -> Res<usize> {
    let mut addrs = Vec::new();
    for p in &peers {
        addrs.push(
            p.trim()
                .parse::<std::net::SocketAddr>()
                .map_err(|_| format!("Invalid address: {p}. Use an address like 1.2.3.4:51413"))?,
        );
    }
    state
        .engine
        .add_peers(&hash, addrs)
        .await
        .map_err(|e| format!("{e:#}"))
}

fn safe_file_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if r#"<>:"/\|?*"#.contains(c) || c.is_control() {
                '_'
            } else {
                c
            }
        })
        .collect();
    let trimmed = cleaned.trim().trim_end_matches('.');
    if trimmed.is_empty() {
        "torrent".to_owned()
    } else {
        trimmed.chars().take(150).collect()
    }
}

async fn ask_save(app: &AppHandle, name: &str) -> Option<PathBuf> {
    let app = app.clone();
    let file = format!(
        "{}.torrent",
        safe_file_name(name.trim_end_matches(".torrent"))
    );
    tauri::async_runtime::spawn_blocking(move || {
        app.dialog()
            .file()
            .set_title("Save .torrent file")
            .set_file_name(&file)
            .add_filter("Torrent files", &["torrent"])
            .blocking_save_file()
            .and_then(|p| p.into_path().ok())
    })
    .await
    .ok()
    .flatten()
}

#[tauri::command]
pub async fn save_torrent(
    app: AppHandle,
    state: St<'_>,
    hash: String,
    name: String,
) -> Res<Option<String>> {
    let from = state
        .engine
        .torrent_file(&hash)
        .map_err(|e| format!("{e:#}"))?;
    let Some(to) = ask_save(&app, &name).await else {
        return Ok(None);
    };
    std::fs::copy(&from, &to).map_err(|e| format!("Could not write {}: {e}", to.display()))?;
    Ok(Some(to.display().to_string()))
}

#[tauri::command]
pub async fn save_cached_torrent(
    app: AppHandle,
    state: St<'_>,
    info_hash: String,
    name: String,
) -> Res<Option<String>> {
    let bytes = state
        .engine
        .cached_torrent(&info_hash)
        .ok_or("The file list for this link is no longer available. Open the link again")?;
    let Some(to) = ask_save(&app, &name).await else {
        return Ok(None);
    };
    std::fs::write(&to, bytes).map_err(|e| format!("Could not write {}: {e}", to.display()))?;
    Ok(Some(to.display().to_string()))
}

#[tauri::command]
pub async fn create_torrent(
    state: St<'_>,
    req: crate::dto2::CreateDto,
) -> Res<crate::dto2::CreatedDto> {
    let req = bolttorrent_core::CreateRequest {
        path: PathBuf::from(req.path),
        name: req.name,
        trackers: req.trackers,
        private: req.private,
        piece_length: req.piece_length,
        comment: req.comment,
        output: PathBuf::from(req.output),
        seed: req.seed,
    };
    state
        .engine
        .create_torrent(req)
        .await
        .map(Into::into)
        .map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub fn create_progress(state: St) -> Option<(u64, u64)> {
    state.engine.create_progress()
}

#[tauri::command]
pub async fn pick_file(app: AppHandle, start: Option<String>) -> Option<String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut d = app.dialog().file().set_title("Choose a file");
        if let Some(dir) = start
            .as_deref()
            .and_then(|s| sys::existing(&PathBuf::from(s)))
        {
            d = d.set_directory(dir);
        }
        d.blocking_pick_file()
            .and_then(|p| p.into_path().ok())
            .map(|p| p.display().to_string())
    })
    .await
    .ok()
    .flatten()
}

#[tauri::command]
pub async fn pick_save_torrent(app: AppHandle, default_name: String) -> Option<String> {
    ask_save(&app, &default_name)
        .await
        .map(|p| p.display().to_string())
}

#[tauri::command]
pub fn stream_url(state: St, hash: String, file_index: usize) -> Res<String> {
    let streams = state.streams.lock();
    let s = streams
        .as_ref()
        .ok_or("Player is still starting. Try again in a second")?;
    Ok(s.stream_url(&hash, file_index))
}

/// Writes a playlist next to the other temporary files and opens it in the default player.
#[tauri::command]
pub async fn open_in_player(state: St<'_>, hash: String, file_index: Option<usize>) -> Res<()> {
    let streams = state
        .streams
        .lock()
        .clone()
        .ok_or("Player is still starting. Try again in a second")?;
    let url = |i: usize| streams.stream_url(&hash, i);
    let body = match file_index {
        Some(i) => format!("#EXTM3U\n{}\n", url(i)),
        None => crate::server::playlist(&state, &hash, url).map_err(|e| format!("{e:#}"))?,
    };
    let file = std::env::temp_dir().join(format!(
        "bolttorrent-{}-{}.m3u8",
        &hash[..8.min(hash.len())],
        file_index.map_or("all".to_owned(), |i| i.to_string())
    ));
    std::fs::write(&file, body).map_err(|e| format!("Could not write playlist: {e}"))?;
    sys::shell_open(&file).map_err(|e| {
        format!("Windows could not find an app for .m3u8 files ({e}). Install a player such as VLC")
    })
}

#[tauri::command]
pub fn logs(state: St) -> Vec<crate::logs::LogLine> {
    state.logging.buffer.all()
}

// ---- per-torrent controls --------------------------------------------------------------------

fn text(s: Option<String>) -> Option<String> {
    s.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty())
}

#[tauri::command]
pub async fn set_torrent_limits(
    state: St<'_>,
    hash: String,
    up_kib: Option<u32>,
    down_kib: Option<u32>,
    peer_limit: Option<u32>,
) -> Res<()> {
    state
        .engine
        .set_torrent_limits(&hash, up_kib, down_kib, peer_limit)
        .await
        .map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub async fn set_file_priority(
    state: St<'_>,
    hash: String,
    indices: Vec<usize>,
    priority: FilePriorityDto,
) -> Res<()> {
    state
        .engine
        .set_file_priority(&hash, indices, priority.into())
        .await
        .map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub fn trackers(state: St, hash: String) -> Res<Vec<TrackerEntryDto>> {
    Ok(state
        .engine
        .trackers(&hash)
        .map_err(|e| format!("{e:#}"))?
        .into_iter()
        .map(Into::into)
        .collect())
}

#[tauri::command]
pub async fn add_trackers(state: St<'_>, hash: String, urls: Vec<String>) -> Res<()> {
    state
        .engine
        .add_trackers(&hash, urls)
        .await
        .map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub async fn remove_tracker(state: St<'_>, hash: String, index: usize) -> Res<()> {
    state
        .engine
        .remove_tracker(&hash, index)
        .await
        .map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub fn reannounce(state: St, hash: String) -> Res<()> {
    state.engine.reannounce(&hash).map_err(|e| format!("{e:#}"))
}

/// Returns when the files are moved; long moves report progress in the log.
#[tauri::command]
pub async fn move_storage(state: St<'_>, hash: String, folder: String) -> Res<()> {
    state
        .engine
        .move_storage(&hash, PathBuf::from(folder.trim()))
        .await
        .map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub async fn set_seed_limits(
    state: St<'_>,
    hash: String,
    ratio: Option<f32>,
    seed_time_mins: Option<u32>,
) -> Res<()> {
    state
        .engine
        .set_seed_limits(&hash, ratio, seed_time_mins)
        .await
        .map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub async fn set_forced(state: St<'_>, hash: String, forced: bool) -> Res<()> {
    state
        .engine
        .set_forced(&hash, forced)
        .await
        .map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub async fn set_torrent_meta(
    state: St<'_>,
    hash: String,
    name: Option<String>,
    category: Option<String>,
    tags: Vec<String>,
) -> Res<()> {
    state
        .engine
        .set_torrent_meta(&hash, name, category, tags)
        .await
        .map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub fn torrent_info(state: St, hash: String) -> Res<TorrentInfoDto> {
    state
        .engine
        .torrent_info(&hash)
        .map(Into::into)
        .map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub fn magnet_link(state: St, hash: String) -> Res<String> {
    state
        .engine
        .magnet_link(&hash)
        .map_err(|e| format!("{e:#}"))
}

#[allow(clippy::too_many_arguments)]
#[tauri::command]
pub async fn set_engine_options(
    state: St<'_>,
    peer_limit_global: Option<u32>,
    peer_limit_default: Option<u32>,
    max_active_seeds: Option<u32>,
    default_seed_time_mins: Option<u32>,
    move_completed_to: Option<String>,
    blocklist: Option<String>,
    intake_proxy: Option<String>,
) -> Res<()> {
    let opts = EngineOptions {
        peer_limit_global,
        peer_limit_default,
        max_active_seeds,
        default_seed_time_mins,
        move_completed_to: text(move_completed_to).map(PathBuf::from),
        blocklist: text(blocklist),
        intake_proxy: text(intake_proxy),
    };
    state
        .engine
        .set_engine_options(opts)
        .await
        .map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub async fn set_categories(state: St<'_>, categories: Vec<CategoryDto>) -> Res<()> {
    state
        .engine
        .set_categories(categories.into_iter().map(Into::into).collect())
        .await
        .map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub async fn ban_peer(state: St<'_>, addr: String) -> Res<()> {
    state
        .engine
        .ban_peer(&addr)
        .await
        .map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub async fn unban_peer(state: St<'_>, ip: String) -> Res<()> {
    state
        .engine
        .unban_peer(&ip)
        .await
        .map_err(|e| format!("{e:#}"))
}
