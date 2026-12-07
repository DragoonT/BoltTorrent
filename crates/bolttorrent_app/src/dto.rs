//! What the window receives. Field names match `ui/src/app/api/types.ts`; the engine's own types
//! stay free of serde concerns of the window.

use std::collections::HashMap;

use parking_lot::Mutex;
use bolttorrent_core::{
    AirReach, Category, Event, EventKind, FilePriority, History, IntakeLink, Kind, Link,
    PauseReason, Preview, SeedState, Snapshot, SpeedMode, TorrentInfo, TorrentRow, TrackerListRow,
    WindowShare,
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum KindDto {
    Air,
    Intake,
}

impl From<Kind> for KindDto {
    fn from(k: Kind) -> Self {
        match k {
            Kind::Air => KindDto::Air,
            Kind::Intake => KindDto::Intake,
        }
    }
}

impl From<KindDto> for Kind {
    fn from(k: KindDto) -> Self {
        match k {
            KindDto::Air => Kind::Air,
            KindDto::Intake => Kind::Intake,
        }
    }
}

#[derive(Serialize, Clone)]
pub struct TrackerDto {
    host: String,
    seeders: Option<u32>,
    leechers: Option<u32>,
    last_ok_secs: Option<u64>,
    next_announce_secs: Option<u64>,
    error: Option<String>,
    contacted: bool,
}

#[derive(Serialize, Clone)]
pub struct PeerDto {
    progress: Option<f32>,
    up_bps: u64,
}

#[derive(Serialize, Clone)]
pub struct TorrentDto {
    info_hash: String,
    /// `display_name` if set, else `original_name`.
    name: String,
    original_name: String,
    display_name: Option<String>,
    up_limit_kib: Option<u32>,
    down_limit_kib: Option<u32>,
    peer_limit: Option<u32>,
    seed_time_limit_mins: Option<u32>,
    seeding_secs: u64,
    forced: bool,
    category: Option<String>,
    tags: Vec<String>,
    kind: KindDto,
    state: &'static str,
    check_fraction: Option<f32>,
    total_bytes: u64,
    selected_bytes: u64,
    progress_bytes: u64,
    uploaded_bytes: u64,
    downloaded_bytes: u64,
    up_bps: u64,
    down_bps: u64,
    eta_secs: Option<u64>,
    seeders: Option<u32>,
    leechers: Option<u32>,
    peers_connected: u32,
    peers: Vec<PeerDto>,
    folder: String,
    error: Option<String>,
    trackers: Vec<TrackerDto>,
    added_unix: u64,
    finished: bool,
    finished_unix: Option<u64>,
    queue_pos: Option<u32>,
    ratio_limit: Option<f32>,
    pause_reason: Option<&'static str>,
    first_copy_unix: Option<u64>,
    content: &'static str,
    super_seeding: bool,
    /// How many web seeds the .torrent file lists.
    web_seeds: u32,
}

#[derive(Serialize, Clone)]
#[serde(tag = "state", rename_all = "lowercase")]
pub enum LinkDto {
    Starting {
        reason: String,
    },
    Waiting {
        reason: String,
    },
    Up {
        adapter: String,
        address: String,
        listen_port: Option<u16>,
    },
}

#[derive(Serialize, Clone)]
pub struct SettingsDto {
    max_active_downloads: u32,
    default_ratio_limit: Option<f32>,
    speed_mode: &'static str,
    quiet_upload_bps: u64,
    upload_limit_kib: Option<u32>,
    download_limit_kib: Option<u32>,
    dht: bool,
    utp: bool,
    air_port: Option<u16>,
    intake_port: Option<u16>,
    intake_adapter: Option<String>,
    intake_dht: bool,
    intake_utp: bool,
    intake_lsd: bool,
    intake_upnp: bool,
    peer_limit_global: Option<u32>,
    peer_limit_default: Option<u32>,
    max_active_seeds: Option<u32>,
    default_seed_time_mins: Option<u32>,
    move_completed_to: Option<String>,
    categories: Vec<CategoryDto>,
    blocklist: Option<String>,
    /// IP ranges of the loaded blocklist.
    blocklist_count: usize,
    banned: Vec<String>,
    intake_proxy: Option<String>,
    /// "prefer", "require", "allow" or "off".
    air_encryption: &'static str,
    intake_encryption: &'static str,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct CategoryDto {
    pub name: String,
    pub folder: Option<String>,
}

impl From<&Category> for CategoryDto {
    fn from(c: &Category) -> Self {
        Self {
            name: c.name.clone(),
            folder: c.folder.as_ref().map(|f| f.display().to_string()),
        }
    }
}

impl From<CategoryDto> for Category {
    fn from(c: CategoryDto) -> Self {
        Self {
            name: c.name,
            folder: c
                .folder
                .filter(|f| !f.trim().is_empty())
                .map(std::path::PathBuf::from),
        }
    }
}

#[derive(Serialize, Clone, Copy)]
pub struct SampleDto {
    at_unix: u64,
    up: u64,
    down: u64,
    disk: u64,
}

#[derive(Serialize, Clone)]
pub struct SnapshotDto {
    link: LinkDto,
    intake_link: IntakeLink,
    air_reach: AirReach,
    torrents: Vec<TorrentDto>,
    up_bps: u64,
    down_bps: u64,
    notice: Option<String>,
    settings: SettingsDto,
    sample: Option<SampleDto>,
    events_rev: u64,
}

fn state_name(s: &SeedState) -> (&'static str, Option<f32>) {
    match s {
        SeedState::WaitingAdapter => ("waiting_adapter", None),
        SeedState::WaitingNetwork => ("waiting_network", None),
        SeedState::Checking { fraction } => ("checking", Some(*fraction)),
        SeedState::Seeding => ("seeding", None),
        SeedState::Downloading => ("downloading", None),
        SeedState::Queued => ("queued", None),
        SeedState::Paused => ("paused", None),
        SeedState::Done => ("done", None),
        SeedState::Error => ("error", None),
    }
}

fn pause_name(p: PauseReason) -> &'static str {
    match p {
        PauseReason::Manual => "manual",
        PauseReason::Queue => "queue",
        PauseReason::Ratio => "ratio",
    }
}

/// What the biggest file of a torrent is, by its extension; for the library tiles.
pub fn content_of(files: &[(Vec<String>, u64)]) -> &'static str {
    let Some((path, _)) = files.iter().max_by_key(|(_, len)| *len) else {
        return "other";
    };
    let ext = path
        .last()
        .and_then(|n| n.rsplit_once('.'))
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "mkv" | "mp4" | "avi" | "mov" | "m4v" | "webm" | "ts" | "m2ts" | "wmv" | "mpg" => "video",
        "flac" | "mp3" | "m4a" | "ogg" | "opus" | "wav" | "ape" | "aac" | "wv" | "dsf" => "audio",
        "jpg" | "jpeg" | "png" | "cr2" | "cr3" | "nef" | "arw" | "dng" | "raw" | "tif" | "tiff"
        | "heic" | "webp" => "image",
        "zip" | "rar" | "7z" | "tar" | "gz" | "xz" | "bz2" | "zst" => "archive",
        "iso" | "img" | "vhd" | "vhdx" | "dmg" | "bin" | "mdf" => "disk",
        "pdf" | "epub" | "fb2" | "djvu" | "mobi" | "azw3" | "cbz" | "cbr" => "book",
        "exe" | "msi" | "apk" | "appimage" | "deb" | "rpm" | "pck" => "app",
        _ => "other",
    }
}

/// Content hints are computed once per torrent from its file list.
#[derive(Default)]
pub struct ContentCache(Mutex<HashMap<String, &'static str>>);

impl ContentCache {
    pub fn get_or(
        &self,
        hash: &str,
        compute: impl FnOnce() -> Option<&'static str>,
    ) -> &'static str {
        if let Some(c) = self.0.lock().get(hash) {
            return c;
        }
        match compute() {
            Some(c) => {
                self.0.lock().insert(hash.to_owned(), c);
                c
            }
            None => "other",
        }
    }
}

pub fn torrent(t: &TorrentRow, content: &'static str) -> TorrentDto {
    let (state, check_fraction) = state_name(&t.state);
    TorrentDto {
        info_hash: t.info_hash.clone(),
        name: t.name.clone(),
        original_name: t.original_name.clone(),
        display_name: t.display_name.clone(),
        up_limit_kib: t.up_limit_kib,
        down_limit_kib: t.down_limit_kib,
        peer_limit: t.peer_limit,
        seed_time_limit_mins: t.seed_time_limit_mins,
        seeding_secs: t.seeding_secs,
        forced: t.forced,
        category: t.category.clone(),
        tags: t.tags.clone(),
        kind: t.kind.into(),
        state,
        check_fraction,
        total_bytes: t.total_bytes,
        selected_bytes: t.selected_bytes,
        progress_bytes: t.progress_bytes,
        uploaded_bytes: t.uploaded_bytes,
        downloaded_bytes: t.downloaded_bytes,
        up_bps: t.up_speed_bps,
        down_bps: t.down_speed_bps,
        eta_secs: t.eta_secs,
        seeders: t.seeders,
        leechers: t.leechers,
        peers_connected: t.peers_connected,
        peers: t
            .peers
            .iter()
            .map(|p| PeerDto {
                progress: p.progress,
                up_bps: p.up_bps,
            })
            .collect(),
        folder: t.folder.display().to_string(),
        error: t.error.clone(),
        trackers: t
            .trackers
            .iter()
            .map(|x| TrackerDto {
                host: x.host.clone(),
                seeders: x.seeders,
                leechers: x.leechers,
                last_ok_secs: x.last_ok_secs,
                next_announce_secs: x.next_announce_secs,
                error: x.error.clone(),
                contacted: x.contacted,
            })
            .collect(),
        added_unix: t.added_unix,
        finished: t.finished,
        finished_unix: t.finished_unix,
        queue_pos: t.queue_pos,
        ratio_limit: t.ratio_limit,
        pause_reason: t.pause_reason.map(pause_name),
        first_copy_unix: t.first_copy_unix,
        content,
        super_seeding: t.super_seeding,
        web_seeds: t.web_seeds,
    }
}

pub fn snapshot(
    s: &Snapshot,
    quiet_upload_bps: u64,
    network: (bool, bool),
    content: impl Fn(&TorrentRow) -> &'static str,
) -> SnapshotDto {
    let link = match &s.link {
        Link::Starting { reason } => LinkDto::Starting {
            reason: reason.clone(),
        },
        Link::Waiting { reason } => LinkDto::Waiting {
            reason: reason.clone(),
        },
        Link::Up { adapter, listen } => LinkDto::Up {
            adapter: adapter.name.clone(),
            address: adapter.addresses(),
            listen_port: listen.map(|a| a.port()),
        },
    };
    SnapshotDto {
        link,
        intake_link: s.intake_link.clone(),
        air_reach: s.air_reach,
        torrents: s.torrents.iter().map(|t| torrent(t, content(t))).collect(),
        up_bps: s.total_up_speed_bps,
        down_bps: s.total_down_speed_bps,
        notice: s.notice.clone(),
        settings: SettingsDto {
            max_active_downloads: s.settings.max_active_downloads,
            default_ratio_limit: s.settings.default_ratio_limit,
            speed_mode: match s.settings.speed_mode {
                SpeedMode::Full => "full",
                SpeedMode::Quiet => "quiet",
            },
            quiet_upload_bps,
            upload_limit_kib: s.settings.upload_limit_kib,
            download_limit_kib: s.settings.download_limit_kib,
            dht: network.0,
            utp: network.1,
            air_port: s.settings.air_port,
            intake_port: s.settings.intake_port,
            intake_adapter: s.settings.intake_adapter.clone(),
            intake_dht: s.settings.intake_dht,
            intake_utp: s.settings.intake_utp,
            intake_lsd: s.settings.intake_lsd,
            intake_upnp: s.settings.intake_upnp,
            peer_limit_global: s.settings.peer_limit_global,
            peer_limit_default: s.settings.peer_limit_default,
            max_active_seeds: s.settings.max_active_seeds,
            default_seed_time_mins: s.settings.default_seed_time_mins,
            move_completed_to: s
                .settings
                .move_completed_to
                .as_ref()
                .map(|p| p.display().to_string()),
            categories: s.settings.categories.iter().map(Into::into).collect(),
            blocklist: s.settings.blocklist.clone(),
            blocklist_count: s.blocklist_count,
            banned: s.settings.banned.clone(),
            intake_proxy: s.settings.intake_proxy.clone(),
            air_encryption: s.settings.air_encryption.as_str(),
            intake_encryption: s.settings.intake_encryption.as_str(),
        },
        sample: s.sample.as_ref().map(|x| SampleDto {
            at_unix: x.at_unix,
            up: x.up,
            down: x.down,
            disk: x.disk,
        }),
        events_rev: s.events_rev,
    }
}

#[derive(Serialize)]
pub struct HistoryDto {
    end_unix: u64,
    up: Vec<u64>,
    down: Vec<u64>,
    disk: Vec<u64>,
}

impl From<History> for HistoryDto {
    fn from(h: History) -> Self {
        Self {
            end_unix: h.end_unix,
            up: h.up,
            down: h.down,
            disk: h.disk,
        }
    }
}

#[derive(Serialize)]
pub struct WindowShareDto {
    info_hash: String,
    name: String,
    up: u64,
    down: u64,
    peers_max: u32,
}

impl From<WindowShare> for WindowShareDto {
    fn from(w: WindowShare) -> Self {
        Self {
            info_hash: w.info_hash,
            name: w.name,
            up: w.up,
            down: w.down,
            peers_max: w.peers_max,
        }
    }
}

#[derive(Serialize)]
pub struct EventDto {
    at_unix: u64,
    kind: &'static str,
    scope: Option<KindDto>,
    info_hash: Option<String>,
    name: Option<String>,
    text: String,
}

impl From<Event> for EventDto {
    fn from(e: Event) -> Self {
        Self {
            at_unix: e.at_unix,
            kind: match e.kind {
                EventKind::AdapterLost => "adapter_lost",
                EventKind::AdapterBack => "adapter_back",
                EventKind::PortFallback => "port_fallback",
                EventKind::SessionError => "session_error",
                EventKind::TrackerError => "tracker_error",
                EventKind::CheckDone => "check_done",
                EventKind::DownloadDone => "download_done",
                EventKind::FirstCopy => "first_copy",
                EventKind::RatioReached => "ratio_reached",
                EventKind::Added => "added",
                EventKind::Removed => "removed",
                EventKind::TorrentError => "torrent_error",
            },
            scope: e.scope.map(KindDto::from),
            info_hash: e.info_hash,
            name: e.name,
            text: e.text,
        }
    }
}

#[derive(Serialize)]
pub struct DayDto {
    pub date: String,
    pub up: u64,
    pub down: u64,
}

#[derive(Serialize)]
pub struct FileDto {
    pub index: usize,
    pub path: Vec<String>,
    pub length: u64,
    pub have_bytes: u64,
    pub included: bool,
    /// "skip", "normal" or "high".
    pub priority: FilePriorityDto,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum FilePriorityDto {
    Skip,
    Normal,
    High,
}

impl From<FilePriority> for FilePriorityDto {
    fn from(p: FilePriority) -> Self {
        match p {
            FilePriority::Skip => Self::Skip,
            FilePriority::Normal => Self::Normal,
            FilePriority::High => Self::High,
        }
    }
}

impl From<FilePriorityDto> for FilePriority {
    fn from(p: FilePriorityDto) -> Self {
        match p {
            FilePriorityDto::Skip => Self::Skip,
            FilePriorityDto::Normal => Self::Normal,
            FilePriorityDto::High => Self::High,
        }
    }
}

#[derive(Serialize)]
pub struct TrackerEntryDto {
    index: usize,
    /// The URL with its personal key masked.
    url: String,
    tier: u32,
}

impl From<TrackerListRow> for TrackerEntryDto {
    fn from(t: TrackerListRow) -> Self {
        Self {
            index: t.index,
            url: t.url,
            tier: t.tier,
        }
    }
}

#[derive(Serialize)]
pub struct TorrentInfoDto {
    comment: Option<String>,
    created_by: Option<String>,
    creation_unix: Option<u64>,
    piece_length: u32,
    pieces: u32,
    private: bool,
}

impl From<TorrentInfo> for TorrentInfoDto {
    fn from(i: TorrentInfo) -> Self {
        Self {
            comment: i.comment,
            created_by: i.created_by,
            creation_unix: i.creation_unix,
            piece_length: i.piece_length,
            pieces: i.pieces,
            private: i.private,
        }
    }
}

#[derive(Serialize)]
pub struct HavesDto {
    pub bits: Vec<u8>,
    pub pieces: u32,
}

#[derive(Serialize)]
pub struct AirCheckDto {
    folder: String,
    files_total: usize,
    files_found: usize,
    missing: Vec<String>,
    wrong_size: Vec<String>,
}

#[derive(Serialize)]
pub struct PreviewFileDto {
    index: usize,
    path: Vec<String>,
    length: u64,
}

#[derive(Serialize)]
pub struct PreviewDto {
    info_hash: String,
    name: String,
    total_bytes: u64,
    private: bool,
    tracker_hosts: Vec<String>,
    files: Vec<PreviewFileDto>,
    already: Option<KindDto>,
    air: Option<AirCheckDto>,
}

impl From<Preview> for PreviewDto {
    fn from(p: Preview) -> Self {
        Self {
            info_hash: p.info_hash,
            name: p.name,
            total_bytes: p.total_bytes,
            private: p.private,
            tracker_hosts: p.tracker_hosts,
            files: p
                .files
                .into_iter()
                .map(|f| PreviewFileDto {
                    index: f.index,
                    path: f.path,
                    length: f.length,
                })
                .collect(),
            already: p.already.map(Into::into),
            air: p.air.map(|a| AirCheckDto {
                folder: a.folder.display().to_string(),
                files_total: a.files_total,
                files_found: a.files_found,
                missing: a.missing,
                wrong_size: a.wrong_size,
            }),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SourceDto {
    File(String),
    Magnet(String),
}

#[derive(Deserialize)]
pub struct AddDto {
    pub source: SourceDto,
    pub kind: KindDto,
    pub folder: String,
    pub only_files: Option<Vec<usize>>,
    pub start_paused: bool,
    pub ratio_limit: Option<f32>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn content_follows_the_biggest_file() {
        let f = |n: &str, l: u64| (vec!["dir".to_owned(), n.to_owned()], l);
        assert_eq!(content_of(&[f("a.nfo", 10), f("movie.MKV", 1000)]), "video");
        assert_eq!(content_of(&[f("disk.iso", 10)]), "disk");
        assert_eq!(content_of(&[f("readme", 10)]), "other");
        assert_eq!(content_of(&[]), "other");
    }

    #[test]
    fn per_torrent_controls_have_the_window_names() {
        let mut snap = Snapshot::empty("");
        snap.settings.categories.push(Category {
            name: "Films".into(),
            folder: Some("D:\\Films".into()),
        });
        snap.settings.banned.push("10.0.0.1".into());
        snap.settings.max_active_seeds = Some(2);
        snap.blocklist_count = 7;
        snap.torrents.push(TorrentRow {
            name: "Shown".into(),
            original_name: "Original".into(),
            display_name: Some("Shown".into()),
            up_limit_kib: Some(64),
            seeding_secs: 5,
            forced: true,
            tags: vec!["x".into()],
            super_seeding: true,
            web_seeds: 2,
            ..Default::default()
        });
        snap.settings.intake_encryption = bolttorrent_core::EncryptionMode::Require;
        let json = serde_json::to_value(snapshot(&snap, 0, (false, false), |_| "other")).unwrap();
        let t = &json["torrents"][0];
        assert_eq!(t["name"], "Shown");
        assert_eq!(t["original_name"], "Original");
        assert_eq!(t["display_name"], "Shown");
        assert_eq!(t["up_limit_kib"], 64);
        assert!(t["down_limit_kib"].is_null() && t["peer_limit"].is_null());
        assert!(t["seed_time_limit_mins"].is_null() && t["category"].is_null());
        assert_eq!((t["seeding_secs"].as_u64(), t["forced"].as_bool()), (Some(5), Some(true)));
        assert_eq!(t["tags"][0], "x");
        assert_eq!(
            (t["super_seeding"].as_bool(), t["web_seeds"].as_u64()),
            (Some(true), Some(2))
        );
        let s = &json["settings"];
        assert_eq!(s["air_encryption"], "prefer");
        assert_eq!(s["intake_encryption"], "require");
        assert_eq!(s["blocklist_count"], 7);
        assert_eq!(s["max_active_seeds"], 2);
        assert_eq!(s["categories"][0]["name"], "Films");
        assert_eq!(s["categories"][0]["folder"], "D:\\Films");
        assert_eq!(s["banned"][0], "10.0.0.1");
        for key in [
            "peer_limit_global",
            "peer_limit_default",
            "default_seed_time_mins",
            "move_completed_to",
            "blocklist",
            "intake_proxy",
        ] {
            assert!(s[key].is_null(), "{key}");
        }
        let p: FilePriorityDto = serde_json::from_str("\"high\"").unwrap();
        assert_eq!(FilePriority::from(p), FilePriority::High);
        let c: CategoryDto = serde_json::from_str(r#"{"name":"A","folder":" "}"#).unwrap();
        assert_eq!(Category::from(c).folder, None);
    }

    #[test]
    fn source_reads_the_ui_shape() {
        let s: SourceDto = serde_json::from_str(r#"{"magnet":"magnet:?xt=urn:btih:abc"}"#).unwrap();
        assert!(matches!(s, SourceDto::Magnet(m) if m.starts_with("magnet:")));
        let s: SourceDto = serde_json::from_str(r#"{"file":"C:\\a.torrent"}"#).unwrap();
        assert!(matches!(s, SourceDto::File(_)));
    }
}
