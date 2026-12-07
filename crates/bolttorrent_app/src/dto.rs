//! What the window receives. Field names match `ui/src/app/api/types.ts`; the engine's own types
//! stay free of serde concerns of the window.

use bolttorrent_core::{
    Event, EventKind, FilePriority, History, Preview, TorrentInfo, TrackerListRow, WindowShare,
};
pub use bolttorrent_services::wire::{CategoryDto, KindDto, SnapshotDto, snapshot};
use serde::{Deserialize, Serialize};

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
    use bolttorrent_core::{Category, Snapshot, TorrentRow};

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
        assert_eq!(
            (t["seeding_secs"].as_u64(), t["forced"].as_bool()),
            (Some(5), Some(true))
        );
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
