//! The torrent engine of bolttorrent.
//!
//! * `engine` runs Air through the configured adapter and Intake through its own adapter or system routing.
//! * `preflight` checks a .torrent against a folder without hashing.
//! * `store` remembers what is being seeded.

pub mod adapter;
pub mod adding;
pub mod config;
pub mod engine;
pub mod preflight;
pub mod status;
pub mod store;
mod telemetry;

pub use adapter::{AdapterInfo, AdapterProbe, AdapterRow, SystemProbe};
pub use config::{Config, DnsServer};
pub use engine::{
    AddRequest, CreateRequest, Created, Engine, EngineOptions, FileStream, Preview, PreviewFile,
    Source, validate_proxy,
};
pub use preflight::{Analysis, analyze};
pub use status::{
    AirReach, ConnStat, DhtStats, Event, EventKind, FileRow, History, IntakeLink, Link, PeerDetail,
    PeerRow, Sample, SeedState, SessionStats, Snapshot, TorrentInfo, TorrentRow, TrackerListRow,
    TrackerRow, WindowShare,
};
pub use store::{
    Category, DailyArchive, DayHours, DayPeak, DayTotals, EncryptionMode, EngineSettings,
    FilePriority, Kind, PauseReason, SpeedMode, TrackerEntry, UpDown,
};
pub use adding::{
    AddOptions, AddingSettings, ContentLayout, RemoveMode, StopCondition, TmmChange,
    TorrentFileAfter, WatchFolder,
};
