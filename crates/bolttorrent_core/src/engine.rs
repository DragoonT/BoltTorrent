//! Air uses the configured adapter. Intake can use its own adapter or system routing.
//!
//! The kill switch has two layers:
//!
//! 1. every socket of the Air session is bound to the adapter (its address, plus the Windows
//!    `IP_UNICAST_IF` option), so packets cannot take another route even for an instant;
//! 2. the supervisor checks the adapter every `check_interval_ms` and, as soon as it is gone or
//!    its address changed, stops the Air session. When the adapter is back, a new session is
//!    started and the torrents are restored from `seeds.json` (resume data makes this fast).

use std::{
    collections::{HashMap, HashSet, VecDeque},
    future::Future,
    io::{Read, Write},
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr},
    num::NonZeroU32,
    path::{Component, MAIN_SEPARATOR, Path, PathBuf},
    str::FromStr,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant, SystemTime},
};

use anyhow::{Context, anyhow, bail, ensure};
use bytes::Bytes;
pub use librqbit::FileStream;
use librqbit::{
    AddTorrent, AddTorrentOptions, AddTorrentResponse, ConnectionKind, ConnectionOptions,
    CreateTorrentOptions, CreateTorrentProgress, DhtSessionConfig, Id20, IpRanges, ListenerMode,
    ListenerOptions, Magnet, ManagedTorrent, ManagedTorrentState, PeerConnectionOptions,
    PeerStatsFilter,
    PeerStatsFilterState, Session, SessionOptions, SessionPersistenceConfig, TorrentStatsState,
    TrackerStatus,
    api::TorrentIdOrHash,
    create_torrent,
    dht::DhtPersistenceConfig,
    dualstack::socket::probe_listen_port,
    limits::{Limits, LimitsConfig},
    spawn_utils::BlockingSpawner,
    storage::{
        StorageFactoryExt, readonly::ReadOnlyStorageFactory,
    },
};
use parking_lot::Mutex;
use tokio::{sync::watch, task::JoinHandle};
use tokio_util::sync::CancellationToken;

use crate::{
    adding::{Filed, Root},
    adapter::{self, AdapterInfo, AdapterProbe, AdapterRow, IntakeBinding},
    config::{Config, EXAMPLE_DIR},
    file_found::FilesCheckEnd,
    preflight::{Analysis, Metainfo, analyze_metainfo, validate_component},
    status::{
        AirReach, DhtStats, Event, EventKind, FileRow, History, IntakeLink, IntakeReach, Link, PeerDetail,
        Asked, PeerRow, RemovedTracker, SeedState, SessionStats, Snapshot, Startup, StartupStep,
        TorrentInfo, TorrentRow, TrackerListRow, TrackerReplace, TrackerReplaceFailure, TrackerRow,
        WindowShare, host_of, sanitize,
    },
    store::{
        Category, DailyArchive, DayPeak, DayTotals, EncryptionMode, EngineSettings, FilePriority,
        Kind, PauseReason, Seed, SpeedMode, Store, TrackerEntry,
    },
    telemetry::{Fetching, Observation, Telemetry, unix_now},
    trend::{ChartSpan, GivenDays, LastUploads, MonthGiven, Received, UploadDays},
};

// The sessions.
/// The loop that keeps both sessions as they should be: the kill switch, stops and starts.
mod supervisor;
/// A session's options, its port and its start.
mod sessions;
/// DHT, ports, adapters and encryption, as the window sets them.
mod network;
/// The session's pause, starting paused, Mark-of-the-Web and the Advanced options.
mod session_ctl;
/// Settings of the engine that are no one torrent's.
mod options;
/// The list of refused addresses: its copy, its download, its renewal.
mod blocklist;
/// Intake's network extras: automatic trackers, NAT-PMP, the embedded tracker.
mod extras;
/// I2P, Intake only.
mod i2p_api;

// The engine at work.
/// Seeding places by what the swarm needs (issue #37).
mod rotation;
/// The one line of checks of both sessions (issue #17).
mod check_queue;
/// A starting Intake session and the downloads not in it yet.
mod load;
/// Issue #50: what the user asked and the engine has not come to yet.
mod asked;
/// The charts, the events and the days, read out.
mod history;
/// Issue #37: the torrent and peer journal, the DHT's statistics and its search by hand.
mod journal_api;

// A torrent comes and goes.
/// Files, links and magnets on their way to a .torrent.
mod sources;
/// A new torrent into the list.
mod add;
/// Content layout, excluded names, stop conditions, automatic management and the rest of
/// qBittorrent's adding options, as the engine applies them.
mod placing;
/// A new .torrent from a file or a folder.
mod create;
/// A torrent on its way into its session: its look at the disk, then its place in the session.
mod attach;
/// Issue #46: files from http(s) links that are not torrents.
mod direct;
/// A torrent off the list.
mod remove;
/// A torrent just removed from the list, brought back.
mod undo;
/// Settings and torrents of a copy of another profile (issue #37).
mod carry;
/// Commands on many torrents at once.
mod batch;

// What a torrent has.
/// Its .torrent file, its magnet link, its files as streams.
mod info;
/// Its files, and which of them a download fetches.
mod file_list;
/// Its trackers.
mod trackers;
/// Its peers, banned addresses, web seeds.
mod peers;
/// Its limits and the global ones: ratio, time, speed, peers.
mod limits_api;
/// qBittorrent's content and root paths and current tracker, for external programs.
mod program_values;

// Its files on the disk.
/// Whose a file is: Air's files are never a download's.
mod paths;
/// One look at each folder instead of several at each file.
mod look;
/// Files that lie on the disk under other names than the list reads (issues #43 and #44).
mod found_names;
/// The ending of unfinished files, chosen in the settings (issue #37).
mod endings;
/// The folder for unfinished files, preallocation, the order of pieces.
mod qb_disk;
/// What was complete is downloaded again only on the user's word.
mod again;
/// A download's files into another folder, and the moves of finished ones.
mod moves;
/// "Use existing folder…" (issue #14).
mod relocate;
/// Files of a torrent deleted from the disk while it stays (issue #34).
mod drop_files;

// What a check found.
/// A check, file by file (issue #9).
mod checking;
/// Issue #42: a check of chosen files of a torrent, and of no others.
mod file_check;
/// A download that starts before all of its files are checked (issue #32).
mod rest;
/// Pieces taken on trust, hashed before upload, and "Mark as complete" (issues #21, #29).
mod trust;

#[cfg(test)]
mod names_tests;
#[cfg(test)]
mod rest_tests;

pub use supervisor::RestartHold;
pub use options::{EngineOptions, validate_proxy};
pub use journal_api::{JournalFilter, JournalLine, LogEvent};
pub use sources::{NOT_A_TORRENT, Preview, PreviewFile, Source};
pub use add::AddRequest;
pub use create::{CreateRequest, Created};
pub use undo::KEPT_FOR;
pub use carry::{
    OWN_SETTINGS, Restored, Returning, checked_categories, overlay, settings_in, settings_out,
};
pub use batch::{Batch, TorrentMeta};
pub use program_values::ProgramValues;
pub use paths::InUse;
pub use drop_files::{DeletedFiles, FileDeletion};
pub use trust::{CompleteFile, CompleteReport};
pub(crate) use journal_api::tell_event;

// What the files here share; they take it, and the names above, with `use super::*`.
use supervisor::{HeldRestarts, supervise};
use sessions::IntakeNet;
use options::upload_limit;
use sources::{FetchedUrl, MAGNET_LOOKUPS, MagnetLock, ResolvedMagnet};
use trackers::{configured_trackers, effective_trackers};
use peers::{PeerTrafficSample, PeerUploadSamples, snapshot_peers};
use paths::{normalize_path_case, path_key};
use qb_disk::piece_order;
use trust::upload_failure_text;

#[derive(Clone)]
pub struct Engine {
    shared: Arc<Shared>,
    handle: tokio::runtime::Handle,
}

struct View {
    link: Link,
    intake_link: IntakeLink,
    air_up_since_unix: Option<u64>,
    intake_up_since_unix: Option<u64>,
    intake_binding: Option<IntakeBinding>,
    sessions: Sessions,
}

#[derive(Clone, Default)]
struct Sessions {
    air: Option<Arc<Session>>,
    intake: Option<Arc<Session>>,
}

impl Sessions {
    fn get(&self, kind: Kind) -> Option<&Arc<Session>> {
        match kind {
            Kind::Air => self.air.as_ref(),
            Kind::Intake => self.intake.as_ref(),
        }
    }
}

/// Lowers the "a worker runs the pending moves" flag when the worker ends, however it ends.
struct WorkerFlag<'a>(&'a AtomicBool);

impl Drop for WorkerFlag<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

/// A finished download waiting to be moved to `move_completed_to`.
struct PendingMove {
    hash: String,
    /// A later manual move takes priority over this queued completion.
    from: PathBuf,
    finished_unix: u64,
    /// Its "Download complete" event waits for the move, so the program run on completion
    /// gets the folder the files are in.
    done_event: bool,
}

/// macOS starts an app with room for 256 open files, and the sessions keep the files of their
/// torrents open: a long list, or a torrent of a few hundred files, ran out of them ("Too many
/// open files"). Raised once, as far as the system lets this process go.
#[cfg(unix)]
fn raise_open_files() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| match librqbit::try_increase_nofile_limit() {
        Ok(limit) => tracing::info!("open files: up to {limit}"),
        Err(e) => tracing::warn!("could not raise the limit of open files: {e:#}"),
    });
}

/// How long a finished download waits before its failed move to its own folder is tried
/// again: 5 minutes after the first failure, twice as long after each next one, at most 6
/// hours. A restart or a move by hand tries at once.
fn move_retry_delay(failures: u32) -> Duration {
    let minutes = 5u64.saturating_mul(1 << failures.saturating_sub(1).min(16));
    Duration::from_secs(minutes.min(6 * 60) * 60)
}

/// A move refused only because another move is putting files where this one would: tried
/// again once that move is over.
#[derive(Debug)]
struct MoveBusy(String);

impl std::fmt::Display for MoveBusy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for MoveBusy {}

/// Where several of these locks are held at once, they are taken in this order, or two threads
/// wait for each other for good: `options_lock`, `moves_in_flight`, `op_lock`,
/// `peer_upload_samples`, `view`, `store`, `share_watch`, `metadata`, `seed_errors`,
/// `telemetry`, `peer_detail_samples` or `rotation`, then `notice` and `blocklist`, or the
/// queues of finished downloads (`placing`, `motw`, `move_failures`, `pending_moves`,
/// `moving_soon`, `moving`, `move_shares`). `magnets` goes before `urls`; the others
/// (`intake_load` too) are held alone.
struct Shared {
    cfg: Config,
    data_dir: PathBuf,
    probe: Arc<dyn AdapterProbe>,
    store: Mutex<Store>,
    view: Mutex<View>,
    /// Serialises session lifecycle, queue decisions, and commands.
    op_lock: tokio::sync::Mutex<()>,
    /// What the user asked while it is held (issue #50).
    asked: asked::AskedFor,
    /// Restarts asked for while settings change together (`Engine::hold_restarts`).
    held_restarts: Mutex<HeldRestarts>,
    /// Torrents whose pieces a check (or the download itself) confirmed in this run, with the
    /// folder they were in then. A session restarted for a setting takes their saved bitfield
    /// as it is instead of reading samples of every file again (issue #6); a recheck, an error
    /// or another folder ends it.
    verified: Mutex<HashMap<String, PathBuf>>,
    /// Torrents waiting for their check that the user asked for (added, rechecked, started,
    /// "Check first"): they get the next free check before the background ones (issue #10).
    check_first: Mutex<HashSet<String>>,
    /// Paused torrents whose files are checked all the same when their turn comes, and that
    /// stay paused after: Air's paused ones at every start, a download rechecked while it stood
    /// paused or at its limits (issue #17, `check_queue.rs`).
    paused_checks: Mutex<HashSet<String>>,
    /// Downloads attached with a saved bitfield: their check reads a sample, not every piece,
    /// so they go before the full checks and seed again within minutes (issue #6).
    has_fastresume: Mutex<HashSet<String>>,
    /// Downloads attached with files `prepare` found on no disk (issue #32): their check does
    /// not read them, so it is shorter, and with none of them there it reads nothing and takes
    /// no place in the line of checks.
    absent_files: Mutex<HashMap<String, check_queue::Absent>>,
    /// Downloads whose pieces taken on trust failed their hash before upload (issue #21): the
    /// next tick checks each of them again in full, once (`Shared::run_upload_rechecks`).
    rechecks_due: Mutex<HashSet<String>>,
    /// The downloads a starting Intake session has not taken yet (`load.rs`).
    intake_load: Mutex<load::IntakeLoad>,
    snap_tx: watch::Sender<Arc<Snapshot>>,
    shutdown: CancellationToken,
    notice: Mutex<Option<String>>,
    metadata: Mutex<HashMap<String, Arc<Metainfo>>>,
    /// One lookup per magnet link: whoever else asks for the same one waits and takes its answer.
    magnet_locks: Mutex<HashMap<(Kind, Id20), MagnetLock>>,
    air_magnet_slots: tokio::sync::Semaphore,
    intake_magnet_slots: tokio::sync::Semaphore,
    magnets: Mutex<VecDeque<(Kind, Id20, ResolvedMagnet)>>,
    /// Full metainfo downloaded from each URL, including its tracker fields: from a preview to
    /// its add, so a one-time link is asked once.
    urls: Mutex<VecDeque<FetchedUrl>>,
    telemetry: Mutex<Telemetry>,
    /// Issue #37: what happened to the torrents and their peers, in both sessions; it outlives
    /// their restarts (`journal_api`).
    journal: Arc<librqbit::Journal>,
    /// Held while the chart's history is written: the last copy taken is the last one written.
    trend_file: Mutex<()>,
    adapter_was_down: Mutex<bool>,
    peer_upload_samples: Mutex<PeerUploadSamples>,
    peer_detail_samples: Mutex<HashMap<(Id20, String), PeerTrafficSample>>,
    creating: Mutex<Option<Arc<CreateTorrentProgress>>>,
    seed_errors: Mutex<HashMap<String, String>>,
    next_air_start_after: Mutex<Option<Instant>>,
    next_intake_start_after: Mutex<Option<Instant>>,
    upload_limiter: Arc<Limits>,
    supervisor: Mutex<Option<JoinHandle<()>>>,
    /// Downloads whose files are being moved, with their new folder. They stay out of the
    /// session until the move ends, and their new paths count as taken.
    moving: Mutex<HashMap<String, PathBuf>>,
    /// Torrents whose files are checked in a folder pointed at by hand (`relocate.rs`). They are
    /// in `moving` as well, with that folder, while the check reads it.
    verifying: Mutex<HashMap<String, Arc<relocate::Verifying>>>,
    /// Downloads whose interrupted move could not be recovered, with the reason. They are in
    /// `moving` too, and wait for the user (`moves.rs`).
    held_moves: Mutex<HashMap<String, String>>,
    /// Air's files while a session restores its downloads (`remember_air_files`).
    air_files: Mutex<Option<Arc<paths::Owned>>>,
    /// Removed downloads whose files are being deleted, with their folder: their names stay
    /// taken until that is over (`placing.rs`).
    deleting: Mutex<HashMap<String, (PathBuf, Arc<Metainfo>)>>,
    /// Downloads whose files are being deleted from the disk, or whose deletion was cut off and
    /// waits for its drive (issue #34, `drop_files.rs`).
    drops: Mutex<HashMap<String, drop_files::DropState>>,
    /// Interrupted moves with files to copy back, started by the next tick.
    recoveries: Mutex<Vec<moves::journal::Unfinished>>,
    /// How far each of them is, and the just finished ones waiting for their turn to move.
    move_shares: Mutex<HashMap<String, Arc<moves::MoveShare>>>,
    /// Moves release op_lock for slow copies. Shutdown still needs their commit or rollback.
    moves_in_flight: tokio::sync::RwLock<()>,
    /// Finished downloads waiting to be moved to `move_completed_to`, oldest first. One worker
    /// moves them one after another.
    pending_moves: Mutex<VecDeque<PendingMove>>,
    move_worker: AtomicBool,
    /// `Engine::hold_new_moves`.
    moves_held: AtomicBool,
    /// The downloads the worker took from `pending_moves` and has not finished with.
    moving_soon: Mutex<HashSet<String>>,
    /// The loaded blocklist and where it came from.
    blocklist: Mutex<Option<(String, Arc<IpRanges>)>>,
    /// Told when saved options name another list, or none (`blocklist.rs`).
    blocklist_changed: tokio::sync::Notify,
    /// One change of the engine options at a time, the blocklist download included; kept apart
    /// from `op_lock` so a slow blocklist never holds up the kill switch.
    options_lock: tokio::sync::Mutex<()>,
    /// Downloads already told that their udp:// trackers are skipped behind Intake's proxy.
    udp_skipped: Mutex<HashSet<String>>,
    retracker_skipped: Mutex<HashSet<String>>,
    /// Intake's network extras (`extras.rs`).
    extras: extras::Extras,
    /// Where the files of each download open in the Intake session are (`disk`).
    layouts: Mutex<HashMap<String, Arc<crate::disk::DiskLayout>>>,
    /// Slow torrents and share-limit removals between ticks (`share`).
    share_watch: Mutex<crate::share::Watch>,
    /// Work on completed downloads left for the next tick (`placing.rs`).
    placing: placing::Pending,
    /// Finished downloads whose move to their folder failed: (when it is tried again,
    /// failures so far). Kept for this run only.
    move_failures: Mutex<HashMap<String, (Instant, u32)>>,
    /// Finished downloads whose files get their Mark-of-the-Web (`session_ctl.rs`).
    motw: Mutex<Vec<String>>,
    /// Issue #37: blocks read for peers, one budget for Air and Intake (`Behaviour`).
    read_cache: Arc<librqbit::ReadCache>,
    /// Issue #37: which finished downloads the swarm needs most, between ticks (`rotation.rs`).
    rotation: Mutex<rotation::SeedRotation>,
    /// Torrents just removed from the list that can still come back (`undo.rs`).
    kept: Mutex<Vec<undo::Kept>>,
    /// Issue #42: the checks of chosen files, waiting and under way, and what they found.
    file_checks: file_check::FileChecks,
    /// Issue #46: files from http(s) links. Its locks are held alone, `live` before `list`.
    directs: direct::Directs,
}

impl Engine {
    /// Starts Intake on `handle` and starts Air when the adapter is up.
    pub fn start(
        cfg: Config,
        probe: Arc<dyn AdapterProbe>,
        handle: tokio::runtime::Handle,
    ) -> anyhow::Result<Self> {
        Self::start_inner(cfg, probe, handle, true)
    }

    /// Builds the engine state without starting networking, for the classic window's demo.
    pub fn start_offline(
        cfg: Config,
        probe: Arc<dyn AdapterProbe>,
        handle: tokio::runtime::Handle,
    ) -> anyhow::Result<Self> {
        Self::start_inner(cfg, probe, handle, false)
    }

    fn start_inner(
        cfg: Config,
        probe: Arc<dyn AdapterProbe>,
        handle: tokio::runtime::Handle,
        start_network: bool,
    ) -> anyhow::Result<Self> {
        cfg.validate()?;
        #[cfg(unix)]
        raise_open_files();
        let data_dir = cfg.data_dir();
        std::fs::create_dir_all(data_dir.join("torrents"))
            .with_context(|| format!("cannot create {}", data_dir.display()))?;
        let mut store = Store::load(data_dir.join("seeds.json"))?;
        store.start_writer()?;
        // The adapter chosen in the window wins over config.toml's, which the probe looks at.
        if let Some(name) = &store.settings.air_adapter {
            probe.look_at(name);
        }
        if store.upload_limit_unset {
            // The Full-mode limit used to live in config.toml only.
            store.settings.upload_limit_kib = cfg.upload_limit_kib;
        }
        // "Start paused": what would run waits for the session to be resumed.
        let settings = store.settings.clone();
        Shared::start_paused(&mut store.seeds, &settings);
        if settings.behaviour.start_paused {
            session_ctl::set_paused_sessions(&mut store.paused_sessions, None, true);
        } else {
            // Older versions could leave an individual torrent running in a paused
            // session. Restore the hold before the first snapshot or network activity.
            for &kind in &store.paused_sessions {
                session_ctl::mark_session(&mut store.seeds, Some(kind), true);
            }
        }
        let metadata: HashMap<_, _> = store
            .seeds
            .iter()
            .filter_map(|seed| {
                let (_, meta) = read_seed_metainfo(seed).ok()?;
                Some((seed.info_hash.clone(), Arc::new(meta)))
            })
            .collect();
        let mut telemetry = Telemetry::load(&data_dir)?;
        let at_unix = unix_now();
        for seed in &mut store.seeds {
            let selected_bytes = selected_seed_bytes(seed, &metadata);
            if seed.copy_marks_since.is_none() {
                telemetry.update_copy_marks(seed, selected_bytes, at_unix);
            } else {
                crate::miles::mark_long_passed(seed, selected_bytes);
            }
        }
        telemetry.settle(&store.daily, &store.seeds, at_unix);
        let journal = journal_api::start(&mut telemetry, &store.seeds);
        let link = Link::Starting {
            reason: "Starting…".to_owned(),
        };
        let (snap_tx, _rx) = watch::channel(Arc::new(Snapshot {
            link: link.clone(),
            ..Snapshot::empty("")
        }));
        let upload_limiter = Arc::new(Limits::new(LimitsConfig {
            upload_bps: upload_limit(&cfg, &store.settings),
            download_bps: None,
        }));
        let directs = direct::Directs::load(&data_dir);
        let read_cache = Arc::new(librqbit::ReadCache::new(store.settings.behaviour.read_cache()));
        let shared = Arc::new(Shared {
            cfg,
            data_dir,
            probe,
            store: Mutex::new(store),
            view: Mutex::new(View {
                link,
                intake_link: IntakeLink::Starting {
                    reason: "Starting the download session".to_owned(),
                },
                air_up_since_unix: None,
                intake_up_since_unix: None,
                intake_binding: None,
                sessions: Sessions::default(),
            }),
            op_lock: tokio::sync::Mutex::new(()),
            asked: asked::AskedFor::default(),
            held_restarts: Mutex::new(HeldRestarts::default()),
            verified: Mutex::new(HashMap::new()),
            check_first: Mutex::new(HashSet::new()),
            paused_checks: Mutex::new(HashSet::new()),
            has_fastresume: Mutex::new(HashSet::new()),
            absent_files: Mutex::new(HashMap::new()),
            rechecks_due: Mutex::new(HashSet::new()),
            intake_load: Mutex::new(Default::default()),
            snap_tx,
            shutdown: CancellationToken::new(),
            notice: Mutex::new(None),
            metadata: Mutex::new(metadata),
            magnet_locks: Mutex::new(HashMap::new()),
            air_magnet_slots: tokio::sync::Semaphore::new(MAGNET_LOOKUPS),
            intake_magnet_slots: tokio::sync::Semaphore::new(MAGNET_LOOKUPS),
            magnets: Mutex::new(VecDeque::new()),
            urls: Mutex::new(VecDeque::new()),
            telemetry: Mutex::new(telemetry),
            journal,
            trend_file: Mutex::new(()),
            adapter_was_down: Mutex::new(false),
            peer_upload_samples: Mutex::new(HashMap::new()),
            peer_detail_samples: Mutex::new(HashMap::new()),
            creating: Mutex::new(None),
            seed_errors: Mutex::new(HashMap::new()),
            next_air_start_after: Mutex::new(None),
            next_intake_start_after: Mutex::new(None),
            upload_limiter,
            supervisor: Mutex::new(None),
            moving: Mutex::new(HashMap::new()),
            verifying: Mutex::new(HashMap::new()),
            held_moves: Mutex::new(HashMap::new()),
            air_files: Mutex::new(None),
            deleting: Mutex::new(HashMap::new()),
            drops: Mutex::new(HashMap::new()),
            recoveries: Mutex::new(Vec::new()),
            move_shares: Mutex::new(HashMap::new()),
            moves_in_flight: tokio::sync::RwLock::new(()),
            pending_moves: Mutex::new(VecDeque::new()),
            move_worker: AtomicBool::new(false),
            moves_held: AtomicBool::new(false),
            moving_soon: Mutex::new(HashSet::new()),
            blocklist: Mutex::new(None),
            blocklist_changed: tokio::sync::Notify::new(),
            options_lock: tokio::sync::Mutex::new(()),
            udp_skipped: Mutex::new(HashSet::new()),
            retracker_skipped: Mutex::new(HashSet::new()),
            extras: Default::default(),
            layouts: Mutex::new(HashMap::new()),
            share_watch: Mutex::new(Default::default()),
            placing: Default::default(),
            move_failures: Mutex::new(HashMap::new()),
            motw: Mutex::new(Vec::new()),
            read_cache,
            rotation: Mutex::new(Default::default()),
            kept: Mutex::new(Vec::new()),
            file_checks: Default::default(),
            directs,
        });
        undo::sweep(&shared.data_dir, |hash| shared.seed(hash).is_ok());
        shared.recover_drops();
        for recovery in moves::journal::recover_all(&shared) {
            if start_network {
                shared.recoveries.lock().push(recovery);
                continue;
            }
            let hash = recovery.hash().to_owned();
            match recovery.finish() {
                Ok(()) => {
                    shared.moving.lock().remove(&hash);
                    shared.note_leftover(&hash);
                }
                Err(e) => shared.hold_move(&hash, e),
            }
        }
        shared.note_left_records();
        // The list is known right away, so the window never flashes an empty list at startup.
        shared.publish();
        if start_network {
            let task = handle.spawn(supervise(shared.clone()));
            *shared.supervisor.lock() = Some(task);
            Self::start_extras(&shared, &handle);
        }
        Ok(Self { shared, handle })
    }

    pub fn config(&self) -> &Config {
        &self.shared.cfg
    }

    pub fn data_dir(&self) -> &Path {
        &self.shared.data_dir
    }

    pub fn snapshot(&self) -> Arc<Snapshot> {
        self.shared.snap_tx.borrow().clone()
    }

    /// Where the file of a direct download (issue #46) lies, or will once it is whole; None: a
    /// torrent, or nothing of the list.
    pub fn direct_file(&self, id: &str) -> Option<PathBuf> {
        self.shared.direct_file(id)
    }

    /// The snapshot without the direct downloads (issue #46), for what knows torrents only: the
    /// Web API and the programs that speak to it, the achievements.
    pub fn torrents_snapshot(&self) -> Arc<Snapshot> {
        let snap = self.snapshot();
        match snap.torrents_only() {
            std::borrow::Cow::Borrowed(_) => snap,
            std::borrow::Cow::Owned(torrents) => Arc::new(torrents),
        }
    }

    pub fn subscribe(&self) -> watch::Receiver<Arc<Snapshot>> {
        self.shared.snap_tx.subscribe()
    }

    /// "Check first": torrents waiting for their check, downloads or Air's, get the next free
    /// ones, before the checks that run in the background (issues #10, #17). Those not waiting
    /// are only marked.
    pub fn check_first(
        &self,
        hashes: Vec<String>,
    ) -> impl Future<Output = anyhow::Result<()>> + Send + 'static + use<> {
        let sh = self.shared.clone();
        self.on_rt(async move {
            let _guard = sh.op_lock.lock().await;
            let mut kinds = Vec::new();
            for hash in &hashes {
                let kind = sh.seed(hash)?.kind;
                if !kinds.contains(&kind) {
                    kinds.push(kind);
                }
            }
            for hash in &hashes {
                sh.check_soon(hash);
            }
            // One the start has not loaded yet goes in now, to wait for its check first.
            sh.load_now(&hashes).await;
            for kind in kinds {
                let session = sh.session(kind);
                sh.finish_action(kind, session.as_ref()).await?;
            }
            Ok(())
        })
    }

    fn on_rt<T, F>(
        &self,
        fut: F,
    ) -> impl Future<Output = anyhow::Result<T>> + Send + 'static + use<T, F>
    where
        T: Send + 'static,
        F: Future<Output = anyhow::Result<T>> + Send + 'static,
    {
        let join = self.handle.spawn(fut);
        async move { join.await.map_err(|e| anyhow!("Internal error: {e}"))? }
    }

    pub fn set_paused(
        &self,
        hash: &str,
        paused: bool,
    ) -> impl Future<Output = anyhow::Result<()>> + Send + 'static + use<> {
        let done = self.pause_one(hash, paused);
        async move { done.await.map(drop) }
    }

    /// Applies a disk guard decision only while the torrent still matches the checked folder
    /// and pause ownership. The operation lock serializes it against user actions.
    pub fn set_disk_guard_paused(
        &self,
        hash: &str,
        folder: &Path,
        paused: bool,
    ) -> impl Future<Output = anyhow::Result<bool>> + Send + 'static + use<> {
        let sh = self.shared.clone();
        let hash = hash.to_owned();
        let folder = folder.to_owned();
        self.on_rt(async move { sh.set_disk_guard_paused(&hash, &folder, paused).await })
    }

    pub fn recheck(
        &self,
        hash: &str,
    ) -> impl Future<Output = anyhow::Result<()>> + Send + 'static + use<> {
        let sh = self.shared.clone();
        let hash = hash.to_owned();
        self.on_rt(async move {
            // An original a move of its files left goes now if it can.
            sh.settle_left_now(&hash).await;
            sh.recheck(&hash).await
        })
    }

    pub fn move_in_queue(
        &self,
        hash: &str,
        new_pos: usize,
    ) -> impl Future<Output = anyhow::Result<()>> + Send + 'static + use<> {
        let sh = self.shared.clone();
        let hash = hash.to_owned();
        self.on_rt(async move { sh.move_in_queue(&hash, new_pos).await })
    }

    pub fn set_ratio_limit(
        &self,
        hash: &str,
        limit: Option<f32>,
    ) -> impl Future<Output = anyhow::Result<()>> + Send + 'static + use<> {
        let sh = self.shared.clone();
        let hash = hash.to_owned();
        self.on_rt(async move { sh.set_ratio_limit(&hash, limit).await })
    }

    /// Switches super seeding (BEP 16) of a torrent on or off, at once and for later
    /// sessions. It acts while the torrent has every piece (Air always; Intake once
    /// finished): peers that connect get one rare piece at a time instead of the full list.
    pub fn set_super_seeding(
        &self,
        hash: &str,
        on: bool,
    ) -> impl Future<Output = anyhow::Result<()>> + Send + 'static + use<> {
        let sh = self.shared.clone();
        let hash = hash.to_owned();
        self.on_rt(async move { sh.set_super_seeding(&hash, on).await })
    }

    pub fn session_stats(&self) -> SessionStats {
        let sessions = self.shared.view.lock().sessions.clone();
        let mut totals = SessionStats::default();
        let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
        let both = [(true, sessions.intake), (false, sessions.air)];
        for (is_intake, session) in both.into_iter().filter_map(|(i, s)| Some((i, s?))) {
            let snap = session.stats_snapshot();
            let c = &snap.connections;
            totals.uptime_secs = totals.uptime_secs.max(snap.uptime_seconds);
            totals.downloaded_bytes += snap.counters.fetched_bytes;
            totals.uploaded_bytes += snap.counters.uploaded_bytes;
            totals.peers_live += snap.peers.live;
            totals.peers_connecting += snap.peers.connecting;
            totals.peers_queued += snap.peers.queued;
            totals.peers_seen += snap.peers.seen;
            totals.peers_dead += snap.peers.dead;
            totals.peers_not_needed += snap.peers.not_needed;
            totals.tcp.attempts += c.tcp.v4.attempts + c.tcp.v6.attempts;
            totals.tcp.successes += c.tcp.v4.successes + c.tcp.v6.successes;
            totals.tcp.errors += c.tcp.v4.errors + c.tcp.v6.errors;
            totals.utp.attempts += c.utp.v4.attempts + c.utp.v6.attempts;
            totals.utp.successes += c.utp.v4.successes + c.utp.v6.successes;
            totals.utp.errors += c.utp.v4.errors + c.utp.v6.errors;
            totals.incoming += snap.counters.incoming;
            totals.blocked_incoming += snap.counters.blocked_incoming;
            totals.blocked_outgoing += snap.counters.blocked_outgoing;
            totals.wasted_bytes += snap.counters.wasted_bytes;
            totals.requests_answered += snap.counters.requests_answered;
            totals.request_latency_ms_total += snap.counters.request_latency_ms;
            let io = session.io_stats();
            totals.io_queued_jobs += io.queued_jobs;
            totals.io_queued_bytes += io.queued_bytes;
            totals.io_started_jobs += io.started_jobs;
            totals.io_wait_us_total += io.wait_us_total;
            if let Some(dht) = session.get_dht() {
                let s = dht.stats();
                let total_dht = totals.dht.get_or_insert_with(|| DhtStats {
                    port: dht.listen_addr().port(),
                    ..Default::default()
                });
                total_dht.nodes = total_dht
                    .nodes
                    .saturating_add(count(s.routing_table_size + s.routing_table_size_v6));
                total_dht.outstanding_requests = total_dht
                    .outstanding_requests
                    .saturating_add(count(s.outstanding_requests));
                // Issue #37: each session's DHT apart.
                let part = Some(journal_api::dht_part(dht));
                if is_intake {
                    total_dht.intake = part;
                } else {
                    total_dht.air = part;
                }
            }
        }
        totals.announces_in_flight = librqbit::announces_in_flight();
        totals.read_cache = self.shared.read_cache.stats();
        {
            let store = self.shared.store.lock();
            let (up, down) = crate::peer_facts::all_time(&store.daily, &store.daily_archive);
            totals.all_time_up = up;
            totals.all_time_down = down;
        }
        totals
    }

    /// This torrent's own upload and download limits in KiB/s (None or 0 = none; the global
    /// limits still apply on top) and its peer limit (None = the default). Applied at once.
    pub fn set_torrent_limits(
        &self,
        hash: &str,
        up_kib: Option<u32>,
        down_kib: Option<u32>,
        peer_limit: Option<u32>,
    ) -> impl Future<Output = anyhow::Result<()>> + Send + 'static + use<> {
        let sh = self.shared.clone();
        let hash = hash.to_owned();
        self.on_rt(async move {
            sh.set_torrent_limits(&hash, up_kib, down_kib, peer_limit)
                .await
        })
    }

    /// Moves a download's files to another folder (also on another drive) and goes on from
    /// there with its saved pieces. Returns when the move is done.
    pub fn move_storage(
        &self,
        hash: &str,
        folder: PathBuf,
    ) -> impl Future<Output = anyhow::Result<()>> + Send + 'static + use<> {
        let sh = self.shared.clone();
        let hash = hash.to_owned();
        self.on_rt(async move { sh.move_storage(&hash, folder).await })
    }

    /// Seeding stops at whichever comes first: the ratio or the seeding time.
    pub fn set_seed_limits(
        &self,
        hash: &str,
        ratio: Option<f32>,
        seed_time_mins: Option<u32>,
    ) -> impl Future<Output = anyhow::Result<()>> + Send + 'static + use<> {
        let sh = self.shared.clone();
        let hash = hash.to_owned();
        self.on_rt(async move { sh.set_seed_limits(&hash, ratio, seed_time_mins).await })
    }

    /// A forced download starts now and ignores the download and seed queues until paused.
    pub fn set_forced(
        &self,
        hash: &str,
        forced: bool,
    ) -> impl Future<Output = anyhow::Result<()>> + Send + 'static + use<> {
        let sh = self.shared.clone();
        let hash = hash.to_owned();
        self.on_rt(async move { sh.set_forced(&hash, forced).await })
    }

    /// The name shown in the list (None = the torrent's own; files are not renamed), the
    /// category (one of the engine's) and the tags.
    pub fn set_torrent_meta(
        &self,
        hash: &str,
        name: Option<String>,
        category: Option<String>,
        tags: Vec<String>,
    ) -> impl Future<Output = anyhow::Result<()>> + Send + 'static + use<> {
        let sh = self.shared.clone();
        let hash = hash.to_owned();
        // A download in automatic mode follows its new category (`placing.rs`).
        self.on_rt(async move {
            let edit = TorrentMeta {
                hash,
                name,
                category,
                tags,
            };
            sh.set_meta_following(vec![edit]).await?.one().map(drop)
        })
    }

    /// Replaces the categories. Torrents in a category that is gone lose their category.
    pub fn set_categories(
        &self,
        categories: Vec<Category>,
    ) -> impl Future<Output = anyhow::Result<()>> + Send + 'static + use<> {
        let sh = self.shared.clone();
        // Downloads in automatic mode follow a changed category folder (`placing.rs`).
        self.on_rt(async move { sh.set_categories_following(categories).await })
    }

    /// Renames a category with all that is filed under it: its torrents, the watched folders
    /// that use it and the categories inside it ("Films/Old" of "Films").
    pub fn rename_category(
        &self,
        from: &str,
        to: &str,
    ) -> impl Future<Output = anyhow::Result<()>> + Send + 'static + use<> {
        let sh = self.shared.clone();
        let (from, to) = (from.to_owned(), to.to_owned());
        self.on_rt(async move { sh.rename_category(&from, &to).await })
    }

    /// Replaces the categories like [`Engine::set_categories`] and files torrents as `filed`
    /// says they were: what taking back the removal of a category needs.
    pub fn restore_categories(
        &self,
        categories: Vec<Category>,
        filed: Vec<Filed>,
    ) -> impl Future<Output = anyhow::Result<()>> + Send + 'static + use<> {
        let sh = self.shared.clone();
        self.on_rt(async move { sh.restore_categories(categories, filed).await })
    }
}

/// How long the once-a-second look waits for a command or a starting session to let go of
/// `op_lock` before it gives up this second and only publishes.
const TICK_LOCK_WAIT: Duration = Duration::from_millis(400);

impl Shared {
    fn set_notice(&self, text: Option<String>) {
        *self.notice.lock() = text;
    }

    async fn set_super_seeding(&self, hash: &str, on: bool) -> anyhow::Result<()> {
        let _guard = self.op_lock.lock().await;
        let seed = self.edit_seed(hash, |seed| {
            seed.super_seeding = on;
            Ok(())
        })?;
        if let Some(handle) = torrent_handle(self.session(seed.kind).as_ref(), hash) {
            handle.set_super_seeding(on);
        }
        self.publish();
        Ok(())
    }

    fn session(&self, kind: Kind) -> Option<Arc<Session>> {
        self.view.lock().sessions.get(kind).cloned()
    }

    fn require_session(&self, kind: Kind) -> anyhow::Result<Arc<Session>> {
        self.session(kind).context(network_unavailable(kind))
    }

    fn seed(&self, hash: &str) -> anyhow::Result<Seed> {
        ensure!(!self.directs.has(hash), "It came from a link and is no torrent, so this is not for it");
        self.store
            .lock()
            .find(hash)
            .cloned()
            .context("Torrent not found in the list")
    }

    fn metainfo(&self, hash: &str) -> anyhow::Result<Arc<Metainfo>> {
        self.metadata
            .lock()
            .get(hash)
            .cloned()
            .context("Torrent metadata unavailable")
    }

    fn event(&self, kind: EventKind, seed: Option<&Seed>, text: &str) {
        self.telemetry.lock().record_event(kind, seed, text);
    }

    fn link_event(&self, kind: EventKind, scope: Kind, text: &str) {
        self.telemetry.lock().record_link_event(kind, scope, text);
    }

    fn record_fault(&self, seed: &Seed, error: anyhow::Error) {
        let text = sanitize(&format!("{error:#}"));
        let mut errors = self.seed_errors.lock();
        if errors
            .insert(seed.info_hash.clone(), text.clone())
            .is_none()
        {
            self.event(EventKind::TorrentError, Some(seed), &text);
        }
    }

    fn edit_seed(
        &self,
        hash: &str,
        update: impl FnOnce(&mut Seed) -> anyhow::Result<()>,
    ) -> anyhow::Result<Seed> {
        let mut store = self.store.lock();
        let seed = store
            .find_mut(hash)
            .context("Torrent not found in the list")?;
        let previous = seed.clone();
        if let Err(e) = update(seed) {
            *seed = previous;
            return Err(e);
        }
        let seed = seed.clone();
        if let Err(e) = store.save() {
            *store.find_mut(hash).expect("edited seed still exists") = previous;
            return Err(e);
        }
        Ok(seed)
    }

    fn ensure_not_moving(&self, hash: &str) -> anyhow::Result<()> {
        if self.drops.lock().get(hash) == Some(&drop_files::DropState::Working) {
            self.ensure_drop_over(hash)?;
        }
        if let Some(folder) = self.moving.lock().get(hash)
            && self.verifying.lock().contains_key(hash)
        {
            bail!(
                "Its files in {} are being checked. Wait until the check ends, or pause it",
                folder.display()
            );
        }
        ensure!(
            !self.moving.lock().contains_key(hash),
            "The files of this download are being moved. Wait until the move finishes"
        );
        Ok(())
    }

    async fn set_disk_guard_paused(
        self: &Arc<Self>,
        hash: &str,
        folder: &Path,
        paused: bool,
    ) -> anyhow::Result<bool> {
        if self.directs.has(hash) {
            return Ok(self.guard_direct(hash, folder, paused));
        }
        let _guard = self.op_lock.lock().await;
        let session = self.session(Kind::Intake);
        if let Some(session) = &session {
            self.collect(Kind::Intake, session);
        }
        let guard = Some(PauseReason::DiskGuard);
        {
            let mut store = self.store.lock();
            let Some(seed) = store.find_mut(hash) else {
                return Ok(false);
            };
            if seed.kind != Kind::Intake
                || seed.folder != folder
                || seed.pause_reason != if paused { None } else { guard }
                || paused
                    && (seed.finished_unix.is_some()
                        || !torrent_handle(session.as_ref(), hash).is_some_and(|handle| {
                            matches!(handle.stats().state, TorrentStatsState::Live)
                        }))
            {
                return Ok(false);
            }
            seed.set_pause_reason(if paused { guard } else { None });
        }
        // The data folder may be on the full drive too, so pausing cannot depend on saving it.
        if let Err(e) = self.finish_action(Kind::Intake, session.as_ref()).await {
            tracing::warn!("Could not save disk guard state for {hash}: {e:#}");
        }
        Ok(true)
    }

    async fn recheck(&self, hash: &str) -> anyhow::Result<()> {
        let ticket = self.asked.ask(Asked::Check, self.in_list([hash]));
        let _guard = self.my_turn().await;
        if ticket.overtaken(hash) {
            return Ok(());
        }
        ticket.done(hash);
        self.recheck_locked(hash).await
    }

    /// `recheck` with `op_lock` already held.
    async fn recheck_locked(&self, hash: &str) -> anyhow::Result<()> {
        let kind = self.seed(hash)?.kind;
        if let Some(session) = self.session(kind) {
            self.collect(kind, &session);
        }
        self.check_again(hash).await?;
        self.finish_action(kind, self.session(kind).as_ref()).await
    }

    /// Puts the torrent into its session anew, every piece to be checked. The caller collects
    /// the counters first and lets the queue decide afterwards.
    async fn check_again(&self, hash: &str) -> anyhow::Result<()> {
        let seed = self.seed(hash)?;
        let session = self.require_session(seed.kind)?;
        self.settle_held_move(hash, true)?;
        self.ensure_not_moving(hash)?;
        let seed = self.ensure_there_to_check(&session, seed).await?;
        // Issue #42: every file is read now, the chosen ones too.
        self.end_file_check(hash, FilesCheckEnd::AllChecked).await;
        self.file_checks.forget(hash);
        // A recheck reads every piece: nothing is taken on trust. Asked for, so it goes first.
        self.verified.lock().remove(hash);
        self.absent_files.lock().remove(hash);
        self.check_soon(hash);
        let id = Id20::from_str(hash).map_err(|e| anyhow!("{e}"))?;
        if session.get(TorrentIdOrHash::Hash(id)).is_some() {
            session.delete(TorrentIdOrHash::Hash(id), false).await?;
        } else if let Err(e) = session.clear_fastresume(id).await
            && !e
                .downcast_ref::<std::io::Error>()
                .is_some_and(|e| e.kind() == std::io::ErrorKind::NotFound)
        {
            return Err(e.context("Could not clear the saved piece verification data"));
        }
        self.seed_errors.lock().remove(hash);
        self.telemetry.lock().observed.remove(hash);
        if let Some(seed) = self.store.lock().find_mut(hash) {
            seed.stalled_secs = 0;
            // A full check replaces a bitfield marked by hand (issue #29).
            seed.marked_complete = false;
        }
        // Keep a ratio stop until the recheck can verify the selected files again.
        self.attach(&session, &seed, Vec::new(), true).await;
        Ok(())
    }

    async fn move_in_queue(&self, hash: &str, new_pos: usize) -> anyhow::Result<()> {
        let _guard = self.op_lock.lock().await;
        let session = self.session(Kind::Intake);
        if let Some(session) = &session {
            self.collect(Kind::Intake, session);
        }
        {
            let mut store = self.store.lock();
            let mut indices: Vec<_> = store
                .seeds
                .iter()
                .enumerate()
                .filter(|(_, s)| s.kind == Kind::Intake && s.finished_unix.is_none())
                .map(|(i, _)| i)
                .collect();
            indices.sort_by_key(|&i| store.seeds[i].queue_pos);
            let current = indices
                .iter()
                .position(|&i| store.seeds[i].info_hash == hash)
                .context("Only incomplete downloads can be moved in the queue")?;
            let positions: Vec<_> = indices
                .iter()
                .map(|&i| (i, store.seeds[i].queue_pos))
                .collect();
            let i = indices.remove(current);
            indices.insert(new_pos.min(indices.len()), i);
            for (i, &(_, rank)) in indices.into_iter().zip(&positions) {
                store.seeds[i].queue_pos = rank;
            }
            if let Err(e) = store.save() {
                for (i, rank) in positions {
                    store.seeds[i].queue_pos = rank;
                }
                return Err(e);
            }
        }
        self.finish_action(Kind::Intake, session.as_ref()).await
    }

    async fn set_ratio_limit(&self, hash: &str, limit: Option<f32>) -> anyhow::Result<()> {
        validate_ratio(limit)?;
        let _guard = self.op_lock.lock().await;
        let metadata = self.metainfo(hash)?;
        let settings = self.store.lock().settings.clone();
        self.edit_seed(hash, |seed| {
            ensure!(
                seed.kind == Kind::Intake,
                "The ratio limit is available only for downloads"
            );
            seed.ratio_limit = limit;
            seed.share.ratio_global = false;
            if seed.pause_reason == Some(PauseReason::Ratio)
                && !seed_limit_reached(
                    seed,
                    metadata.selected_bytes(seed.only_files.as_deref()),
                    &settings,
                )
            {
                seed.set_pause_reason(None);
            }
            Ok(())
        })?;
        self.finish_action(Kind::Intake, self.session(Kind::Intake).as_ref())
            .await
    }

    async fn set_seed_limits(
        &self,
        hash: &str,
        ratio: Option<f32>,
        seed_time_mins: Option<u32>,
    ) -> anyhow::Result<()> {
        validate_ratio(ratio)?;
        let _guard = self.op_lock.lock().await;
        let metadata = self.metainfo(hash)?;
        let settings = self.store.lock().settings.clone();
        self.edit_seed(hash, |seed| {
            ensure!(
                seed.kind == Kind::Intake,
                "Seeding limits are available only for downloads. Air seeds your files until you pause it"
            );
            seed.ratio_limit = ratio;
            seed.seed_time_limit_mins = seed_time_mins;
            seed.share.ratio_global = false;
            seed.share.seed_time_global = false;
            if seed.pause_reason == Some(PauseReason::Ratio)
                && !seed_limit_reached(
                    seed,
                    metadata.selected_bytes(seed.only_files.as_deref()),
                    &settings,
                )
            {
                seed.set_pause_reason(None);
            }
            Ok(())
        })?;
        self.finish_action(Kind::Intake, self.session(Kind::Intake).as_ref())
            .await
    }

    async fn set_forced(self: &Arc<Self>, hash: &str, forced: bool) -> anyhow::Result<()> {
        if self.directs.has(hash) {
            self.force_direct(hash, forced);
            return Ok(());
        }
        let ticket = forced.then(|| self.asked.ask(Asked::Start, self.in_list([hash])));
        let _guard = self.my_turn().await;
        if forced {
            self.check_soon(hash);
        }
        let session = self.session(Kind::Intake);
        if let Some(session) = &session {
            self.collect(Kind::Intake, session);
        }
        let settings = self.store.lock().settings.clone();
        let metadata = self.metadata.lock().clone();
        self.edit_seed(hash, |seed| {
            ensure!(
                seed.kind == Kind::Intake,
                "Force start is available only for downloads. Air torrents never wait in a queue"
            );
            ensure!(
                !forced || seed.found_part.is_none(),
                relocate::REST_FIRST
            );
            seed.forced = forced;
            if forced && seed.paused {
                // Force start starts it, like resuming, whatever had stopped it: past its limits
                // it would stop again at once.
                let bytes = selected_seed_bytes(seed, &metadata);
                if !batch::resume_past_limits(seed, &metadata, &settings)
                    && crate::share::stops_at_once(seed, bytes, &settings)
                {
                    seed.clear_share_limits();
                }
                seed.set_pause_reason(None);
            }
            Ok(())
        })?;
        if forced {
            // Started now, also when the start has not loaded it yet.
            self.load_now(&[hash.to_owned()]).await;
        }
        let done = self.finish_action(Kind::Intake, session.as_ref()).await;
        if ticket.is_some() {
            // What the window hears next is what came of it.
            drop(ticket);
            self.publish();
        }
        done
    }

    async fn set_torrent_limits(
        &self,
        hash: &str,
        up_kib: Option<u32>,
        down_kib: Option<u32>,
        peer_limit: Option<u32>,
    ) -> anyhow::Result<()> {
        ensure!(
            peer_limit != Some(0),
            "The peer limit must be at least 1. Leave it empty for no limit"
        );
        let _guard = self.op_lock.lock().await;
        let seed = self.edit_seed(hash, |seed| {
            seed.up_limit_kib = up_kib.filter(|&k| k > 0);
            seed.down_limit_kib = down_kib.filter(|&k| k > 0);
            seed.peer_limit = peer_limit;
            Ok(())
        })?;
        let ratelimits = torrent_limits(&seed, &self.store.lock().settings);
        if let Some(handle) = torrent_handle(self.session(seed.kind).as_ref(), hash) {
            handle.set_ratelimits(ratelimits);
            handle.set_peer_limit(seed.peer_limit.map(|n| n as usize));
        }
        self.publish();
        Ok(())
    }

    /// Gives the running downloads (those of `only`, or all) their speed limits again: their
    /// category, or its limits, changed.
    pub(super) fn apply_speed_limits(&self, only: Option<&HashSet<String>>) {
        let Some(session) = self.session(Kind::Intake) else {
            return;
        };
        let limits: Vec<(String, LimitsConfig)> = {
            let store = self.store.lock();
            store
                .seeds
                .iter()
                .filter(|s| s.kind == Kind::Intake)
                .filter(|s| only.is_none_or(|o| o.contains(&s.info_hash)))
                .map(|s| (s.info_hash.clone(), torrent_limits(s, &store.settings)))
                .collect()
        };
        for (hash, limits) in limits {
            if let Some(handle) = torrent_handle(Some(&session), &hash) {
                handle.set_ratelimits(limits);
            }
        }
    }

    /// The categories with their names trimmed, or what is wrong with them.
    fn clean_categories(categories: Vec<Category>) -> anyhow::Result<Vec<Category>> {
        let mut clean: Vec<Category> = Vec::new();
        for category in categories {
            let name = category.name.trim().to_owned();
            ensure!(!name.is_empty(), "Give every category a name");
            ensure!(
                !clean.iter().any(|c| c.name.eq_ignore_ascii_case(&name)),
                "There are two categories named \"{name}\". Give them different names"
            );
            let folder = category.folder.filter(|f| !f.as_os_str().is_empty());
            if let Some(folder) = &folder {
                ensure!(
                    folder.is_absolute(),
                    "The folder of category \"{name}\" must be a full path, such as {EXAMPLE_DIR}Downloads{MAIN_SEPARATOR}{name}"
                );
            }
            let rules = category.rules.cleaned(&name)?;
            clean.push(Category { name, folder, rules });
        }
        Ok(clean)
    }

    /// Keeps the categories; torrents whose category is gone lose it, and those of `filed` get
    /// back what they had.
    async fn set_categories(
        &self,
        categories: Vec<Category>,
        filed: &[Filed],
    ) -> anyhow::Result<()> {
        let clean = Self::clean_categories(categories)?;
        let _guard = self.op_lock.lock().await;
        {
            let mut store = self.store.lock();
            let before = (store.settings.categories.clone(), store.seeds.clone());
            store.settings.categories = clean;
            let names: HashSet<String> = store
                .settings
                .categories
                .iter()
                .map(|c| c.name.clone())
                .collect();
            for f in filed {
                // Filed elsewhere since: that stays.
                if let Some(seed) = store.seeds.iter_mut().find(|s| s.info_hash == f.info_hash)
                    && seed.category.as_ref().is_none_or(|c| *c == f.category)
                {
                    seed.category = Some(f.category.clone());
                    // A folder pointed at by hand since stays where it is.
                    seed.auto_tmm |= f.auto_tmm && !seed.folder_by_hand;
                }
            }
            for seed in &mut store.seeds {
                if seed.category.as_ref().is_some_and(|c| !names.contains(c)) {
                    seed.category = None;
                }
            }
            if let Err(e) = store.save() {
                (store.settings.categories, store.seeds) = before;
                return Err(e);
            }
        }
        // Downloads without speed limits of their own take their category's as they are now.
        self.apply_speed_limits(None);
        self.publish();
        Ok(())
    }

    async fn finish_action(
        &self,
        kind: Kind,
        session: Option<&Arc<Session>>,
    ) -> anyhow::Result<()> {
        if let Some(session) = session {
            self.collect(kind, session);
        }
        self.reconcile(kind, session).await;
        let result = self.save().await;
        self.publish();
        result
    }

    async fn tick(self: &Arc<Self>) {
        // A long command, or a session that starts, may hold the lock for a while. Waiting for
        // it here stopped the loop that publishes, and the window and the Web API showed an old
        // second all that time. A short one is waited for; a long one costs this second's look,
        // and the window still gets the snapshot.
        let Ok(_guard) = tokio::time::timeout(TICK_LOCK_WAIT, self.op_lock.lock()).await else {
            self.publish();
            return;
        };
        let sessions = self.view.lock().sessions.clone();
        let mut changed = false;
        for kind in [Kind::Air, Kind::Intake] {
            let session = sessions.get(kind);
            changed |= session.is_some_and(|s| self.collect(kind, s));
            changed |= self.reconcile(kind, session).await;
        }
        changed |= self.sync_disk_names(sessions.get(Kind::Intake));
        changed |= self.run_upload_rechecks().await;
        changed |= self.run_placing().await;
        self.run_motw();
        self.run_directs();
        self.flush_sample();
        if changed {
            self.save_logged().await;
        } else {
            self.save_events();
        }
        self.publish();
        self.start_recoveries();
        self.start_pending_moves();
        self.let_go_of_old();
        self.start_share_removals();
        self.start_scrapes();
    }

    /// Issue #21: the downloads whose pieces taken on trust failed before upload (`collect`) are
    /// checked again in full, each once, first in the line of checks: their session lets them
    /// go, so no peer keeps an old bitfield of them. Call with `op_lock` held.
    async fn run_upload_rechecks(&self) -> bool {
        let due: Vec<String> = self.rechecks_due.lock().drain().collect();
        let mut changed = false;
        for hash in due {
            let Ok(seed) = self.seed(&hash) else { continue };
            match self.check_again(&hash).await {
                Ok(()) => changed = true,
                Err(e) => {
                    let text = format!("Could not check the files again: {e:#}");
                    self.event(EventKind::TorrentError, Some(&seed), &text);
                }
            }
        }
        changed
    }

    fn flush_sample(&self) {
        let local = chrono::Local::now();
        let (sample, detail) = self.telemetry.lock().tick(local.timestamp().max(0) as u64);
        let mut store = self.store.lock();
        let day = store
            .daily
            .entry(local.format("%Y-%m-%d").to_string())
            .or_default();
        day.add_traffic(
            sample.up,
            sample.down,
            detail.air,
            chrono::Timelike::hour(&local),
            detail.peers,
        );
        store.trim_daily();
    }

    async fn save(&self) -> anyhow::Result<()> {
        let receipt = self.store.lock().enqueue()?;
        receipt.await.context("Torrent list writer stopped")?.context("Could not save seeds.json")?;
        self.save_events();
        Ok(())
    }

    /// The journal is written again with the next change or second: that it could not be written
    /// now (an antivirus holds the file) fails no command that worked.
    fn save_events(&self) {
        if let Err(e) = self.telemetry.lock().save_events() {
            tracing::warn!("Could not save events.json: {e:#}");
        }
    }

    /// Writes the chart's long history; blocks, so never on the tick.
    fn save_trend(&self) {
        let _file = self.trend_file.lock();
        let trend = self.telemetry.lock().trend();
        if let Err(e) = trend.save(&self.data_dir) {
            tracing::warn!("Could not save speeds.json: {e:#}");
        }
    }

    async fn save_logged(&self) {
        if let Err(e) = self.save().await {
            tracing::warn!("{e:#}");
        }
    }

    fn collect(&self, kind: Kind, session: &Arc<Session>) -> bool {
        let mut store = self.store.lock();
        let move_done_to = store.settings.move_completed_to.is_some();
        let adding = store.settings.adding.clone();
        let motw = store.settings.behaviour.mark_of_the_web;
        let metadata = self.metadata.lock();
        let mut telemetry = self.telemetry.lock();
        let mut changed = false;
        let now = Instant::now();
        let at_unix = unix_now();
        for seed in store.seeds.iter_mut().filter(|seed| seed.kind == kind) {
            let Some(handle) = torrent_handle(Some(session), &seed.info_hash) else {
                continue;
            };
            let stats = handle.stats();
            let peers = stats
                .live
                .as_ref()
                .map_or(0, |live| live.snapshot.peer_stats.live);
            let (up_before, seeding_before) = (seed.uploaded_total, seed.seeding_secs);
            let down_before = seed.downloaded_total;
            telemetry.add_traffic(seed, handle.traffic_totals(), peers, at_unix);

            let obs = telemetry
                .observed
                .get_mut(&seed.info_hash)
                .expect("traffic registers the observation");
            let checking = matches!(stats.state, TorrentStatsState::Initializing { .. });
            let has_pieces = matches!(
                stats.state,
                TorrentStatsState::Live | TorrentStatsState::Paused
            );
            // Issue #32: it downloads, and some of its files still wait for their check.
            let unread = stats.rest.is_some();
            let checked = has_pieces && !unread;
            let check_done = obs.checking && checked;
            obs.checking = (obs.checking && (checking || unread))
                || matches!(
                    stats.state,
                    TorrentStatsState::Initializing { paused: false }
                );
            let previous_finished = obs.finished;
            if has_pieces {
                obs.finished = Some(stats.finished);
            }
            let errored = matches!(stats.state, TorrentStatsState::Error);
            let new_error = errored && !obs.errored;
            obs.errored = errored;
            // Issue #21: pieces taken on trust and not hashed yet are no confirmation: a session
            // restarted for a setting would take them plainly.
            let unverified = handle.unverified_pieces();
            // Confirmed in this run before it went into this session (a restart for a setting, a
            // torrent brought back): nothing was read again, so there is no check to tell of.
            let read = !self.verified.lock().contains_key(&seed.info_hash);
            if checked && unverified == 0 {
                self.verified
                    .lock()
                    .insert(seed.info_hash.clone(), seed.folder.clone());
                if seed.marked_complete {
                    // Every piece it has was hashed in this run: its bitfield is a checked one now.
                    seed.marked_complete = false;
                    changed = true;
                }
            } else if errored || unverified > 0 || unread {
                self.verified.lock().remove(&seed.info_hash);
            }
            if checked || errored {
                // Its check is over: no longer first in line for one.
                self.check_first.lock().remove(&seed.info_hash);
            }
            if has_pieces || errored {
                // What was found of its files is used up: a later check (after an error) reads
                // as ever.
                self.paused_checks.lock().remove(&seed.info_hash);
                self.absent_files.lock().remove(&seed.info_hash);
            }
            let seeding = matches!(stats.state, TorrentStatsState::Live)
                && stats.finished
                && !handle.is_paused();
            obs.count_seeding(seed, seeding, now);
            crate::share::count_idle(
                seed,
                seed.seeding_secs.saturating_sub(seeding_before),
                seed.uploaded_total > up_before,
            );
            let live = matches!(stats.state, TorrentStatsState::Live) && !handle.is_paused();
            obs.note_running(live, now);
            let nothing_to_fetch = stats.rest.is_some_and(|rest| rest.missing_bytes == 0);
            let fetching = if seed.paused || errored || (has_pieces && stats.finished) {
                Fetching::Over
            } else if live && !nothing_to_fetch {
                Fetching::Going
            } else {
                Fetching::Held
            };
            obs.count_stall(seed, fetching, seed.downloaded_total > down_before, now);
            if check_done {
                // What was found of chosen files before (issue #42) is not newer than this.
                self.file_checks.forget(&seed.info_hash);
            }
            if check_done && read {
                telemetry.record_event(EventKind::CheckDone, Some(seed), "File check complete");
                self.journal_checked(&seed.info_hash, &stats);
            }
            if new_error {
                telemetry.record_event(
                    EventKind::TorrentError,
                    Some(seed),
                    stats.error.as_deref().unwrap_or("Torrent error"),
                );
            }
            for (tracker, error) in handle.take_tracker_failures() {
                let text = format!("{} · {}", host_of(&tracker), sanitize(&error));
                telemetry.record_event(EventKind::TrackerError, Some(seed), &text);
            }
            // Issue #21: a piece taken on trust failed before upload. Nothing of it was sent; the
            // download is checked again in full, once, at the end of this tick.
            let failures = handle.take_upload_check_failures();
            if !failures.is_empty() {
                for failure in failures.iter().take(3) {
                    let text = upload_failure_text(failure);
                    telemetry.record_event(EventKind::TorrentError, Some(seed), &text);
                }
                if seed.kind == Kind::Intake {
                    self.rechecks_due.lock().insert(seed.info_hash.clone());
                }
            }
            // Completed now: the first time this download has every chosen piece (a fast
            // download can finish between two looks, so not only after a look that saw it
            // unfinished).
            let completed = has_pieces
                && stats.finished
                && seed.kind == Kind::Intake
                && seed.finished_unix.is_none();
            changed |= self.placing_collected(
                seed,
                matches!(stats.state, TorrentStatsState::Live) && !unread,
                completed,
                &adding,
            );
            if completed && motw {
                self.motw_due(seed);
            }
            if has_pieces && stats.finished {
                // Every file is there, whatever was missing before.
                changed |= std::mem::take(&mut seed.fetch_again);
                changed |= seed.found_part.take().is_some();
                // Finished now, and by downloading: files that were there already (a torrent
                // added over them, a check of all of them) are no "Download complete".
                let just_done = seed.kind == Kind::Intake
                    && seed.finished_unix.is_none()
                    && seed.downloaded_total > 0;
                let mut queued = false;
                if seed.finished_unix.is_none() {
                    seed.finished_unix = Some(at_unix);
                    changed = true;
                    // Files kept apart (`Seed::split`) come into its folder then too. A folder
                    // pointed at by hand stays where it is.
                    let moves = (move_done_to && !seed.folder_by_hand)
                        || seed.final_folder.is_some()
                        || seed.split.is_some();
                    if seed.kind == Kind::Intake && moves {
                        seed.move_due = true;
                        seed.done_due = just_done;
                        // Reported done after the move (`report_done`), so what runs on
                        // completion finds the files where they stay.
                        self.waits_to_move(&seed.info_hash);
                        self.pending_moves.lock().push_back(PendingMove {
                            hash: seed.info_hash.clone(),
                            from: seed.folder.clone(),
                            finished_unix: at_unix,
                            done_event: just_done,
                        });
                        queued = true;
                    }
                } else if let Some(finished_unix) = seed.finished_unix
                    && (seed.final_folder.is_some() || seed.move_due || seed.split.is_some())
                    && self.final_move_due(&seed.info_hash, previous_finished.is_none())
                {
                    // Finished before the program stopped, and not moved yet; or its move
                    // failed and is tried again.
                    if seed.done_due {
                        self.waits_to_move(&seed.info_hash);
                    }
                    if motw && seed.move_due && previous_finished.is_none() {
                        // It waited for the move too.
                        self.motw_due(seed);
                    }
                    self.pending_moves.lock().push_back(PendingMove {
                        hash: seed.info_hash.clone(),
                        from: seed.folder.clone(),
                        finished_unix,
                        done_event: seed.done_due,
                    });
                }
                if just_done && !queued {
                    telemetry.record_event(
                        EventKind::DownloadDone,
                        Some(seed),
                        "Download complete",
                    );
                }
            } else if has_pieces {
                if seed.finished_unix.is_some()
                    && seed.kind == Kind::Intake
                    && let Some(meta) = metadata.get(&seed.info_hash)
                    && let Some(found) = again::not_its_files(seed, meta, &stats.file_progress)
                {
                    let text = format!("Files in {}: {}", found.folder.display(), found.summary());
                    telemetry.record_event(EventKind::CheckDone, Some(seed), &text);
                    seed.found_part = Some(found);
                    seed.forced = false;
                    seed.set_pause_reason(Some(PauseReason::Manual));
                }
                changed |= seed.finished_unix.take().is_some();
                (seed.move_due, seed.done_due) = (false, false);
                if seed.pause_reason == Some(PauseReason::Ratio) {
                    seed.set_pause_reason(None);
                    changed = true;
                }
            }
            let selected_bytes = selected_seed_bytes(seed, &metadata);
            changed |= telemetry.update_copy_marks(seed, selected_bytes, at_unix);
        }
        if kind == Kind::Air {
            let incoming = session.stats_snapshot().counters.incoming;
            telemetry.count_air(&mut store.air_hours, incoming, at_unix);
        }
        changed
    }

    async fn reconcile(&self, kind: Kind, session: Option<&Arc<Session>>) -> bool {
        let mut changed = false;
        let max_checking = {
            let max = self.store.lock().settings.behaviour.max_checking;
            max.clamp(1, crate::behaviour::MAX_CHECKING) as usize
        };
        // Not in the session yet: they take no place in the queue and are not started, and their
        // saved state stands until they are in (issue #11).
        let unloaded = match kind {
            Kind::Intake => self.unloaded(),
            Kind::Air => HashSet::new(),
        };
        let (pause, resume, superseed) = {
            // Taken before the store: downloads whose files are being moved right now.
            let moving: HashSet<String> = self.moving.lock().keys().cloned().collect();
            let mut store = self.store.lock();
            let max_active = store.settings.max_active_downloads;
            let max_seeds = store.settings.max_active_seeds;
            let session_paused = store.paused_sessions.contains(&kind);
            // Share limits, the overall queue cap and slow torrents (`share`).
            let settings = store.settings.clone();
            let share = &settings.share;
            let total_ok = |total: u32| share.max_active_torrents.is_none_or(|max| total < max);
            let mut watch = self.share_watch.lock();
            let now = Instant::now();
            let metadata = self.metadata.lock();
            let errors = self.seed_errors.lock();
            let mut telemetry = self.telemetry.lock();
            // Issue #37: the seeding places by what the swarm needs, when that is on.
            let rotates = kind == Kind::Intake && rotation::is_on(&settings);
            let kept = if rotates {
                rotation::kept_places(&store.seeds, &unloaded)
            } else {
                0
            };
            let mut seeds: Vec<_> = store
                .seeds
                .iter_mut()
                .filter(|seed| seed.kind == kind && !unloaded.contains(&seed.info_hash))
                .collect();
            // Downloads first: with a cap on all active torrents they get the places first.
            seeds.sort_by_key(|s| (s.finished_unix.is_some(), s.queue_pos));
            if kind == Kind::Intake {
                let tick = rotation::Tick {
                    settings: &settings,
                    session,
                    errors: &errors,
                    telemetry: &telemetry,
                    loaded: unloaded.is_empty(),
                    now,
                };
                seeds = self.rotate(seeds, &tick);
            }
            let mut holders = Vec::new();
            let mut occupied = 0;
            let mut seeding = 0;
            let mut total = 0u32;
            let mut pause = Vec::new();
            let mut resume = Vec::new();
            let mut superseed = Vec::new();
            for seed in seeds {
                let obs = telemetry.observed.get(&seed.info_hash);
                let errored =
                    errors.contains_key(&seed.info_hash) || obs.is_some_and(|o| o.errored);
                let seen_finished = obs.and_then(|o| o.finished);
                let before = seed.pause_reason;
                // A manual resume, force start or release by the disk guard only lifts
                // that hold. The session itself still has to be resumed.
                if session_paused && session_ctl::session_may_stop(seed) {
                    seed.set_pause_reason(Some(PauseReason::Session));
                }
                let held = matches!(
                    seed.pause_reason,
                    Some(
                        PauseReason::Manual
                            | PauseReason::Ratio
                            | PauseReason::DiskGuard
                            | PauseReason::Session
                    )
                );
                let selected_bytes = metadata
                    .get(&seed.info_hash)
                    .map_or(seed.total_bytes, |meta| {
                        meta.selected_bytes(seed.only_files.as_deref())
                    });
                let mut stopped = false;
                if before == Some(PauseReason::Ratio)
                    && seed.kind == Kind::Intake
                    && seed.finished_unix.is_some()
                    && !moving.contains(&seed.info_hash)
                {
                    // Stopped at its limits by a removing action that did not happen (it
                    // failed, the files were being moved, the program stopped first): again.
                    crate::share::retry_removal(&mut watch, seed, selected_bytes, &settings, now);
                }
                if !held && seed.finished_unix.is_some() {
                    let limits = crate::share::resolve(seed, &settings);
                    if let Some(hit) = crate::share::reached(seed, selected_bytes, &limits) {
                        use crate::share::ShareAction;
                        let text = match limits.action {
                            ShareAction::SuperSeed if seed.super_seeding => None,
                            ShareAction::SuperSeed => {
                                seed.super_seeding = true;
                                superseed.push(seed.info_hash.clone());
                                changed = true;
                                Some(format!("{} · super seeding on", hit.text()))
                            }
                            action => {
                                seed.set_pause_reason(Some(PauseReason::Ratio));
                                stopped = true;
                                let files = action == ShareAction::RemoveWithFiles;
                                if action != ShareAction::Stop {
                                    watch.queue_removal(&seed.info_hash, files, now);
                                }
                                Some(match action {
                                    ShareAction::Remove => format!("{} · removing", hit.text()),
                                    ShareAction::RemoveWithFiles => {
                                        format!("{} · removing with files", hit.text())
                                    }
                                    _ => hit.text().to_owned(),
                                })
                            }
                        };
                        if let Some(text) = text {
                            telemetry.record_event(EventKind::RatioReached, Some(seed), &text);
                        }
                    }
                }
                if seed.kind == Kind::Intake && !held && !stopped {
                    // Until this session has looked at the pieces (new session, recheck), the
                    // stored state stands: a finished download must not take a queue slot or
                    // wait in the queue just because it has not been checked again yet.
                    let finished = seen_finished.unwrap_or(seed.finished_unix.is_some());
                    // Running slower than the thresholds for a while: takes no place.
                    let rates = (before.is_none() && share.skip_slow)
                        .then(|| live_rates(session, &seed.info_hash))
                        .flatten();
                    let slow = watch.slow(
                        &seed.info_hash,
                        rates.is_some(),
                        rates.unwrap_or_default(),
                        share,
                        now,
                    );
                    if errored || seed.forced || slow {
                        // A forced one ignores the queues and takes no place in them.
                        seed.set_pause_reason(None);
                    } else if !finished {
                        if occupied < max_active && total_ok(total) {
                            occupied += 1;
                            total += 1;
                            seed.set_pause_reason(None);
                        } else {
                            seed.set_pause_reason(Some(PauseReason::Queue));
                        }
                    } else if max_seeds.is_none_or(|max| seeding + kept < max)
                        && total_ok(total + kept)
                    {
                        // Finished and under its limits: seeds while there is a place.
                        seeding += 1;
                        total += 1;
                        if rotates {
                            holders.push(seed.info_hash.clone());
                        }
                        seed.set_pause_reason(None);
                    } else {
                        seed.set_pause_reason(Some(PauseReason::Queue));
                    }
                } else {
                    watch.forget(&seed.info_hash);
                }
                changed |= before != seed.pause_reason;
                if let Some(handle) = torrent_handle(session, &seed.info_hash) {
                    if seed.paused && !handle.is_paused() && !errored {
                        pause.push((seed.clone(), handle));
                    } else if !seed.paused && handle.is_paused() && !errored {
                        resume.push((seed.clone(), handle));
                    }
                }
            }
            if rotates {
                let holders = holders.iter().map(String::as_str);
                self.rotation.lock().ranks.settle(holders, now);
            }
            (pause, resume, superseed)
        };
        for hash in superseed {
            if let Some(handle) = torrent_handle(session, &hash) {
                handle.set_super_seeding(true);
            }
        }
        if let Some(session) = session {
            for (seed, handle) in pause {
                if let Err(e) = asked::pause_handle(session, &handle).await {
                    self.record_fault(&seed, e.context("Could not pause torrent"));
                }
            }
            let mut resume = self.queue_checks(kind, session, resume, max_checking);
            // Issue #50: what the user has just started goes first. While another command waits,
            // one more is started and the others are left to the next look, a second later: on a
            // busy disk each takes long.
            let wanted = |seed: &Seed| self.asked.is(&seed.info_hash, Asked::Start);
            resume.sort_by_key(|(seed, _)| !wanted(seed));
            let mut one_more = true;
            for (seed, handle) in resume {
                if self.asked.is(&seed.info_hash, Asked::Pause) {
                    continue;
                }
                if self.asked.somebody_waits()
                    && !wanted(&seed)
                    && matches!(handle.stats().state, TorrentStatsState::Paused)
                    && !std::mem::take(&mut one_more)
                {
                    continue;
                }
                // One waiting for its check was looked at as it came into the session; it may have
                // waited for long when the user starts it.
                if kind == Kind::Intake
                    && seed.finished_unix.is_some()
                    && (matches!(handle.stats().state, TorrentStatsState::Paused)
                        || self.check_first.lock().contains(&seed.info_hash))
                    && let Ok(meta) = self.metainfo(&seed.info_hash)
                    && let Err(e) = paths::ensure_files_in_place(&seed, &meta)
                {
                    self.record_fault(&seed, e);
                    continue;
                }
                if matches!(handle.stats().state, TorrentStatsState::Initializing { .. }) {
                    self.telemetry
                        .lock()
                        .observed
                        .entry(seed.info_hash.clone())
                        .or_default()
                        .checking = true;
                }
                if let Err(e) = session.unpause(&handle).await {
                    self.record_fault(&seed, e.context("Could not start torrent"));
                }
            }
        }
        changed
    }

    /// The user asked for these torrents: their check (when they wait for one) comes next.
    fn check_soon(&self, hash: &str) {
        self.check_first.lock().insert(hash.to_owned());
    }

    fn publish(&self) {
        // Periodic and user-triggered publishes share the upload samples.
        let mut samples = self.peer_upload_samples.lock();
        let previous = std::mem::take(&mut *samples);
        let snap = self.build_snapshot(&previous, &mut samples);
        self.snap_tx.send_replace(Arc::new(snap));
    }

    fn build_snapshot(
        &self,
        previous: &PeerUploadSamples,
        samples: &mut PeerUploadSamples,
    ) -> Snapshot {
        let (link, intake_link, sessions, up_since_unix, intake_up_since_unix) = {
            let v = self.view.lock();
            (
                v.link.clone(),
                v.intake_link.clone(),
                v.sessions.clone(),
                v.air_up_since_unix,
                v.intake_up_since_unix,
            )
        };
        let now = SystemTime::now();
        let at_unix = now
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        // Before the list: a torrent whose event is counted here is in the rows below.
        let events_rev = self.telemetry.lock().events_rev();
        let (seeds, settings, air_hours) = {
            let store = self.store.lock();
            (
                store.seeds.clone(),
                store.settings.clone(),
                store.air_hours.aligned(at_unix),
            )
        };
        let air_reach = AirReach {
            incoming: sessions
                .air
                .as_ref()
                .map_or(0, |s| s.stats_snapshot().counters.incoming),
            private_address: matches!(&link, Link::Up { adapter, .. }
                if adapter.ipv4.is_some_and(private_address)),
            up_since_unix,
            hours: air_hours,
        };
        let intake_reach = IntakeReach {
            incoming: sessions
                .intake
                .as_ref()
                .map_or(0, |s| s.stats_snapshot().counters.incoming),
            up_since_unix: intake_up_since_unix,
        };
        let running: HashMap<String, u64> = {
            let now = Instant::now();
            let telemetry = self.telemetry.lock();
            let secs = |(hash, obs): (&String, &Observation)| (hash.clone(), obs.running_secs(now));
            telemetry.observed.iter().map(secs).collect()
        };
        // Moving with how far it is, or only waiting for its turn.
        let moves: HashMap<String, Option<f32>> = {
            let moving = self.moving.lock();
            let shares = self.move_shares.lock();
            let of = |(hash, share): (&String, &Arc<moves::MoveShare>)| {
                let fraction = moving.contains_key(hash).then(|| share.fraction());
                (hash.clone(), fraction)
            };
            shares.iter().map(of).collect()
        };
        let metadata = self.metadata.lock().clone();
        let errors = self.seed_errors.lock().clone();
        let verifying = self.verifying.lock().clone();
        let unloaded = self.unloaded();
        let asked = self.asked.all();
        let mut rows = Vec::with_capacity(seeds.len());
        let mut total_up_speed_bps = 0u64;
        let mut total_down_speed_bps = 0u64;
        let mut tab_speeds = [(0u64, 0u64); 2];
        for seed in &seeds {
            let session = sessions.get(seed.kind);
            let pause_state = match seed.pause_reason {
                Some(PauseReason::Manual | PauseReason::DiskGuard | PauseReason::Session) => {
                    Some(SeedState::Paused)
                }
                Some(PauseReason::Queue) => Some(SeedState::Queued),
                Some(PauseReason::Ratio) => Some(SeedState::Done),
                None => None,
            };
            let selected_bytes = selected_seed_bytes(seed, &metadata);
            let limits = crate::share::resolve(seed, &settings);
            let mut row = TorrentRow {
                info_hash: seed.info_hash.clone(),
                name: seed.shown_name().to_owned(),
                original_name: seed.name.clone(),
                display_name: seed.display_name.clone(),
                up_limit_kib: seed.up_limit_kib,
                down_limit_kib: seed.down_limit_kib,
                peer_limit: seed.peer_limit,
                seed_time_limit_mins: limits.seed_time_mins,
                seeding_secs: seed.seeding_secs,
                forced: seed.forced,
                asked: asked.get(&seed.info_hash).map(|(_, what)| *what),
                category: seed.category.clone(),
                tags: seed.tags.clone(),
                kind: seed.kind,
                state: match seed.kind {
                    Kind::Air => pause_state.clone().unwrap_or(SeedState::WaitingAdapter),
                    // Its session runs and takes the list in steps: this one's turn comes.
                    Kind::Intake if unloaded.contains(&seed.info_hash) => {
                        load::unloaded_state(seed)
                    }
                    Kind::Intake => pause_state.clone().unwrap_or(SeedState::WaitingNetwork),
                },
                total_bytes: seed.total_bytes,
                selected_bytes,
                progress_bytes: if seed.finished_unix.is_some() {
                    selected_bytes
                } else {
                    0
                },
                uploaded_bytes: seed.uploaded_total,
                downloaded_bytes: seed.downloaded_total,
                added_unix: seed.added_unix,
                folder: seed.folder.clone(),
                root: match metadata.get(&seed.info_hash) {
                    Some(meta) => seed.root_name(meta.multi_file),
                    // Its files are not read yet: a record that keeps its root says it, and an
                    // older one has its own folder when that is named like the torrent.
                    None if seed.root.is_some() => seed.root_name(true),
                    None => seed
                        .folder
                        .file_name()
                        .filter(|n| n.to_string_lossy().eq_ignore_ascii_case(&seed.name)),
                }
                .map(|n| n.to_string_lossy().into_owned()),
                finished: seed.finished_unix.is_some(),
                finished_unix: seed.finished_unix,
                first_copy_unix: seed.first_copy_unix,
                copy_marks: seed.copy_marks.clone(),
                up_hours: seed.up_hours.aligned(at_unix).to_vec(),
                ratio_limit: limits.ratio,
                pause_reason: seed.pause_reason,
                paused_with_all: seed.paused_with_all,
                super_seeding: seed.super_seeding,
                web_seeds: match (&seed.web_seeds, &seed.http_seeds) {
                    (Some(web), Some(http)) => {
                        u32::try_from(web.len() + http.len()).unwrap_or(u32::MAX)
                    }
                    _ => metadata
                        .get(&seed.info_hash)
                        .map_or(0, |meta| meta.web_seeds),
                },
                sequential: seed.sequential,
                first_last_pieces: seed.first_last_pieces,
                final_folder: seed.final_folder.clone(),
                apart_folder: seed.split.as_ref().map(|s| s.folder.clone()),
                note: self.file_move_note(&seed.info_hash).map(|note| sanitize(&note)),
                share: seed.share_limits(),
                inactive_limit_mins: limits.inactive_mins,
                idle_secs: seed.share.idle_secs,
                stalled_secs: seed.stalled_secs,
                share_action: limits.action,
                share_from: limits.from,
                limits_hit: if seed.finished_unix.is_some() {
                    crate::share::Given::of(seed, selected_bytes).hits(&limits)
                } else {
                    Default::default()
                },
                auto_tmm: seed.auto_tmm,
                folder_by_hand: seed.folder_by_hand,
                found_part: seed.found_part.clone(),
                info_hash_v2: metadata
                    .get(&seed.info_hash)
                    .and_then(|meta| meta.info_hash_v2.clone()),
                private: metadata.get(&seed.info_hash).is_some_and(|meta| meta.private),
                ..TorrentRow::default()
            };
            if let Some(handle) = torrent_handle(session, &seed.info_hash) {
                let stats = handle.stats();
                row.running_secs = running.get(&seed.info_hash).copied().unwrap_or(0);
                let rest = rest::row(&stats);
                row.rest = rest.as_ref().map(|(row, _)| *row);
                row.state = match stats.state {
                    TorrentStatsState::Error => SeedState::Error,
                    state => pause_state.unwrap_or_else(|| match state {
                        // Not paused by anyone: it waits for one of the few checks at once.
                        TorrentStatsState::Initializing { paused: true } => SeedState::CheckWaiting,
                        TorrentStatsState::Paused => SeedState::Paused,
                        TorrentStatsState::Initializing { paused: false } => SeedState::Checking {
                            fraction: if stats.total_bytes == 0 {
                                0.0
                            } else {
                                (stats.progress_bytes as f32 / stats.total_bytes as f32).min(1.0)
                            },
                        },
                        TorrentStatsState::Live if stats.finished => SeedState::Seeding,
                        TorrentStatsState::Live => {
                            rest.map_or(SeedState::Downloading, |(_, state)| state)
                        }
                        TorrentStatsState::Error => SeedState::Error,
                    }),
                };
                if matches!(
                    stats.state,
                    TorrentStatsState::Live | TorrentStatsState::Paused
                ) {
                    row.finished = stats.finished;
                    row.progress_bytes = match &seed.only_files {
                        Some(files) => files
                            .iter()
                            .filter_map(|&i| stats.file_progress.get(i))
                            .sum(),
                        None => stats.file_progress.iter().sum::<u64>().min(selected_bytes),
                    };
                }
                row.error = stats.error.as_deref().map(sanitize);
                // Issue #9: the file the check reads now. One paused midway keeps its row (the
                // window says the check stopped); one paused before it read anything has none.
                let paused = checking::held(stats.state, seed.pause_reason.is_some());
                let meta = metadata.get(&seed.info_hash);
                let files = meta.map(|m| &m.files[..]).unwrap_or_default();
                row.check = stats
                    .check
                    .as_ref()
                    .filter(|c| checking::shows_check(c, paused))
                    .map(|c| checking::check_row(c, files))
                    .or_else(|| rest::check_row(&stats, files));
                // By its own name, not the one of what is kept of it (issue #34).
                if let Some(file) = row.check.as_mut().and_then(|c| c.file.as_mut())
                    && let Some(gone) = meta.and_then(|m| m.deleted.get(&file.index))
                {
                    file.path.clone_from(&gone.path);
                }
                if let Some(live) = &stats.live {
                    row.up_speed_bps = live.upload_speed.as_bytes();
                    row.down_speed_bps = live.download_speed.as_bytes();
                    row.eta_secs = live.time_remaining.as_ref().map(|eta| eta.as_secs());
                    row.peers_connected = live.snapshot.peer_stats.live;
                    if !seed.paused {
                        row.peers = snapshot_peers(&handle, previous, samples);
                    }
                    if let Some(l) = handle.live() {
                        let copies = l.piece_availability();
                        row.availability = crate::peer_facts::distributed_copies(&copies);
                        row.lone_pieces = handle.pieces_without_a_source(&copies).ok();
                    }
                }
                for t in handle.tracker_statuses() {
                    row.trackers.push(TrackerRow {
                        host: host_of(&t.url),
                        seeders: t.seeders,
                        leechers: t.leechers,
                        last_ok_secs: t
                            .last_ok
                            .and_then(|ok| now.duration_since(ok).ok())
                            .map(|d| d.as_secs()),
                        next_announce_secs: next_announce_secs(&t, now),
                        error: t.error.as_deref().map(sanitize),
                        contacted: t.last_attempt.is_some(),
                        updating: t.request.strong_count() > 0,
                        warning: t.warning.as_deref().map(sanitize),
                    });
                }
                row.seeders = row.trackers.iter().filter_map(|t| t.seeders).max();
                row.leechers = row.trackers.iter().filter_map(|t| t.leechers).max();
            }
            match moves.get(&seed.info_hash) {
                Some(&Some(fraction)) => row.state = SeedState::Moving { fraction },
                waits => row.move_waits = waits.is_some(),
            }
            // Its files are checked in a folder pointed at by hand (`relocate.rs`), out of its
            // session: the check's own state.
            if let Some(job) = verifying.get(&seed.info_hash) {
                row.state = SeedState::Checking {
                    fraction: job.fraction(),
                };
                row.check = Some(checking::check_row(&job.check.stats(), &job.files));
                row.error = None;
            }
            row.file_check = self.file_checks.row(&seed.info_hash);
            if let Some(error) = errors.get(&seed.info_hash)
                && (seed.kind == Kind::Air || session.is_some())
            {
                row.state = SeedState::Error;
                row.error = Some(error.clone());
            }
            if seed.kind == Kind::Intake && !row.finished {
                row.queue_pos = Some(seed.queue_pos);
            }
            total_up_speed_bps = total_up_speed_bps.saturating_add(row.up_speed_bps);
            total_down_speed_bps = total_down_speed_bps.saturating_add(row.down_speed_bps);
            let (up, down) = &mut tab_speeds[usize::from(seed.kind == Kind::Intake)];
            *up = up.saturating_add(row.up_speed_bps);
            *down = down.saturating_add(row.down_speed_bps);
            rows.push(row);
        }
        let directs = {
            let held = self.store.lock().paused_sessions.contains(&Kind::Intake);
            self.direct_rows(sessions.intake.is_some(), held)
        };
        for row in &directs {
            total_down_speed_bps = total_down_speed_bps.saturating_add(row.down_speed_bps);
            tab_speeds[1].1 = tab_speeds[1].1.saturating_add(row.down_speed_bps);
        }
        let [air, intake] = tab_speeds.map(|(up, down)| up.max(down));
        if air.max(intake) > 0 {
            let local = chrono::DateTime::<chrono::Local>::from(now);
            let mut store = self.store.lock();
            let day = store
                .daily
                .entry(local.format("%Y-%m-%d").to_string())
                .or_default();
            let bytes_per_sec = air.max(intake);
            if day
                .peak
                .is_none_or(|peak| bytes_per_sec > peak.bytes_per_sec)
            {
                day.peak = Some(DayPeak {
                    bytes_per_sec,
                    at_unix: local.timestamp().max(0) as u64,
                    kind: if air >= intake {
                        Kind::Air
                    } else {
                        Kind::Intake
                    },
                });
            }
            store.trim_daily();
        }
        // Of the torrents: a file from a link needs no loading and no check.
        let startup = self.startup(&intake_link, &rows);
        rows.extend(directs);
        let telemetry = self.telemetry.lock();
        Snapshot {
            link,
            intake_link,
            air_reach,
            intake_reach,
            torrents: rows,
            total_up_speed_bps,
            total_down_speed_bps,
            updated: now,
            notice: self.notice.lock().clone(),
            settings,
            events_rev,
            sample: telemetry.sample(),
            blocklist_count: self
                .blocklist
                .lock()
                .as_ref()
                .map_or(0, |(_, list)| list.len()),
            startup,
        }
    }
}

fn network_unavailable(kind: Kind) -> &'static str {
    match kind {
        Kind::Air => "Adapter unavailable",
        Kind::Intake => "The download session is unavailable",
    }
}

fn torrent_handle(session: Option<&Arc<Session>>, hash: &str) -> Option<Arc<ManagedTorrent>> {
    session?.get(TorrentIdOrHash::Hash(hash.parse().ok()?))
}

/// (upload, download) bytes per second of a live torrent; None when it is not live.
fn live_rates(session: Option<&Arc<Session>>, hash: &str) -> Option<(u64, u64)> {
    let stats = torrent_handle(session, hash)?.stats();
    let live = stats.live.as_ref()?;
    Some((live.upload_speed.as_bytes(), live.download_speed.as_bytes()))
}

fn read_seed_metainfo(seed: &Seed) -> anyhow::Result<(Bytes, Metainfo)> {
    let bytes = std::fs::read(&seed.torrent_file)
        .with_context(|| format!("File not found: {}", seed.torrent_file.display()))?;
    with_names(seed, bytes.into())
}

/// The .torrent of `seed` with the names its record gives the files.
fn with_names(seed: &Seed, bytes: Bytes) -> anyhow::Result<(Bytes, Metainfo)> {
    let mut meta = Metainfo::parse_with(&bytes, seed.name_rules())?;
    ensure!(
        meta.info_hash == seed.info_hash,
        "Saved .torrent file does not match the record"
    );
    crate::disk::apply_renames(&mut meta, &seed.renames);
    crate::disk::apply_deleted(&mut meta, &seed.deleted_files);
    meta.endings = seed.endings();
    Ok((bytes, meta))
}

fn kib_to_bps(kib: Option<u32>) -> Option<NonZeroU32> {
    // The limiter hands out whole 16 KiB blocks: a smaller budget would stall every transfer.
    kib.filter(|&k| k > 0)
        .and_then(|k| NonZeroU32::new(k.max(16).saturating_mul(1024)))
}

fn validate_ratio(limit: Option<f32>) -> anyhow::Result<()> {
    ensure!(
        limit.is_none_or(|r| r.is_finite() && r >= 0.0),
        "The ratio limit must be a finite, non-negative number"
    );
    Ok(())
}

fn selected_seed_bytes(seed: &Seed, metadata: &HashMap<String, Arc<Metainfo>>) -> u64 {
    metadata
        .get(&seed.info_hash)
        .map_or(seed.total_bytes, |meta| {
            meta.selected_bytes(seed.only_files.as_deref())
        })
}

/// The torrent is due for its share limit action (`share`).
fn seed_limit_reached(seed: &Seed, selected_bytes: u64, settings: &EngineSettings) -> bool {
    crate::share::reached(seed, selected_bytes, &crate::share::resolve(seed, settings)).is_some()
}

/// The torrent's speed limits for the library: its own, else its category's.
fn torrent_limits(seed: &Seed, settings: &EngineSettings) -> LimitsConfig {
    let (up, down) = crate::category::speed_limits(seed, settings);
    LimitsConfig {
        upload_bps: kib_to_bps(up),
        download_bps: kib_to_bps(down),
    }
}

fn next_announce_secs(tracker: &TrackerStatus, now: SystemTime) -> Option<u64> {
    if tracker.error.is_some() {
        return None;
    }
    let interval = tracker.interval?;
    let remaining = match now.duration_since(tracker.last_ok?) {
        Ok(elapsed) => interval.saturating_sub(elapsed),
        Err(until_last_ok) => interval.saturating_add(until_last_ok.duration()),
    };
    Some(remaining.as_secs())
}

fn private_address(ip: Ipv4Addr) -> bool {
    let [a, b, _, _] = ip.octets();
    ip.is_private() || ip.is_link_local() || (a == 100 && (64..=127).contains(&b))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::UNIX_EPOCH;

    #[test]
    fn failed_moves_wait_longer_each_time() {
        let mins = |n| move_retry_delay(n).as_secs() / 60;
        assert_eq!([mins(1), mins(2), mins(3), mins(4)], [5, 10, 20, 40]);
        assert_eq!(mins(8), 360);
        assert_eq!(mins(u32::MAX), 360);
    }

    #[tokio::test]
    async fn legacy_snapshot_backfills_copy_marks_without_events() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("seeds.json");
        std::fs::write(
            &path,
            r#"{"seeds":[{"info_hash":"legacy","name":"Legacy","total_bytes":100,"folder":"data",
                "torrent_file":"missing.torrent","added_unix":1,"uploaded_total":550,"paused":false,
                "first_copy_unix":42}]}"#,
        )
        .unwrap();
        let store = Store::load(path.clone()).unwrap();
        assert!(store.seeds[0].copy_marks.is_empty());
        assert_eq!(store.seeds[0].copy_marks_since, None);
        let config = Config {
            data_dir: Some(dir.path().into()),
            ..Config::default()
        };
        let probe = Arc::new(crate::SystemProbe::new(config.interface.clone()));
        let engine =
            Engine::start_offline(config, probe, tokio::runtime::Handle::current()).unwrap();
        let snapshot = engine.snapshot();
        let row = &snapshot.torrents[0];
        let expected = [
            crate::store::CopyMark {
                copies: 1,
                at_unix: Some(42),
            },
            crate::store::CopyMark {
                copies: 2,
                at_unix: None,
            },
            crate::store::CopyMark {
                copies: 5,
                at_unix: None,
            },
        ];
        assert_eq!(row.copy_marks, expected);
        assert_eq!(row.up_hours, [0; 24]);
        assert!(engine.events().is_empty());

        engine.shared.save().await.unwrap();
        let store = Store::load(path).unwrap();
        assert_eq!(store.seeds[0].copy_marks, expected);
        assert!(store.seeds[0].copy_marks_since.is_some());
    }

    /// A starting session holds `op_lock` while it attaches its list, minutes on thousands of
    /// torrents. The once-a-second look must not wait for it: it stood in the loop that
    /// publishes, and the window and the Web API saw nothing new all that time (issue #11).
    #[tokio::test]
    async fn the_look_does_not_wait_for_a_long_start() {
        let dir = tempfile::tempdir().unwrap();
        let config = Config {
            data_dir: Some(dir.path().into()),
            ..Config::default()
        };
        let probe = Arc::new(crate::SystemProbe::new(config.interface.clone()));
        let engine =
            Engine::start_offline(config, probe, tokio::runtime::Handle::current()).unwrap();
        let sh = engine.shared.clone();
        let _start = sh.op_lock.lock().await;
        sh.wait_for_load((0..3163).map(|i| i.to_string()).collect());
        for i in 0..7 {
            sh.loaded(&i.to_string());
        }
        tokio::time::timeout(Duration::from_secs(5), sh.tick())
            .await
            .expect("the look waited for the start");
        let startup = engine.snapshot().startup.clone().unwrap();
        assert_eq!((startup.step, startup.done, startup.total), (StartupStep::Loading, 7, 3163));
    }

    /// A download its session has not taken yet says so ("Waiting to load"), unless the user
    /// stopped it or it reached its limits; it takes no place in the queue, and the queue does
    /// not touch its saved state (issues #11, #12).
    #[tokio::test]
    async fn a_download_not_loaded_yet_waits_apart_from_the_queue() {
        let dir = tempfile::tempdir().unwrap();
        let config = Config {
            data_dir: Some(dir.path().into()),
            ..Config::default()
        };
        {
            let mut store = Store::load(config.data_dir().join("seeds.json")).unwrap();
            for (i, reason) in [
                None,
                Some(PauseReason::Queue),
                Some(PauseReason::Manual),
                Some(PauseReason::Ratio),
                None,
            ]
            .into_iter()
            .enumerate()
            {
                let mut seed = Seed {
                    info_hash: format!("{i:040}"),
                    name: format!("Pack {i}"),
                    folder: dir.path().join("downloads"),
                    torrent_file: dir.path().join("missing.torrent"),
                    kind: Kind::Intake,
                    queue_pos: i as u32,
                    finished_unix: (reason == Some(PauseReason::Ratio)).then_some(5),
                    ..Default::default()
                };
                seed.set_pause_reason(reason);
                store.seeds.push(seed);
            }
            store.settings.max_active_downloads = 1;
            store.save().unwrap();
        }
        let probe = Arc::new(crate::SystemProbe::new(config.interface.clone()));
        let engine =
            Engine::start_offline(config, probe, tokio::runtime::Handle::current()).unwrap();
        let sh = engine.shared.clone();
        let hash = |i: usize| format!("{i:040}");
        sh.wait_for_load((0..4).map(hash).collect());
        sh.publish();
        let states = |engine: &Engine| -> Vec<SeedState> {
            engine.snapshot().torrents.iter().map(|r| r.state.clone()).collect()
        };
        use SeedState as S;
        assert_eq!(
            states(&engine),
            [S::LoadWaiting, S::LoadWaiting, S::Paused, S::Done, S::WaitingNetwork]
        );
        // The one place of the queue goes to the only download loaded, the last one.
        sh.reconcile(Kind::Intake, None).await;
        let reasons = |sh: &Shared| -> Vec<Option<PauseReason>> {
            sh.store.lock().seeds.iter().map(|s| s.pause_reason).collect()
        };
        assert_eq!(
            reasons(&sh),
            [
                None,
                Some(PauseReason::Queue),
                Some(PauseReason::Manual),
                Some(PauseReason::Ratio),
                None
            ]
        );
        sh.publish();
        assert_eq!(states(&engine)[..2], [S::LoadWaiting, S::LoadWaiting]);
        // Loaded (or gone), it waits no more; a stop of the session ends the wait of the rest.
        sh.loaded(&hash(0));
        sh.reconcile(Kind::Intake, None).await;
        assert_eq!(reasons(&sh)[0], None, "first in the queue, it takes the place");
        assert_eq!(reasons(&sh)[4], Some(PauseReason::Queue));
        sh.end_load();
        sh.publish();
        assert_eq!(states(&engine)[1], S::Queued);
    }

    /// Versions up to 2.3 marked no milestone past a thousand: the first start of a newer one
    /// marks what was passed long ago, and tells nobody of it as news.
    #[tokio::test]
    async fn milestones_passed_before_they_were_marked_are_no_news() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("seeds.json"),
            r#"{"seeds":[{"info_hash":"old","name":"Old","total_bytes":100,"folder":"data",
                "torrent_file":"missing.torrent","added_unix":1,"uploaded_total":530000,
                "paused":false,"first_copy_unix":42,"copy_marks_since":1,
                "copy_marks":[{"copies":500,"at_unix":50},{"copies":1000,"at_unix":60}]}]}"#,
        )
        .unwrap();
        let config = Config {
            data_dir: Some(dir.path().into()),
            ..Config::default()
        };
        let probe = Arc::new(crate::SystemProbe::new(config.interface.clone()));
        let engine =
            Engine::start_offline(config, probe, tokio::runtime::Handle::current()).unwrap();
        let marks: Vec<_> = engine.snapshot().torrents[0]
            .copy_marks
            .iter()
            .map(|m| (m.copies, m.at_unix))
            .collect();
        assert_eq!(
            marks,
            [(500, Some(50)), (1000, Some(60)), (2000, None), (5000, None)]
        );
        assert!(engine.events().is_empty());
    }

    #[test]
    fn next_announce_is_estimated_from_the_last_success() {
        let last_ok = UNIX_EPOCH + Duration::from_secs(100);
        let mut tracker = TrackerStatus {
            last_ok: Some(last_ok),
            interval: Some(Duration::from_secs(60)),
            ..Default::default()
        };
        let now = last_ok + Duration::from_secs(25);
        assert_eq!(next_announce_secs(&tracker, now), Some(35));
        assert_eq!(
            next_announce_secs(&tracker, last_ok + Duration::from_secs(61)),
            Some(0)
        );
        tracker.error = Some("timeout".to_owned());
        assert_eq!(next_announce_secs(&tracker, now), None);
        tracker.error = None;
        tracker.interval = None;
        assert_eq!(next_announce_secs(&tracker, now), None);
        tracker.interval = Some(Duration::from_secs(60));
        tracker.last_ok = None;
        assert_eq!(next_announce_secs(&tracker, now), None);
    }

    #[test]
    fn limits_in_kib_become_bytes_per_second() {
        assert_eq!(kib_to_bps(None), None);
        assert_eq!(kib_to_bps(Some(0)), None);
        assert_eq!(kib_to_bps(Some(1)), NonZeroU32::new(16 * 1024));
        assert_eq!(kib_to_bps(Some(256)), NonZeroU32::new(256 * 1024));
    }
}
