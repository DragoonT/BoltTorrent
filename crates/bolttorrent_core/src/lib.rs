//! The torrent engine of bolttorrent.
//!
//! * `engine` keeps one librqbit session alive while the configured network adapter is up and
//!   tears it down the moment the adapter disappears or changes (the kill switch).
//! * `preflight` checks a .torrent against a folder without hashing.
//! * `store` remembers what is being seeded.

pub mod adapter;
pub mod config;
pub mod engine;
pub mod preflight;
pub mod status;
pub mod store;
mod telemetry;

pub use adapter::{AdapterInfo, AdapterProbe, SystemProbe};
pub use config::{Config, DnsServer};
pub use engine::{
    AddRequest, CreateRequest, Created, Engine, FileStream, Preview, PreviewFile, Source,
};
pub use preflight::{Analysis, analyze};
pub use status::{
    ConnStat, DhtStats, Event, EventKind, FileRow, History, Link, PeerDetail, PeerRow, Sample,
    SeedState, SessionStats, Snapshot, TorrentRow, TrackerRow, WindowShare,
};
pub use store::{DayTotals, EngineSettings, Kind, PauseReason, SpeedMode};
