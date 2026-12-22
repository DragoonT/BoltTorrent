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

#[derive(Clone, Copy)]
struct PeerUploadSample {
    uploaded_bytes: u64,
    at: Instant,
}

type PeerUploadSamples = HashMap<(Id20, String), PeerUploadSample>;

#[derive(Clone, Copy)]
struct PeerTrafficSample {
    downloaded_bytes: u64,
    uploaded_bytes: u64,
    at: Instant,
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

    pub fn set_only_files(
        &self,
        hash: &str,
        files: Vec<usize>,
    ) -> impl Future<Output = anyhow::Result<()>> + Send + 'static + use<> {
        let sh = self.shared.clone();
        let hash = hash.to_owned();
        self.on_rt(async move { sh.set_only_files(&hash, files).await })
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

    /// Every peer the torrent knows in this session, connected or not.
    pub fn peers(&self, hash: &str) -> anyhow::Result<Vec<PeerDetail>> {
        let kind = self.shared.seed(hash)?.kind;
        let live = torrent_handle(self.shared.session(kind).as_ref(), hash).and_then(|h| h.live());
        let Some(live) = live else {
            return Ok(Vec::new());
        };
        let meta = self.shared.metainfo(hash).ok();
        Ok(self.shared.peer_details(&live, meta.as_deref()))
    }

    /// How many connected peers have each piece of a running torrent; empty while it is not
    /// running.
    pub fn piece_availability(&self, hash: &str) -> anyhow::Result<Vec<u32>> {
        let kind = self.shared.seed(hash)?.kind;
        Ok(torrent_handle(self.shared.session(kind).as_ref(), hash)
            .and_then(|h| h.live())
            .map(|live| live.piece_availability())
            .unwrap_or_default())
    }

    /// The torrent's HTTP sources, BEP 19 web seeds and BEP 17 HTTP seeds in one list: the
    /// ones set from the window, else the .torrent's (a magnet's `ws=` are kept in it).
    pub fn web_seeds(&self, hash: &str) -> anyhow::Result<Vec<crate::web_seeds::HttpSource>> {
        let seed = self.shared.seed(hash)?;
        // In a session the torrent's own lists are the ones it uses (a magnet's ws= too, before
        // its metadata is known).
        if let Some(h) = torrent_handle(self.shared.session(seed.kind).as_ref(), hash) {
            let text = |l: Vec<url::Url>| l.into_iter().map(String::from).collect::<Vec<_>>();
            return Ok(crate::web_seeds::join(
                &text(h.web_seeds()),
                &text(h.http_seeds()),
            ));
        }
        let meta = if seed.web_seeds.is_none() || seed.http_seeds.is_none() {
            self.shared.metainfo(hash).ok()
        } else {
            None
        };
        let web = match (&seed.web_seeds, &meta) {
            (Some(list), _) => list.clone(),
            (None, Some(m)) => m.web_seed_urls.clone(),
            (None, None) => Vec::new(),
        };
        let http = match (&seed.http_seeds, &meta) {
            (Some(list), _) => list.clone(),
            (None, Some(m)) => m.http_seed_urls.clone(),
            (None, None) => Vec::new(),
        };
        Ok(crate::web_seeds::join(&web, &http))
    }

    /// Replaces the web seeds of an Intake torrent (Air never uses web seeds: they are HTTP
    /// outside the adapter). A running torrent restarts to take them.
    pub fn set_web_seeds(
        &self,
        hash: &str,
        urls: Vec<crate::web_seeds::HttpSource>,
    ) -> impl Future<Output = anyhow::Result<()>> + Send + 'static + use<> {
        let sh = self.shared.clone();
        let hash = hash.to_owned();
        self.on_rt(async move { sh.set_web_seeds(&hash, urls).await })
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

    /// Connects the torrent to these peers using its session.
    /// Returns how many were new to it.
    pub fn add_peers(
        &self,
        hash: &str,
        peers: Vec<SocketAddr>,
    ) -> impl Future<Output = anyhow::Result<usize>> + Send + 'static + use<> {
        let sh = self.shared.clone();
        let hash = hash.to_owned();
        self.on_rt(async move {
            let kind = sh.seed(&hash)?.kind;
            let session = sh.require_session(kind)?;
            let live = torrent_handle(Some(&session), &hash)
                .with_context(|| sh.not_open(&hash))?
                .live()
                .context("Torrent is not running")?;
            let mut added = 0;
            for addr in peers {
                if addr.port() == 0 || addr.ip().is_unspecified() {
                    continue;
                }
                if live
                    .add_peer_if_not_seen(addr)
                    .map_err(|e| anyhow!("Torrent is not running: {e}"))?
                {
                    added += 1;
                }
            }
            Ok(added)
        })
    }

    /// Our copy of the torrent's .torrent file.
    pub fn torrent_file(&self, hash: &str) -> anyhow::Result<PathBuf> {
        let seed = self.shared.seed(hash)?;
        ensure!(
            seed.torrent_file.is_file(),
            "File not found: {}",
            seed.torrent_file.display()
        );
        Ok(seed.torrent_file)
    }

    /// Reads a file of the torrent while it is open in the session (Air or Intake). For a
    /// download the pieces under the read position are fetched first; a read waits for a piece
    /// that is not there yet (forever while the download is paused or its session is stopped).
    /// Returns the stream and the file's length.
    pub fn stream(&self, hash: &str, file_index: usize) -> anyhow::Result<(FileStream, u64)> {
        let seed = self.shared.seed(hash)?;
        let meta = self.shared.metainfo(hash)?;
        let file = meta
            .files
            .iter()
            .find(|f| f.index == file_index)
            .context("File not found in torrent")?;
        let session = self.shared.require_session(seed.kind)?;
        let handle =
            torrent_handle(Some(&session), hash).with_context(|| self.shared.not_open(hash))?;
        let stats = handle.stats();
        if handle.unread_files().get(file_index).is_some_and(|unread| *unread > 0) {
            // A read of it waits for the check of the file (issue #32): that comes first now.
            self.shared.check_soon(hash);
        }
        match stats.state {
            TorrentStatsState::Initializing { .. } => bail!("Torrent is still being checked"),
            TorrentStatsState::Error => bail!("Torrent is in an error state"),
            TorrentStatsState::Live | TorrentStatsState::Paused => {}
        }
        if seed.kind == Kind::Intake
            && seed
                .only_files
                .as_ref()
                .is_some_and(|files| !files.contains(&file_index))
        {
            // A file left out of the download is never fetched: reading it would wait forever.
            ensure!(
                stats.file_progress.get(file_index) == Some(&file.length),
                "File is not selected for download"
            );
        }
        let stream = handle
            .stream_now(file_index)
            .map_err(|e| anyhow!("Could not open file: {e:#}"))?;
        Ok((stream, file.length))
    }

    pub fn history(&self, span: ChartSpan) -> History {
        self.shared.telemetry.lock().history(span)
    }

    pub fn minutes(&self, hash: &str) -> Vec<u64> {
        self.shared.telemetry.lock().minutes(hash)
    }

    /// What the torrent received lately: by the minute, the hour and the quarter of a day.
    pub fn received(&self, hash: &str) -> Received {
        let since = match self.shared.directs.added(hash) {
            Some(at) => at,
            None => self.shared.seed(hash).map_or(0, |s| s.added_unix),
        };
        self.shared.telemetry.lock().received(hash, since)
    }

    /// What the torrent uploaded by the quarter of a day, a month back.
    pub fn upload_days(&self, hash: &str) -> UploadDays {
        self.shared.telemetry.lock().upload_days(hash)
    }

    /// When each torrent uploaded last, to the quarter of a day.
    pub fn last_uploads(&self) -> LastUploads {
        self.shared.telemetry.lock().last_uploads()
    }

    /// What the torrents gave by the calendar month, oldest first.
    pub fn months(&self) -> Vec<MonthGiven> {
        self.shared.telemetry.lock().months()
    }

    /// What each torrent gave in the last `days` days, today among them (30 at most).
    pub fn given(&self, days: u64) -> GivenDays {
        self.shared.telemetry.lock().given(days)
    }

    /// Who moved the most between two moments of the history of `span`.
    pub fn window(&self, span: ChartSpan, from_unix: u64, to_unix: u64) -> Vec<WindowShare> {
        self.shared.telemetry.lock().window(span, from_unix, to_unix)
    }

    pub fn events(&self) -> Vec<Event> {
        self.shared.telemetry.lock().events()
    }

    pub fn journal(&self) -> (u64, Vec<(u64, Event)>) {
        self.shared.telemetry.lock().journal()
    }

    /// Clears journal rows from the lists, or brings them back (`Telemetry::hide_events`).
    pub fn hide_events(&self, ids: &[u64], hidden: bool) -> anyhow::Result<u64> {
        self.shared.telemetry.lock().hide_events(ids, hidden)
    }

    /// Writes a problem the app had with a torrent (a program it did not start) into the
    /// journal as a torrent error, so the window shows it.
    pub fn note_torrent_problem(&self, hash: &str, text: &str) {
        let seed = self.shared.seed(hash).ok();
        self.shared.event(EventKind::TorrentError, seed.as_ref(), text);
    }

    /// Events newer than the caller's last revision, newest first.
    pub fn events_since(&self, revision: u64) -> (u64, Vec<Event>) {
        self.shared.telemetry.lock().events_since(revision)
    }

    pub fn daily(&self) -> (Vec<(String, DayTotals)>, DailyArchive) {
        let store = self.shared.store.lock();
        let days = store
            .daily
            .iter()
            .map(|(date, totals)| (date.clone(), *totals))
            .collect();
        (days, store.daily_archive.clone())
    }

    pub fn files(&self, hash: &str) -> anyhow::Result<Vec<FileRow>> {
        if let Some(files) = self.shared.direct_files(hash) {
            return Ok(files);
        }
        let seed = self.shared.seed(hash)?;
        let metadata = self.shared.metainfo(hash)?;
        let handle = torrent_handle(self.shared.session(seed.kind).as_ref(), hash);
        // Checked in a folder pointed at by hand: what that check found of each file.
        let verifying = self.shared.verifying.lock().get(hash).cloned();
        // Issue #32: of a download that runs already, the files that wait for their check.
        let mut rest = None;
        let (progress, check) = match (verifying, handle) {
            (Some(job), _) => (Vec::new(), Some((job.check.files(), false))),
            (None, Some(handle)) => {
                let stats = handle.stats();
                let paused = checking::held(stats.state, seed.pause_reason.is_some());
                // Issue #9: while the files are checked, each says where the check is with it,
                // not what the torrent had before (all of it, or nothing).
                let check = handle
                    .check_files()
                    .filter(|c| checking::shows_check(&c.stats, paused))
                    .map(|c| (c, paused));
                rest = stats.rest.map(|rest| (rest, handle.unread_files()));
                (stats.file_progress, check)
            }
            (None, None) => (Vec::new(), None),
        };
        // Issue #42: the files somebody asked to check, and what was found of them.
        let asked = self.shared.file_checks.rows(hash);
        let set = |files: &[usize]| files.iter().copied().collect::<HashSet<usize>>();
        let (only, high) = (seed.only_files.as_deref().map(set), set(&seed.high_files));
        Ok(metadata
            .files
            .iter()
            .map(|file| {
                let included = only.as_ref().is_none_or(|files| files.contains(&file.index));
                let (check, have_bytes) = match &check {
                    Some((c, paused)) => {
                        let (state, have) =
                            checking::file_in_check(c, *paused, file.index, file.length);
                        (Some(state), have)
                    }
                    // Deleted: the bytes kept of it are its neighbours', not a part of it.
                    None if metadata.deleted.contains_key(&file.index) => (None, 0),
                    None => (
                        rest.as_ref().and_then(|(rest, unread)| {
                            let unread = unread.get(file.index).copied().unwrap_or(0);
                            rest::file(rest, unread, file.index)
                        }),
                        progress.get(file.index).copied().unwrap_or_else(|| {
                            if included && seed.finished_unix.is_some() {
                                file.length
                            } else {
                                0
                            }
                        }),
                    ),
                };
                let known = progress.get(file.index).copied();
                let found = asked.found(file.index, known).filter(|_| check.is_none());
                // What its own check has not looked at yet, this one has.
                let have_bytes = match &found {
                    Some(found) if known.is_none() => found.good,
                    _ => have_bytes,
                };
                let check = check.or_else(|| asked.check(file.index));
                FileRow {
                    index: file.index,
                    path: metadata.own_path(file).to_vec(),
                    length: file.length,
                    have_bytes,
                    included,
                    priority: if !included {
                        FilePriority::Skip
                    } else if high.contains(&file.index) {
                        FilePriority::High
                    } else {
                        FilePriority::Normal
                    },
                    folder: (seed.file_folder(file.index) != seed.folder)
                        .then(|| seed.file_folder(file.index).to_owned()),
                    check,
                    deleted: metadata.deleted.contains_key(&file.index),
                    found,
                }
            })
            .collect())
    }

    pub fn haves(&self, hash: &str) -> anyhow::Result<(Vec<u8>, u32)> {
        let session = self.shared.require_session(self.shared.seed(hash)?.kind)?;
        torrent_handle(Some(&session), hash)
            .with_context(|| self.shared.not_open(hash))?
            .have_pieces()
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

    /// Sets how files of a download are fetched: `Skip` leaves them out, `High` fetches
    /// their pieces before the `Normal` ones.
    pub fn set_file_priority(
        &self,
        hash: &str,
        indices: Vec<usize>,
        priority: FilePriority,
    ) -> impl Future<Output = anyhow::Result<()>> + Send + 'static + use<> {
        let sh = self.shared.clone();
        let hash = hash.to_owned();
        self.on_rt(async move { sh.set_file_priority(&hash, indices, priority).await })
    }

    /// The torrent's trackers, personal keys masked.
    pub fn trackers(&self, hash: &str) -> anyhow::Result<Vec<TrackerListRow>> {
        let seed = self.shared.seed(hash)?;
        let meta = self.shared.metainfo(hash)?;
        Ok(effective_trackers(&seed, &meta)
            .into_iter()
            .enumerate()
            .map(|(index, t)| TrackerListRow {
                index,
                id: tracker_id(&t.url),
                url: sanitize(&t.url),
                tier: t.tier,
            })
            .collect())
    }

    /// The same list with the addresses whole, personal keys and all (issue #28): only for the
    /// Web API's `torrents/trackers`, behind its login, where a client must be able to send an
    /// address back. Never for the window, a log or an event.
    pub fn tracker_urls(&self, hash: &str) -> anyhow::Result<Vec<TrackerEntry>> {
        let seed = self.shared.seed(hash)?;
        let meta = self.shared.metainfo(hash)?;
        Ok(effective_trackers(&seed, &meta))
    }

    /// Adds announce URLs (http, https, udp) to the torrent, each in a tier of its own.
    pub fn add_trackers(
        &self,
        hash: &str,
        urls: Vec<String>,
    ) -> impl Future<Output = anyhow::Result<()>> + Send + 'static + use<> {
        let sh = self.shared.clone();
        let hash = hash.to_owned();
        self.on_rt(async move { sh.add_trackers(&hash, urls).await })
    }

    /// Replace an announce address in its own tier. Look up personal keys here, under the
    /// same lock as the edit, so the Web API never needs a list of unmasked addresses.
    pub fn edit_tracker_url(
        &self,
        hash: &str,
        old: &str,
        new: &str,
    ) -> impl Future<Output = anyhow::Result<()>> + Send + 'static + use<> {
        let sh = self.shared.clone();
        let (hash, old, new) = (hash.to_owned(), old.to_owned(), new.to_owned());
        self.on_rt(async move {
            let _guard = sh.op_lock.lock().await;
            let seed = sh.seed(&hash)?;
            let meta = sh.metainfo(&hash)?;
            let mut list = configured_trackers(&seed, &meta);
            let old = tracker_address(&list, seed.kind, &old)?.context("Tracker not found")?.to_owned();
            ensure!(
                parse_tracker_url(&new).is_some() && !new.contains('…')
                    && (seed.kind != Kind::Air || !is_retracker(&new)),
                "New tracker URL is invalid"
            );
            ensure!(!list.iter().any(|t| t.url == new), "New tracker URL already exists");
            for entry in list.iter_mut().filter(|t| t.url == old) {
                entry.url.clone_from(&new);
            }
            sh.apply_trackers(&seed, list).await
        })
    }

    /// Resolve every mask before removing anything, including for a request spanning torrents.
    pub fn remove_tracker_urls(
        &self,
        hashes: Vec<String>,
        urls: Vec<String>,
    ) -> impl Future<Output = anyhow::Result<()>> + Send + 'static + use<> {
        let sh = self.shared.clone();
        self.on_rt(async move {
            let _guard = sh.op_lock.lock().await;
            let mut changes = Vec::new();
            for hash in hashes {
                let seed = sh.seed(&hash)?;
                let meta = sh.metainfo(&hash)?;
                let mut list = configured_trackers(&seed, &meta);
                let mut remove = HashSet::new();
                for url in &urls {
                    if let Some(address) = tracker_address(&list, seed.kind, url)? {
                        remove.insert(address.to_owned());
                    }
                }
                if remove.is_empty() {
                    continue;
                }
                list.retain(|t| !remove.contains(&t.url));
                ensure!(
                    seed.kind != Kind::Air || !meta.private || list.iter().any(|t| !is_retracker(&t.url)),
                    "This private torrent needs at least one tracker"
                );
                changes.push((seed, list));
            }
            ensure!(!changes.is_empty(), "All urls were not found");
            for (seed, list) in changes {
                sh.apply_trackers(&seed, list).await?;
            }
            Ok(())
        })
    }

    /// Puts `to` in place of `from` at the start of the announce addresses of `hashes` (every
    /// torrent when `None`) and keeps what follows: the path and each torrent's own key. A
    /// torrent whose new list would not be valid keeps its own and is named in the answer; the
    /// others are written to seeds.json together, in one save.
    pub fn replace_tracker_prefix(
        &self,
        hashes: Option<Vec<String>>,
        from: &str,
        to: &str,
    ) -> impl Future<Output = anyhow::Result<TrackerReplace>> + Send + 'static + use<> {
        let sh = self.shared.clone();
        let (from, to) = (from.trim().to_owned(), to.trim().to_owned());
        self.on_rt(async move {
            let prefix = TrackerPrefix::new(&from)?;
            ensure!(
                !to.contains('…') && parse_tracker_url(&to).is_some(),
                "The new address must start with http://, https:// or udp:// and a host"
            );
            ensure!(from != to, "The new address is the same as the old one");
            let _guard = sh.op_lock.lock().await;
            let named = hashes.is_some();
            let hashes = hashes.unwrap_or_else(|| {
                sh.store.lock().seeds.iter().map(|s| s.info_hash.clone()).collect()
            });
            let failure = |hash: &str, name: &str, error: String| TrackerReplaceFailure {
                hash: hash.to_owned(),
                name: name.to_owned(),
                error,
            };
            let mut report = TrackerReplace::default();
            let mut changes: Vec<(Seed, Vec<TrackerEntry>)> = Vec::new();
            for hash in hashes {
                let Ok(seed) = sh.seed(&hash) else {
                    report.failed.push(failure(&hash, "", "Torrent not found in the list".into()));
                    continue;
                };
                let list = match (sh.metainfo(&hash), &seed.trackers) {
                    (Ok(meta), _) => configured_trackers(&seed, &meta),
                    (Err(_), Some(list)) => list.clone(),
                    // A link still waiting for its metadata: its trackers are not known yet.
                    (Err(e), None) => {
                        if named {
                            report.failed.push(failure(&hash, seed.shown_name(), format!("{e:#}")));
                        }
                        continue;
                    }
                };
                match replaced(&list, &prefix, &to, seed.kind) {
                    Ok(None) => {}
                    Ok(Some((list, n))) => {
                        report.torrents += 1;
                        report.trackers += n;
                        changes.push((seed, list));
                    }
                    Err(e) => {
                        report.failed.push(failure(&hash, seed.shown_name(), format!("{e:#}")))
                    }
                }
            }
            if changes.is_empty() {
                return Ok(report);
            }
            {
                let mut store = sh.store.lock();
                let mut before = Vec::with_capacity(changes.len());
                for (seed, list) in &changes {
                    if let Some(s) = store.find_mut(&seed.info_hash) {
                        before.push((seed.info_hash.clone(), s.trackers.replace(list.clone())));
                    }
                }
                if let Err(e) = store.save() {
                    for (hash, old) in before {
                        if let Some(s) = store.find_mut(&hash) {
                            s.trackers = old;
                        }
                    }
                    return Err(e);
                }
            }
            let mut kinds: Vec<Kind> = Vec::new();
            for (seed, _) in &changes {
                if !kinds.contains(&seed.kind) {
                    kinds.push(seed.kind);
                }
            }
            for &kind in &kinds {
                if let Some(session) = sh.session(kind) {
                    sh.collect(kind, &session);
                }
            }
            for (seed, list) in &changes {
                let session = sh.session(seed.kind);
                let Some(handle) = torrent_handle(session.as_ref(), &seed.info_hash) else {
                    continue;
                };
                let urls = sh.session_urls(seed, list);
                let session = session.expect("a handle comes from a session");
                if session.update_trackers_tiered(&handle, urls).await.is_err() {
                    report.failed.push(failure(
                        &seed.info_hash,
                        seed.shown_name(),
                        "Saved, but the torrent could not switch to the new trackers. Pause and resume it"
                            .into(),
                    ));
                }
            }
            // seeds.json was written above; the tick saves what the sessions change next.
            for kind in kinds {
                let session = sh.session(kind);
                sh.reconcile(kind, session.as_ref()).await;
            }
            sh.publish();
            Ok(report)
        })
    }

    /// Removes the tracker with this address (`TrackerListRow::id`), wherever it stands in the
    /// list by now. What it gives back puts the tracker in its place again
    /// (`restore_tracker`).
    pub fn remove_tracker(
        &self,
        hash: &str,
        id: u64,
    ) -> impl Future<Output = anyhow::Result<RemovedTracker>> + Send + 'static + use<> {
        let sh = self.shared.clone();
        let hash = hash.to_owned();
        self.on_rt(async move { sh.remove_tracker(&hash, id).await })
    }

    /// Puts a tracker taken off by `remove_tracker` back where it stood.
    pub fn restore_tracker(
        &self,
        hash: &str,
        tracker: RemovedTracker,
    ) -> impl Future<Output = anyhow::Result<()>> + Send + 'static + use<> {
        let sh = self.shared.clone();
        let hash = hash.to_owned();
        self.on_rt(async move { sh.restore_tracker(&hash, tracker).await })
    }

    /// Announces to every tracker of a running torrent now.
    pub fn reannounce(&self, hash: &str) -> anyhow::Result<()> {
        let kind = self.shared.seed(hash)?.kind;
        let session = self.shared.require_session(kind)?;
        let handle = torrent_handle(Some(&session), hash).with_context(|| {
            if self.shared.waits_to_load(hash) {
                self.shared.not_open(hash)
            } else {
                "The torrent is not open in the session yet. Try again in a moment"
            }
        })?;
        ensure!(
            handle.live().is_some(),
            "The torrent is not running. Start it, then announce again"
        );
        handle.reannounce();
        Ok(())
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

    pub fn torrent_info(&self, hash: &str) -> anyhow::Result<TorrentInfo> {
        let meta = self.shared.metainfo(hash)?;
        Ok(TorrentInfo {
            comment: meta.comment.clone(),
            created_by: meta.created_by.clone(),
            creation_unix: meta.creation_unix,
            piece_length: meta.piece_length,
            pieces: meta.pieces,
            private: meta.private,
            info_hash_v2: meta.info_hash_v2.clone(),
        })
    }

    /// For each torrent a number that changes when `torrent_info`, `files`, `trackers` or
    /// `magnet_link` may say something new of it (its files renamed, its trackers changed,
    /// another .torrent file): who keeps a copy of them sees when to read them again.
    pub fn info_marks(&self) -> HashMap<String, u64> {
        let mut marks: HashMap<String, u64> = self
            .shared
            .store
            .lock()
            .seeds
            .iter()
            .map(|seed| (seed.info_hash.clone(), seed_mark(seed)))
            .collect();
        for (hash, meta) in self.shared.metadata.lock().iter() {
            if let Some(mark) = marks.get_mut(hash) {
                *mark = with_metainfo(*mark, meta);
            }
        }
        marks
    }

    /// `info_marks` of one torrent; 0 for an unknown one.
    pub fn info_mark(&self, hash: &str) -> u64 {
        let Some(mark) = self.shared.store.lock().find(hash).map(seed_mark) else {
            return 0;
        };
        match self.shared.metainfo(hash) {
            Ok(meta) => with_metainfo(mark, &meta),
            Err(_) => mark,
        }
    }

    /// A magnet link with the torrent's name and its trackers (personal keys included: the
    /// link is for the user to copy). Of a direct download (issue #46), the link it came from.
    pub fn magnet_link(&self, hash: &str) -> anyhow::Result<String> {
        if let Some(link) = self.shared.direct_link(hash) {
            return Ok(link);
        }
        let mut link = self.bare_link(hash)?;
        let (seed, meta) = (self.shared.seed(hash)?, self.shared.metainfo(hash)?);
        for tracker in effective_trackers(&seed, &meta) {
            link.push_str("&tr=");
            link.extend(url::form_urlencoded::byte_serialize(tracker.url.as_bytes()));
        }
        Ok(link)
    }

    /// `magnet_link` without a tracker, for another person: whoever opens it finds this computer
    /// through the DHT. An announce address may hold the owner's personal key, which no one can tell
    /// by looking at it, and the torrent may be in the list from the day it was made for a tracker.
    pub fn bare_link(&self, hash: &str) -> anyhow::Result<String> {
        if let Some(link) = self.shared.direct_link(hash) {
            return Ok(link);
        }
        let seed = self.shared.seed(hash)?;
        let meta = self.shared.metainfo(hash)?;
        // BEP 52: a hybrid torrent has both hashes in its link; a pure v2 one only `btmh`.
        let mut link = match meta.info_hash_v2.as_deref() {
            Some(v2) if meta.v2_only => format!("magnet:?xt=urn:btmh:1220{v2}"),
            Some(v2) => format!("magnet:?xt=urn:btih:{}&xt=urn:btmh:1220{v2}", seed.info_hash),
            None => format!("magnet:?xt=urn:btih:{}", seed.info_hash),
        };
        if !meta.name.is_empty() {
            link.push_str("&dn=");
            link.extend(url::form_urlencoded::byte_serialize(meta.name.as_bytes()));
        }
        Ok(link)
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

    /// Refuses this peer (an IP, or IP:port) in both sessions from now on and disconnects it.
    pub fn ban_peer(
        &self,
        addr: &str,
    ) -> impl Future<Output = anyhow::Result<()>> + Send + 'static + use<> {
        let sh = self.shared.clone();
        let addr = addr.to_owned();
        self.on_rt(async move { sh.set_ban(&addr, true).await })
    }

    pub fn unban_peer(
        &self,
        ip: &str,
    ) -> impl Future<Output = anyhow::Result<()>> + Send + 'static + use<> {
        let sh = self.shared.clone();
        let ip = ip.to_owned();
        self.on_rt(async move { sh.set_ban(&ip, false).await })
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

    fn peer_details(
        &self,
        live: &librqbit::TorrentStateLive,
        meta: Option<&Metainfo>,
    ) -> Vec<PeerDetail> {
        let total_bytes = meta.map_or(0, |m| m.total_bytes);
        let file_name = |index: usize| -> Option<String> {
            let m = meta?;
            let pos = m.files.binary_search_by_key(&index, |f| f.index).ok()?;
            m.own_path(&m.files[pos]).last().cloned()
        };
        let snapshot = live.per_peer_stats_snapshot(PeerStatsFilter {
            state: PeerStatsFilterState::All,
        });
        let id = live.info_hash();
        let at = Instant::now();
        let mut samples = self.peer_detail_samples.lock();
        let mut fresh = Vec::with_capacity(snapshot.peers.len());
        let mut rows = Vec::with_capacity(snapshot.peers.len());
        for (addr, peer) in snapshot.peers {
            let key = (id, addr);
            let previous = samples.get(&key).copied();
            let sample = PeerTrafficSample {
                downloaded_bytes: peer.counters.fetched_bytes,
                uploaded_bytes: peer.counters.uploaded_bytes,
                at,
            };
            let connected = peer.conn_kind.is_some();
            let flags = if connected {
                crate::peer_facts::flags(&crate::peer_facts::FlagInput {
                    am_interested: peer.am_interested,
                    peer_choking: peer.peer_choking,
                    peer_interested: peer.peer_interested,
                    am_choking: peer.am_choking,
                    incoming: peer.incoming,
                    encrypted: peer.encrypted,
                    utp: matches!(peer.conn_kind, Some(ConnectionKind::Utp)),
                    sources: peer.sources,
                })
            } else {
                String::new()
            };
            rows.push(PeerDetail {
                flags,
                relevance: peer.relevance,
                files: peer.files.iter().filter_map(|&i| file_name(i)).collect(),
                contribution: crate::peer_facts::contribution(
                    sample.uploaded_bytes,
                    peer.progress,
                    total_bytes,
                ),
                country: None,
                host: None,
                // An I2P peer shows as its `.b32.i2p` address.
                addr: crate::i2p::peer_address(&key.1).unwrap_or_else(|| key.1.clone()),
                client: peer.client_name,
                conn_kind: peer.conn_kind.map(|kind| {
                    match kind {
                        ConnectionKind::Tcp => "tcp",
                        ConnectionKind::Utp => "utp",
                        ConnectionKind::Socks => "socks",
                        ConnectionKind::I2p => "i2p",
                    }
                    .to_owned()
                }),
                encrypted: peer.encrypted,
                state: peer.state.replace(' ', "_"),
                progress: peer.progress,
                downloaded_bytes: sample.downloaded_bytes,
                uploaded_bytes: sample.uploaded_bytes,
                down_bps: counter_rate(
                    previous.map(|p| (p.downloaded_bytes, p.at)),
                    sample.downloaded_bytes,
                    at,
                ),
                up_bps: counter_rate(
                    previous.map(|p| (p.uploaded_bytes, p.at)),
                    sample.uploaded_bytes,
                    at,
                ),
            });
            fresh.push((key, sample));
        }
        samples.retain(|(hash, _), _| *hash != id);
        samples.extend(fresh);
        rows.sort_by(|a, b| {
            (b.state == "live")
                .cmp(&(a.state == "live"))
                .then_with(|| (b.up_bps + b.down_bps).cmp(&(a.up_bps + a.down_bps)))
                .then_with(|| b.uploaded_bytes.cmp(&a.uploaded_bytes))
                .then_with(|| a.addr.cmp(&b.addr))
        });
        rows
    }

    /// Whether Intake goes through a proxy: then nothing of Intake's may go around it.
    fn intake_proxied(&self) -> bool {
        self.store.lock().settings.intake_proxy.is_some()
    }

    fn log_retracker_skip(&self, hash: &str, name: &str) {
        if self.retracker_skipped.lock().insert(hash.to_owned()) {
            tracing::info!("{name:?}: retracker.local skipped on Air");
        }
    }

    fn session_trackers(&self, seed: &Seed, mut urls: Vec<String>) -> Vec<String> {
        if seed.kind == Kind::Air {
            let count = urls.len();
            urls.retain(|url| !is_retracker(url));
            if urls.len() < count {
                self.log_retracker_skip(&seed.info_hash, seed.shown_name());
            }
            return urls;
        }
        if !self.intake_proxied() {
            return urls;
        }
        let (kept, skipped) = without_udp_trackers(urls);
        if skipped > 0 && self.udp_skipped.lock().insert(seed.info_hash.clone()) {
            tracing::info!(
                "\"{}\": {skipped} udp:// tracker(s) skipped while downloads use a proxy",
                seed.shown_name()
            );
        }
        kept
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

    async fn set_only_files(&self, hash: &str, files: Vec<usize>) -> anyhow::Result<()> {
        let _guard = self.op_lock.lock().await;
        self.select_files(hash, files).await
    }

    /// Changes the files a download fetches. Call with `op_lock` held.
    async fn select_files(&self, hash: &str, mut files: Vec<usize>) -> anyhow::Result<()> {
        let back = self.deleted_among(hash, &files);
        if back.is_empty() {
            return self.select_files_there(hash, files).await;
        }
        // Issue #34: deleted from the disk before, these download again.
        self.ensure_not_moving(hash)?;
        self.metainfo(hash)?.validate_selection(&mut files)?;
        self.bring_back(hash, &back).await?;
        let chosen = self.select_files_there(hash, files).await;
        self.back_to_session(hash).await;
        chosen
    }

    /// `select_files` for files none of which was deleted from the disk.
    async fn select_files_there(&self, hash: &str, mut files: Vec<usize>) -> anyhow::Result<()> {
        self.ensure_not_moving(hash)?;
        self.ensure_drop_over(hash)?;
        let seed = self.seed(hash)?;
        ensure!(
            seed.kind == Kind::Intake,
            "File selection is available only for downloads"
        );
        self.metainfo(hash)?.validate_selection(&mut files)?;
        if seed.only_files.as_ref() == Some(&files) {
            return Ok(());
        }
        let session = self.session(seed.kind);
        if let Some(session) = &session {
            self.collect(seed.kind, session);
        }
        let handle = torrent_handle(session.as_ref(), hash);
        // Before the session can make them (`qb_disk.rs`).
        let apart = self.keep_new_files_apart(&seed, &files)?;
        if let (Some(session), Some(handle)) = (&session, &handle) {
            let chosen = async {
                if !handle.is_paused() && !matches!(handle.stats().state, TorrentStatsState::Error)
                {
                    session.pause(handle).await?;
                }
                session
                    .update_only_files(handle, &files.iter().copied().collect())
                    .await
            };
            if let Err(e) = chosen.await {
                if let Some(new) = &apart {
                    self.forget_new_files_apart(hash, new);
                }
                return Err(e);
            }
        }
        // Still complete with fewer files; and one whose files are gone does not become a new
        // download by this: it asks before it downloads any of them.
        let fewer = seed.only_files.as_ref().is_none_or(|had| files.iter().all(|i| had.contains(i)));
        let complete = handle.as_ref().is_some_and(|h| h.stats().finished)
            || seed.finished_unix.is_some() && fewer
            || handle.is_none() && self.is_lost(&seed).await;
        let result = self.edit_seed(hash, |seed| {
            seed.high_files.retain(|i| files.contains(i));
            seed.only_files = Some(files);
            if !complete {
                seed.finished_unix = None;
                if seed.pause_reason == Some(PauseReason::Ratio) {
                    seed.set_pause_reason(None);
                }
            }
            Ok(())
        });
        if let Err(error) = &result
            && let (Some(session), Some(handle)) = (&session, &handle)
        {
            let old = match &seed.only_files {
                Some(files) => files.iter().copied().collect(),
                None => self.metainfo(hash)?.files.iter().map(|f| f.index).collect(),
            };
            if let Err(rollback) = session.update_only_files(handle, &old).await {
                tracing::warn!("failed to roll back file selection after {error:#}: {rollback:#}");
            }
        }
        if result.is_err()
            && let Some(new) = &apart
        {
            self.forget_new_files_apart(hash, new);
        }
        if let Some(obs) = self.telemetry.lock().observed.get_mut(hash) {
            obs.finished = None;
        }
        self.finish_action(seed.kind, session.as_ref()).await?;
        result.map(|_| ())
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

    async fn set_file_priority(
        &self,
        hash: &str,
        mut indices: Vec<usize>,
        priority: FilePriority,
    ) -> anyhow::Result<()> {
        let _guard = self.op_lock.lock().await;
        let seed = self.seed(hash)?;
        ensure!(
            seed.kind == Kind::Intake,
            "File priority is available only for downloads. Air seeds every file it has"
        );
        let meta = self.metainfo(hash)?;
        indices.sort_unstable();
        indices.dedup();
        for index in &indices {
            ensure!(
                meta.files.iter().any(|f| f.index == *index),
                "No file at position {index} in this torrent. Refresh the file list and try again"
            );
        }
        let mut selected: Vec<usize> = match &seed.only_files {
            Some(files) => files.clone(),
            None => meta.files.iter().map(|f| f.index).collect(),
        };
        let mut high = seed.high_files.clone();
        match priority {
            FilePriority::Skip => {
                selected.retain(|i| !indices.contains(i));
                high.retain(|i| !indices.contains(i));
            }
            FilePriority::Normal => {
                selected.extend(&indices);
                high.retain(|i| !indices.contains(i));
            }
            FilePriority::High => {
                selected.extend(&indices);
                high.extend(&indices);
            }
        }
        selected.sort_unstable();
        selected.dedup();
        high.sort_unstable();
        high.dedup();
        ensure!(
            !selected.is_empty(),
            "At least one file must be downloaded. To stop the whole download, pause it"
        );
        self.select_files(hash, selected).await?;
        let seed = self.edit_seed(hash, |seed| {
            seed.high_files = high;
            Ok(())
        })?;
        if let Some(handle) = torrent_handle(self.session(Kind::Intake).as_ref(), hash) {
            handle.set_high_priority_files(&seed.high_files);
        }
        self.publish();
        Ok(())
    }

    async fn add_trackers(&self, hash: &str, urls: Vec<String>) -> anyhow::Result<()> {
        let _guard = self.op_lock.lock().await;
        let seed = self.seed(hash)?;
        let meta = self.metainfo(hash)?;
        let mut list = configured_trackers(&seed, &meta);
        let mut tier = list.iter().map(|t| t.tier + 1).max().unwrap_or(0);
        let mut added = false;
        for url in urls.iter().map(|u| u.trim()).filter(|u| !u.is_empty()) {
            ensure!(
                parse_tracker_url(url).is_some(),
                "\"{}\" is not a tracker address. Use an http://, https:// or udp:// announce URL",
                sanitize(url)
            );
            if list.iter().any(|t| t.url == url) {
                continue;
            }
            list.push(TrackerEntry {
                url: url.to_owned(),
                tier,
            });
            tier += 1;
            added = true;
        }
        if added {
            self.apply_trackers(&seed, list).await?;
        }
        Ok(())
    }

    async fn remove_tracker(&self, hash: &str, id: u64) -> anyhow::Result<RemovedTracker> {
        let _guard = self.op_lock.lock().await;
        let seed = self.seed(hash)?;
        let meta = self.metainfo(hash)?;
        let mut list = configured_trackers(&seed, &meta);
        // By its address: the list may have changed since it was shown (automatic trackers, the
        // Web UI, another window), and a place in it would name another tracker.
        let at = list
            .iter()
            .position(|t| {
                tracker_id(&t.url) == id && (seed.kind != Kind::Air || !is_retracker(&t.url))
            })
            .context("This tracker is not on the list any more")?;
        ensure!(
            !(seed.kind == Kind::Air
                && meta.private
                && effective_trackers(&seed, &meta).len() == 1),
            "This private torrent has only this tracker. Without it, nobody could find your seed, so it stays"
        );
        let entry = list.remove(at);
        // A file may list one address twice: it goes as a whole.
        list.retain(|t| t.url != entry.url);
        self.apply_trackers(&seed, list).await?;
        Ok(RemovedTracker { entry, at })
    }

    async fn restore_tracker(&self, hash: &str, tracker: RemovedTracker) -> anyhow::Result<()> {
        let _guard = self.op_lock.lock().await;
        let seed = self.seed(hash)?;
        let meta = self.metainfo(hash)?;
        let mut list = configured_trackers(&seed, &meta);
        if list.iter().any(|t| t.url == tracker.entry.url) {
            return Ok(());
        }
        list.insert(tracker.at.min(list.len()), tracker.entry);
        self.apply_trackers(&seed, list).await
    }

    /// Saves the tracker list and gives it to the torrent in its session (a live torrent
    /// restarts its announces). Call with `op_lock` held.
    /// The addresses of `list` the session announces to, with their tiers.
    fn session_urls(&self, seed: &Seed, list: &[TrackerEntry]) -> Vec<(url::Url, usize)> {
        let tiers: HashMap<&str, u32> = list.iter().map(|t| (t.url.as_str(), t.tier)).collect();
        self.session_trackers(seed, list.iter().map(|t| t.url.clone()).collect())
            .iter()
            .filter_map(|url| {
                let tier = tiers.get(url.as_str()).copied().unwrap_or(u32::MAX / 2) as usize;
                parse_tracker_url(url).map(|u| (u, tier))
            })
            .collect()
    }

    async fn apply_trackers(&self, seed: &Seed, list: Vec<TrackerEntry>) -> anyhow::Result<()> {
        let urls = self.session_urls(seed, &list);
        self.edit_seed(&seed.info_hash, |s| {
            s.trackers = Some(list);
            Ok(())
        })?;
        let session = self.session(seed.kind);
        if let (Some(session), Some(handle)) =
            (&session, torrent_handle(session.as_ref(), &seed.info_hash))
        {
            self.collect(seed.kind, session);
            session.update_trackers_tiered(&handle, urls).await.context(
                "Saved, but the torrent could not switch to the new trackers. Pause and resume it",
            )?;
        }
        self.finish_action(seed.kind, session.as_ref()).await
    }

    async fn set_web_seeds(
        &self,
        hash: &str,
        urls: Vec<crate::web_seeds::HttpSource>,
    ) -> anyhow::Result<()> {
        let _guard = self.op_lock.lock().await;
        let seed = self.seed(hash)?;
        ensure!(
            seed.kind == Kind::Intake,
            "Air does not use web seeds: they would go around the adapter"
        );
        let (web, http) = crate::web_seeds::clean_sources(urls)?;
        self.edit_seed(&seed.info_hash, |s| {
            s.web_seeds = Some(web.clone());
            s.http_seeds = Some(http.clone());
            Ok(())
        })?;
        let session = self.session(seed.kind);
        if let (Some(session), Some(handle)) =
            (&session, torrent_handle(session.as_ref(), &seed.info_hash))
        {
            self.collect(seed.kind, session);
            session.update_web_seeds(&handle, web, http).await.context(
                "Saved, but the torrent could not switch to the new web seeds. Pause and resume it",
            )?;
        }
        self.finish_action(seed.kind, session.as_ref()).await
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

    async fn set_ban(&self, addr: &str, banned: bool) -> anyhow::Result<()> {
        // An address, a CIDR block or a from-to range (qBittorrent 5.3).
        let rule = crate::netx::BanRule::parse(addr)?;
        let _guard = self.op_lock.lock().await;
        {
            let mut store = self.store.lock();
            let before = store.settings.banned.clone();
            let list = &mut store.settings.banned;
            list.retain(|known| crate::netx::BanRule::parse(known).ok() != Some(rule));
            if banned {
                list.push(rule.to_text());
                tracing::info!("Banned {} in both sessions", rule.to_text());
            }
            if *list == before {
                return Ok(());
            }
            if let Err(e) = store.save() {
                store.settings.banned = before;
                return Err(e);
            }
        }
        self.apply_filters_to_sessions();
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

/// What of a torrent's record its files, trackers and magnet link depend on (`info_marks`).
fn seed_mark(seed: &Seed) -> u64 {
    use std::hash::{DefaultHasher, Hash as _, Hasher as _};
    let mut h = DefaultHasher::new();
    (seed.kind == Kind::Air, seed.added_unix, &seed.torrent_file, &seed.renames).hash(&mut h);
    for (index, kept) in &seed.deleted_files {
        (index, kept.head, kept.tail).hash(&mut h);
    }
    for t in seed.trackers.iter().flatten() {
        (&t.url, t.tier).hash(&mut h);
    }
    seed.trackers.is_some().hash(&mut h);
    h.finish()
}

fn with_metainfo(mark: u64, meta: &Arc<Metainfo>) -> u64 {
    mark.rotate_left(1) ^ (Arc::as_ptr(meta) as usize as u64)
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

/// The trackers a torrent announces to: as changed from the window, else its file's.
fn effective_trackers(seed: &Seed, meta: &Metainfo) -> Vec<TrackerEntry> {
    let mut list = configured_trackers(seed, meta);
    if seed.kind == Kind::Air {
        list.retain(|t| !is_retracker(&t.url));
    }
    list
}

fn configured_trackers(seed: &Seed, meta: &Metainfo) -> Vec<TrackerEntry> {
    seed.trackers.clone().unwrap_or_else(|| {
        meta.trackers
            .iter()
            .map(|(url, tier)| TrackerEntry {
                url: url.clone(),
                tier: *tier,
            })
            .collect()
    })
}

/// A real URL must match exactly, even when it differs only in its passkey. The text
/// returned by `trackers` is also accepted if it names just one distinct visible URL.
fn tracker_address<'a>(
    list: &'a [TrackerEntry],
    kind: Kind,
    requested: &str,
) -> anyhow::Result<Option<&'a str>> {
    let masked = requested.contains('…');
    let mut found = None;
    for t in list {
        if t.url != requested && !(masked && sanitize(&t.url) == requested) {
            continue;
        }
        if kind == Kind::Air && is_retracker(&t.url) {
            continue;
        }
        ensure!(
            found.is_none_or(|url| url == t.url),
            "Ambiguous tracker address. Supply the full tracker URL"
        );
        found = Some(t.url.as_str());
    }
    Ok(found)
}

/// The start of announce addresses that a bulk change replaces. Its scheme and host match in any
/// case, what follows them (a path, a key) only as written. Where it ends with the host, the
/// address must end its host there too: `http://tracker.example` is not the start of
/// `http://tracker.example.org/announce`.
struct TrackerPrefix<'a> {
    text: &'a str,
    authority_end: usize,
    has_port: bool,
}

impl<'a> TrackerPrefix<'a> {
    fn new(text: &'a str) -> anyhow::Result<Self> {
        ensure!(
            !text.contains('…'),
            "Type the start of the address itself: «…» stands for a hidden key"
        );
        ensure!(
            parse_tracker_url(text).is_some(),
            "The old address must start with http://, https:// or udp:// and a host"
        );
        let scheme_end = text.find("://").context("No scheme")? + 3;
        let authority_end = text[scheme_end..]
            .find(['/', '?', '#'])
            .map_or(text.len(), |i| scheme_end + i);
        let authority = &text[scheme_end..authority_end];
        let host_end = authority.rfind(']').map_or(0, |i| i + 1);
        Ok(Self {
            text,
            authority_end,
            has_port: authority[host_end..].contains(':'),
        })
    }

    /// What follows the prefix in `url`, if `url` starts with it.
    fn rest<'u>(&self, url: &'u str) -> Option<&'u str> {
        let (end, n) = (self.authority_end, self.text.len());
        if !url.get(..end)?.eq_ignore_ascii_case(&self.text[..end]) || url.get(end..n)? != &self.text[end..] {
            return None;
        }
        let rest = &url[n..];
        if n == end {
            match rest.chars().next() {
                None | Some('/' | '?' | '#') => {}
                Some(':') if !self.has_port => {}
                _ => return None,
            }
        }
        Some(rest)
    }
}

/// `list` with `to` in place of `prefix` at the start of its addresses, and how many it changed;
/// None when none starts with it. An address that comes out twice stays once, in the first one's
/// place.
fn replaced(
    list: &[TrackerEntry],
    prefix: &TrackerPrefix,
    to: &str,
    kind: Kind,
) -> anyhow::Result<Option<(Vec<TrackerEntry>, usize)>> {
    let mut n = 0;
    let mut out: Vec<TrackerEntry> = Vec::with_capacity(list.len());
    for t in list {
        let url = match prefix.rest(&t.url) {
            Some(rest) => {
                let new = format!("{to}{rest}");
                ensure!(
                    parse_tracker_url(&new).is_some(),
                    "The new address {} would not be valid",
                    sanitize(&new)
                );
                ensure!(
                    kind != Kind::Air || !is_retracker(&new),
                    "Air does not announce to retracker.local"
                );
                n += 1;
                new
            }
            None => t.url.clone(),
        };
        if !out.iter().any(|o| o.url == url) {
            out.push(TrackerEntry { url, tier: t.tier });
        }
    }
    Ok((n > 0).then_some((out, n)))
}

/// What names a tracker to the window: its address in a number, since the address itself may
/// hold a personal key and is shown masked. The same in one run of the program, never saved.
fn tracker_id(url: &str) -> u64 {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut h = DefaultHasher::new();
    url.hash(&mut h);
    h.finish()
}

fn parse_tracker_url(url: &str) -> Option<url::Url> {
    url::Url::parse(url.trim())
        .ok()
        .filter(|u| matches!(u.scheme(), "http" | "https" | "udp") && u.has_host())
}

fn is_retracker_host(host: &str) -> bool {
    host.trim_end_matches('.')
        .eq_ignore_ascii_case("retracker.local")
}

fn is_retracker(url: &str) -> bool {
    parse_tracker_url(url).is_some_and(|url| url.host_str().is_some_and(is_retracker_host))
}

fn is_udp_tracker(url: &str) -> bool {
    url.trim_start()
        .get(..6)
        .is_some_and(|p| p.eq_ignore_ascii_case("udp://"))
}

/// The tracker list without its udp:// trackers, and how many were left out.
fn without_udp_trackers(urls: Vec<String>) -> (Vec<String>, usize) {
    let before = urls.len();
    let kept: Vec<String> = urls.into_iter().filter(|u| !is_udp_tracker(u)).collect();
    let skipped = before - kept.len();
    (kept, skipped)
}

/// A magnet link without its udp:// trackers (`tr`, `tr.1`, …), the rest as it was, and how
/// many were left out.
fn filter_magnet_trackers(link: &str, skip: impl Fn(&str) -> bool) -> (String, usize) {
    let link = link.trim();
    let Some((head, query)) = link.split_once('?') else {
        return (link.to_owned(), 0);
    };
    let mut skipped = 0;
    let kept: Vec<&str> = query
        .split('&')
        .filter(|part| {
            let skip = url::form_urlencoded::parse(part.as_bytes())
                .next()
                .is_some_and(|(key, value)| {
                    (key == "tr" || key.starts_with("tr.")) && skip(&value)
                });
            skipped += usize::from(skip);
            !skip
        })
        .collect();
    (format!("{head}?{}", kept.join("&")), skipped)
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

fn snapshot_peers(
    handle: &ManagedTorrent,
    previous: &PeerUploadSamples,
    samples: &mut PeerUploadSamples,
) -> Vec<PeerRow> {
    let Some(live) = handle.live() else {
        return Vec::new();
    };
    let snapshot = live.per_peer_stats_snapshot(Default::default());
    let at = Instant::now();
    let mut peers = Vec::with_capacity(snapshot.peers.len());
    for (addr, peer) in snapshot.peers {
        let key = (handle.info_hash(), addr);
        let sample = PeerUploadSample {
            uploaded_bytes: peer.counters.uploaded_bytes,
            at,
        };
        let up_bps = peer_upload_bps(previous.get(&key).copied(), sample);
        samples.insert(key, sample);
        peers.push(PeerRow {
            progress: peer.progress,
            up_bps,
        });
    }
    peers.sort_unstable_by(|a, b| {
        b.up_bps.cmp(&a.up_bps).then_with(|| {
            b.progress
                .partial_cmp(&a.progress)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
    });
    peers.truncate(50);
    peers
}

fn peer_upload_bps(previous: Option<PeerUploadSample>, sample: PeerUploadSample) -> u64 {
    counter_rate(
        previous.map(|p| (p.uploaded_bytes, p.at)),
        sample.uploaded_bytes,
        sample.at,
    )
}

/// Bytes per second from two readings of a counter; 0 for the first reading or after a reset.
fn counter_rate(previous: Option<(u64, Instant)>, bytes: u64, at: Instant) -> u64 {
    let Some((previous_bytes, previous_at)) = previous else {
        return 0;
    };
    let bytes = bytes.saturating_sub(previous_bytes);
    let nanos = at.saturating_duration_since(previous_at).as_nanos();
    let bps = (u128::from(bytes) * 1_000_000_000)
        .checked_div(nanos)
        .unwrap_or_default();
    u64::try_from(bps).unwrap_or(u64::MAX)
}

fn private_address(ip: Ipv4Addr) -> bool {
    let [a, b, _, _] = ip.octets();
    ip.is_private() || ip.is_link_local() || (a == 100 && (64..=127).contains(&b))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::UNIX_EPOCH;

    /// Issue #28: a bulk change keeps each torrent's key and never reaches past a host's end.
    #[test]
    fn a_tracker_prefix_keeps_the_rest_and_matches_whole_hosts() {
        let p = TrackerPrefix::new("http://Plab.Site").unwrap();
        assert_eq!(p.rest("http://plab.site/ann?uk=KEY_1"), Some("/ann?uk=KEY_1"));
        assert_eq!(p.rest("HTTP://PLAB.SITE:2710/ann?uk=K"), Some(":2710/ann?uk=K"));
        assert_eq!(p.rest("http://plab.site"), Some(""));
        assert_eq!(p.rest("http://plab.site.evil.example/ann"), None);
        assert_eq!(p.rest("https://plab.site/ann"), None);
        let ported = TrackerPrefix::new("http://plab.site:27").unwrap();
        assert_eq!(ported.rest("http://plab.site:2710/ann"), None);
        // After the host the rest is a path or a key: matched as written.
        let path = TrackerPrefix::new("http://plab.site/ann?uk=Ab").unwrap();
        assert_eq!(path.rest("http://plab.site/ann?uk=Abc"), Some("c"));
        assert_eq!(path.rest("http://plab.site/ann?uk=aBc"), None);
        let v6 = TrackerPrefix::new("udp://[2001:db8::1]").unwrap();
        assert_eq!(v6.rest("udp://[2001:db8::1]:6969/announce"), Some(":6969/announce"));
        for bad in ["", "plab.site", "http://", "http://plab.site/ann?…", "magnet:?xt=1"] {
            assert!(TrackerPrefix::new(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_replaced_list_keeps_tiers_and_merges_what_comes_out_twice() {
        let entry = |url: &str, tier| TrackerEntry { url: url.into(), tier };
        let list = [
            entry("http://plab.site/ann?uk=K", 0),
            entry("udp://open.example:1337/announce", 1),
            entry("https://plab.site/ann?uk=K", 2),
        ];
        let p = TrackerPrefix::new("http://plab.site").unwrap();
        let (out, n) = replaced(&list, &p, "https://plab.site", Kind::Intake).unwrap().unwrap();
        assert_eq!(n, 1);
        assert_eq!(out, [entry("https://plab.site/ann?uk=K", 0), list[1].clone()]);
        let none = TrackerPrefix::new("http://other.example").unwrap();
        assert!(replaced(&list, &none, "https://x.example", Kind::Intake).unwrap().is_none());
        let err = replaced(&list, &p, "http://retracker.local", Kind::Air).unwrap_err();
        assert!(!format!("{err:#}").contains("uk=K"));
        // A replacement that is not an address names it without the key.
        let err = replaced(&list, &p, "udp://plab.site:x", Kind::Intake).unwrap_err();
        assert!(!format!("{err:#}").contains("uk=K"), "{err:#}");
    }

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
    fn intake_sends_nothing_around_its_proxy() {
        let (kept, skipped) = without_udp_trackers(vec![
            "udp://tracker.example:6969/announce".into(),
            "http://tracker.example/announce".into(),
            " UDP://other:1/announce".into(),
            "https://t.example/a?passkey=1".into(),
        ]);
        assert_eq!(skipped, 2);
        assert_eq!(
            kept,
            [
                "http://tracker.example/announce",
                "https://t.example/a?passkey=1"
            ]
        );

        let (link, skipped) = filter_magnet_trackers(
            "magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567&dn=A%20B\
             &tr=udp%3A%2F%2Ft1%3A6969%2Fannounce&tr=http%3A%2F%2Ft2%2Fannounce\
             &tr.1=udp://t3:1/announce",
            is_udp_tracker,
        );
        assert_eq!(skipped, 2);
        assert_eq!(
            link,
            "magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567&dn=A%20B\
             &tr=http%3A%2F%2Ft2%2Fannounce"
        );
        let parsed = Magnet::parse(&link).unwrap();
        assert_eq!(parsed.trackers, ["http://t2/announce"]);
    }

    #[test]
    fn limits_in_kib_become_bytes_per_second() {
        assert_eq!(kib_to_bps(None), None);
        assert_eq!(kib_to_bps(Some(0)), None);
        assert_eq!(kib_to_bps(Some(1)), NonZeroU32::new(16 * 1024));
        assert_eq!(kib_to_bps(Some(256)), NonZeroU32::new(256 * 1024));
    }

    #[test]
    fn peer_upload_speed_uses_the_counter_delta_and_handles_resets() {
        let start = Instant::now();
        let sample = |millis, uploaded_bytes| PeerUploadSample {
            uploaded_bytes,
            at: start + Duration::from_millis(millis),
        };
        let first = sample(0, 1000);
        let second = sample(500, 1400);
        let reset = sample(1000, 100);
        assert_eq!(peer_upload_bps(None, first), 0);
        assert_eq!(peer_upload_bps(Some(first), second), 800);
        assert_eq!(peer_upload_bps(Some(second), reset), 0);
        assert_eq!(peer_upload_bps(Some(reset), sample(1250, 300)), 800);
        assert_eq!(peer_upload_bps(Some(reset), sample(1000, 300)), 0);
    }
}
