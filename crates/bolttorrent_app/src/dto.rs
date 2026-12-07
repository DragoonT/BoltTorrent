//! What the window receives. Field names match `ui/src/app/api/types.ts`; the engine's own types
//! stay free of serde concerns of the window.

use std::collections::HashMap;

use parking_lot::Mutex;
use bolttorrent_core::{
    Event, EventKind, History, IntakeLink, Kind, Link, PauseReason, Preview, SeedState, Snapshot,
    SpeedMode, TorrentRow, WindowShare,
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
    name: String,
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
    intake_dht: bool,
    intake_utp: bool,
    intake_lsd: bool,
    intake_upnp: bool,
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
            intake_dht: s.settings.intake_dht,
            intake_utp: s.settings.intake_utp,
            intake_lsd: s.settings.intake_lsd,
            intake_upnp: s.settings.intake_upnp,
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
    fn source_reads_the_ui_shape() {
        let s: SourceDto = serde_json::from_str(r#"{"magnet":"magnet:?xt=urn:btih:abc"}"#).unwrap();
        assert!(matches!(s, SourceDto::Magnet(m) if m.starts_with("magnet:")));
        let s: SourceDto = serde_json::from_str(r#"{"file":"C:\\a.torrent"}"#).unwrap();
        assert!(matches!(s, SourceDto::File(_)));
    }
}
