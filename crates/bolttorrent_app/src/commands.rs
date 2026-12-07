//! Tauri commands and their wire conversions.

use std::{path::PathBuf, time::Duration};

use bolttorrent_core::{AddRequest, EngineOptions, Snapshot, Source, SpeedMode};
use bolttorrent_services::{
    AppSettings, Assoc, Found, Indexer, LogLine, RssFeed, RssItem, Rule, Services,
};
use tauri::{AppHandle, State, WebviewWindow};
use tauri_plugin_dialog::DialogExt;

use crate::{
    WindowState,
    dto::{
        self, AddDto, CategoryDto, DayDto, EventDto, FileDto, FilePriorityDto, HavesDto,
        HistoryDto, KindDto, PreviewDto, SnapshotDto, SourceDto, TorrentInfoDto, TrackerEntryDto,
        WindowShareDto,
    },
};

type Res<T> = Result<T, String>;
type St<'a> = State<'a, Services>;

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

fn full(e: anyhow::Error) -> String {
    format!("{e:#}")
}

fn source(s: SourceDto) -> Source {
    match s {
        SourceDto::File(f) => Source::File(PathBuf::from(f)),
        SourceDto::Magnet(m) => Source::Magnet(m),
    }
}

pub fn snapshot_dto(services: &Services, snapshot: &Snapshot) -> SnapshotDto {
    dto::snapshot(
        snapshot,
        services.quiet_upload_bps(),
        services.network(),
        |t| services.content_hint(t),
    )
}

#[tauri::command]
pub fn snapshot(state: St) -> SnapshotDto {
    snapshot_dto(&state, &state.snapshot())
}

#[tauri::command]
pub fn history(state: St) -> HistoryDto {
    state.history().into()
}

#[tauri::command]
pub fn window_shares(state: St, from_unix: u64, to_unix: u64) -> Vec<WindowShareDto> {
    state
        .window_shares(from_unix, to_unix)
        .into_iter()
        .map(Into::into)
        .collect()
}

#[tauri::command]
pub fn events(state: St) -> Vec<EventDto> {
    state.events().into_iter().map(Into::into).collect()
}

#[tauri::command]
pub fn daily(state: St) -> Vec<DayDto> {
    state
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
    let (bits, pieces) = state.haves(&hash).map_err(err)?;
    Ok(HavesDto { bits, pieces })
}

#[tauri::command]
pub async fn preview(
    state: St<'_>,
    source: SourceDto,
    air_folder: Option<String>,
    kind: KindDto,
) -> Res<PreviewDto> {
    state
        .preview(
            self::source(source),
            air_folder.map(PathBuf::from),
            kind.into(),
        )
        .await
        .map(Into::into)
        .map_err(full)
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
    state.add(req).await.map_err(full)
}

#[tauri::command]
pub async fn set_paused(state: St<'_>, hash: String, paused: bool) -> Res<()> {
    state.set_paused(&hash, paused).await.map_err(full)
}

#[tauri::command]
pub async fn recheck(state: St<'_>, hash: String) -> Res<()> {
    state.recheck(&hash).await.map_err(full)
}

#[tauri::command]
pub async fn remove(state: St<'_>, hash: String, delete_files: bool) -> Res<()> {
    state.remove(&hash, delete_files).await.map_err(full)
}

#[tauri::command]
pub async fn set_files(state: St<'_>, hash: String, files: Vec<usize>) -> Res<()> {
    state.set_files(&hash, files).await.map_err(full)
}

#[tauri::command]
pub async fn move_in_queue(state: St<'_>, hash: String, pos: usize) -> Res<()> {
    state.move_in_queue(&hash, pos).await.map_err(full)
}

#[tauri::command]
pub async fn set_ratio(state: St<'_>, hash: String, ratio: Option<f32>) -> Res<()> {
    state.set_ratio(&hash, ratio).await.map_err(full)
}

#[tauri::command]
pub async fn set_speed_mode(state: St<'_>, mode: String) -> Res<()> {
    let mode = if mode == "quiet" {
        SpeedMode::Quiet
    } else {
        SpeedMode::Full
    };
    state.set_speed_mode(mode).await.map_err(full)
}

#[tauri::command]
pub async fn set_max_active(state: St<'_>, n: u32) -> Res<()> {
    state.set_max_active(n).await.map_err(full)
}

#[tauri::command]
pub async fn set_default_ratio(state: St<'_>, ratio: Option<f32>) -> Res<()> {
    state.set_default_ratio(ratio).await.map_err(full)
}

#[tauri::command]
pub fn app_settings(state: St) -> AppSettings {
    state.app_settings()
}

#[tauri::command]
pub async fn set_app_settings(state: St<'_>, settings: serde_json::Value) -> Res<()> {
    state
        .edit_app_settings(|cur| bolttorrent_services::merge_settings(cur, settings))
        .await
        .map_err(full)
}

#[tauri::command]
pub async fn free_space(state: St<'_>, path: String) -> Res<Option<u64>> {
    Ok(state.free_space(PathBuf::from(path)).await)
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
            .and_then(|s| bolttorrent_services::sys::existing(&PathBuf::from(s)))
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
pub async fn reveal(state: St<'_>, path: String) -> Res<()> {
    state.reveal(PathBuf::from(path)).await.map_err(err)
}

#[tauri::command]
pub fn cancel_after_done(state: St) {
    state.cancel_after_done();
}

/// Shows the first frame and hands off the original launch's files and links.

#[tauri::command]
pub fn ui_ready(window: WebviewWindow, state: St, shell: State<'_, WindowState>) {
    if shell.offscreen {
        #[cfg(windows)]
        if let Ok(h) = window.hwnd() {
            crate::sys::show_offscreen(h.0);
        }
    } else {
        crate::tray::first_show(&window, &state, &shell);
    }
    let items = std::mem::take(&mut *shell.pending.lock());
    if !items.is_empty() {
        let services = state.inner().clone();
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(Duration::from_millis(600)).await;
            services.open_items(items);
        });
    }
}

#[tauri::command]
pub fn peers(state: St, hash: String) -> Res<Vec<crate::dto2::PeerDetailDto>> {
    Ok(state
        .peers(&hash)
        .map_err(full)?
        .into_iter()
        .map(Into::into)
        .collect())
}

#[tauri::command]
pub fn session_stats(state: St) -> crate::dto2::SessionStatsDto {
    crate::dto2::stats(&state.session_stats())
}

#[tauri::command]
pub async fn set_limits(
    state: St<'_>,
    upload_kib: Option<u32>,
    download_kib: Option<u32>,
) -> Res<()> {
    state
        .set_limits(upload_kib, download_kib)
        .await
        .map_err(full)
}

#[tauri::command]
pub async fn set_ports(state: St<'_>, air: Option<i64>, intake: Option<i64>) -> Res<()> {
    state.set_ports(air, intake).await.map_err(err)
}

#[tauri::command]
pub fn adapters(state: St) -> Res<Vec<bolttorrent_core::AdapterRow>> {
    state.adapters().map_err(err)
}

#[tauri::command]
pub async fn set_intake_adapter(state: St<'_>, name: Option<String>) -> Res<()> {
    state.set_intake_adapter(name).await.map_err(err)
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
        .set_network(kind.into(), dht, utp, lsd, upnp)
        .await
        .map_err(full)
}

#[tauri::command]
pub async fn set_encryption(state: St<'_>, kind: KindDto, mode: String) -> Res<()> {
    let mode = mode.parse().map_err(|e| format!("{e:#}"))?;
    state.set_encryption(kind.into(), mode).await.map_err(full)
}

#[tauri::command]
pub async fn set_super_seeding(state: St<'_>, hash: String, on: bool) -> Res<()> {
    state.set_super_seeding(&hash, on).await.map_err(full)
}

#[tauri::command]
pub async fn add_peers(state: St<'_>, hash: String, peers: Vec<String>) -> Res<usize> {
    state.add_peers(&hash, peers).await.map_err(full)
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
    let torrent = state.save_torrent(&hash).map_err(full)?;
    let Some(to) = ask_save(&app, &name).await else {
        return Ok(None);
    };
    torrent.write_to(&to).map_err(full)?;
    Ok(Some(to.display().to_string()))
}

#[tauri::command]
pub async fn save_cached_torrent(
    app: AppHandle,
    state: St<'_>,
    info_hash: String,
    name: String,
) -> Res<Option<String>> {
    let torrent = state.save_cached_torrent(&info_hash).map_err(full)?;
    let Some(to) = ask_save(&app, &name).await else {
        return Ok(None);
    };
    torrent.write_to(&to).map_err(full)?;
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
        .create_torrent(req)
        .await
        .map(Into::into)
        .map_err(full)
}

#[tauri::command]
pub fn create_progress(state: St) -> Option<(u64, u64)> {
    state.create_progress()
}

#[tauri::command]
pub async fn pick_file(app: AppHandle, start: Option<String>) -> Option<String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut d = app.dialog().file().set_title("Choose a file");
        if let Some(dir) = start
            .as_deref()
            .and_then(|s| bolttorrent_services::sys::existing(&PathBuf::from(s)))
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
    state.stream_url(&hash, file_index).map_err(full)
}

#[tauri::command]
pub async fn open_in_player(state: St<'_>, hash: String, file_index: Option<usize>) -> Res<()> {
    state.open_in_player(&hash, file_index).await.map_err(full)
}

#[tauri::command]
pub fn logs(state: St) -> Vec<LogLine> {
    state.logs()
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
        .set_torrent_limits(&hash, up_kib, down_kib, peer_limit)
        .await
        .map_err(full)
}

#[tauri::command]
pub async fn set_file_priority(
    state: St<'_>,
    hash: String,
    indices: Vec<usize>,
    priority: FilePriorityDto,
) -> Res<()> {
    state
        .set_file_priority(&hash, indices, priority.into())
        .await
        .map_err(full)
}

#[tauri::command]
pub fn trackers(state: St, hash: String) -> Res<Vec<TrackerEntryDto>> {
    Ok(state
        .trackers(&hash)
        .map_err(full)?
        .into_iter()
        .map(Into::into)
        .collect())
}

#[tauri::command]
pub async fn add_trackers(state: St<'_>, hash: String, urls: Vec<String>) -> Res<()> {
    state.add_trackers(&hash, urls).await.map_err(full)
}

#[tauri::command]
pub async fn remove_tracker(state: St<'_>, hash: String, index: usize) -> Res<()> {
    state.remove_tracker(&hash, index).await.map_err(full)
}

#[tauri::command]
pub fn reannounce(state: St, hash: String) -> Res<()> {
    state.reannounce(&hash).map_err(full)
}

#[tauri::command]
pub async fn move_storage(state: St<'_>, hash: String, folder: String) -> Res<()> {
    state
        .move_storage(&hash, PathBuf::from(folder.trim()))
        .await
        .map_err(full)
}

#[tauri::command]
pub async fn set_seed_limits(
    state: St<'_>,
    hash: String,
    ratio: Option<f32>,
    seed_time_mins: Option<u32>,
) -> Res<()> {
    state
        .set_seed_limits(&hash, ratio, seed_time_mins)
        .await
        .map_err(full)
}

#[tauri::command]
pub async fn set_forced(state: St<'_>, hash: String, forced: bool) -> Res<()> {
    state.set_forced(&hash, forced).await.map_err(full)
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
        .set_torrent_meta(&hash, name, category, tags)
        .await
        .map_err(full)
}

#[tauri::command]
pub fn torrent_info(state: St, hash: String) -> Res<TorrentInfoDto> {
    state.torrent_info(&hash).map(Into::into).map_err(full)
}

#[tauri::command]
pub fn magnet_link(state: St, hash: String) -> Res<String> {
    state.magnet_link(&hash).map_err(full)
}

fn text(s: Option<String>) -> Option<String> {
    s.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty())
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
    state.set_engine_options(opts).await.map_err(full)
}

#[tauri::command]
pub async fn set_categories(state: St<'_>, categories: Vec<CategoryDto>) -> Res<()> {
    state
        .set_categories(categories.into_iter().map(Into::into).collect())
        .await
        .map_err(full)
}

#[tauri::command]
pub async fn ban_peer(state: St<'_>, addr: String) -> Res<()> {
    state.ban_peer(&addr).await.map_err(full)
}

#[tauri::command]
pub async fn unban_peer(state: St<'_>, ip: String) -> Res<()> {
    state.unban_peer(&ip).await.map_err(full)
}

#[tauri::command]
pub fn rss_feeds(state: St) -> Vec<RssFeed> {
    state.rss_feeds()
}

#[tauri::command]
pub fn rss_add_feed(state: St, url: String, name: Option<String>) -> Res<String> {
    state.rss_add_feed(&url, name).map_err(full)
}

#[tauri::command]
pub fn rss_remove_feed(state: St, id: String) -> Res<()> {
    state.rss_remove_feed(&id).map_err(full)
}

#[tauri::command]
pub fn rss_set_feed(state: St, id: String, name: Option<String>, enabled: bool) -> Res<()> {
    state.rss_set_feed(&id, name, enabled).map_err(full)
}

#[tauri::command]
pub async fn rss_refresh(state: St<'_>, id: Option<String>) -> Res<()> {
    state.rss_refresh(id).await.map_err(full)
}

#[tauri::command]
pub fn rss_items(state: St, feed_id: Option<String>) -> Vec<RssItem> {
    state.rss_items(feed_id.as_deref())
}

#[tauri::command]
pub fn rss_rules(state: St) -> Vec<Rule> {
    state.rss_rules()
}

#[tauri::command]
pub fn rss_set_rules(state: St, rules: Vec<Rule>) -> Res<Vec<Rule>> {
    state.rss_set_rules(rules).map_err(full)
}

#[tauri::command]
pub fn rss_test_rule(state: St, rule: Rule) -> Res<Vec<String>> {
    state.rss_test_rule(&rule).map_err(full)
}

#[tauri::command]
pub fn indexers(state: St) -> Vec<Indexer> {
    state.indexers()
}

#[tauri::command]
pub fn set_indexers(state: St, indexers: Vec<Indexer>) -> Res<()> {
    state.set_indexers(indexers).map_err(full)
}

#[tauri::command]
pub async fn search(state: St<'_>, query: String, category: Option<String>) -> Res<Found> {
    state
        .search(&query, category.as_deref())
        .await
        .map_err(full)
}

#[tauri::command]
pub fn associations(state: St) -> Res<Assoc> {
    state.associations().map_err(full)
}

#[tauri::command]
pub fn set_associations(state: St, torrent: bool, magnet: bool) -> Res<Assoc> {
    state.set_associations(torrent, magnet).map_err(full)
}

#[tauri::command]
pub async fn pause_all(state: St<'_>) -> Res<()> {
    state.pause_all().await;
    Ok(())
}

#[tauri::command]
pub async fn resume_all(state: St<'_>) -> Res<()> {
    state.resume_all().await;
    Ok(())
}
