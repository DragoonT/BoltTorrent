//! What the window and the Web API see: a `Snapshot` with a row for each torrent, twice a second
//! and after each command.

use librqbit::TrackerStatus;

use super::*;
use crate::{
    status::{AirReach, DhtStats, IntakeReach, SessionStats, TrackerRow},
    store::DayPeak,
    telemetry::Observation,
};

impl Engine {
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
}

impl Shared {
    pub(super) fn publish(&self) {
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
        let at = self.lists(now, at_unix, settings);
        let mut rows = Vec::with_capacity(seeds.len());
        let mut total_up_speed_bps = 0u64;
        let mut total_down_speed_bps = 0u64;
        let mut tab_speeds = [(0u64, 0u64); 2];
        for seed in &seeds {
            let row = self.row(seed, sessions.get(seed.kind), &at, previous, samples);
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
        self.note_peak(now, air, intake);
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
            settings: at.settings,
            events_rev,
            sample: telemetry.sample(),
            blocklist_count: self
                .blocklist
                .lock()
                .as_ref()
                .map_or(0, |(_, list)| list.len()),
            startup,
            parts_gone: self.parts_gone(),
        }
    }

    fn lists(&self, now: SystemTime, at_unix: u64, settings: EngineSettings) -> Lists {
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
        // One after another, never in the literal below: a guard there lives to its end, and
        // these locks are not held together.
        let metadata = self.metadata.lock().clone();
        let errors = self.seed_errors.lock().clone();
        let verifying = self.verifying.lock().clone();
        let unloaded = self.unloaded();
        let asked = self.asked.all();
        Lists {
            now,
            at_unix,
            settings,
            metadata,
            errors,
            verifying,
            unloaded,
            asked,
            running,
            moves,
        }
    }

    fn row(
        &self,
        seed: &Seed,
        session: Option<&Arc<Session>>,
        at: &Lists,
        previous: &PeerUploadSamples,
        samples: &mut PeerUploadSamples,
    ) -> TorrentRow {
        let mut row = self.row_of_record(seed, at);
        if let Some(handle) = torrent_handle(session, &seed.info_hash) {
            row_in_session(&mut row, seed, &handle, at, previous, samples);
        }
        match at.moves.get(&seed.info_hash) {
            Some(&Some(fraction)) => row.state = SeedState::Moving { fraction },
            waits => row.move_waits = waits.is_some(),
        }
        // Its files are checked in a folder pointed at by hand (`relocate.rs`), out of its
        // session: the check's own state.
        if let Some(job) = at.verifying.get(&seed.info_hash) {
            row.state = SeedState::Checking {
                fraction: job.fraction(),
            };
            row.check = Some(checking::check_row(&job.check.stats(), &job.files));
            row.error = None;
        }
        row.file_check = self.file_checks.row(&seed.info_hash);
        if let Some(error) = at.errors.get(&seed.info_hash)
            && (seed.kind == Kind::Air || session.is_some())
        {
            row.state = SeedState::Error;
            row.error = Some(error.clone());
        }
        if seed.kind == Kind::Intake && !row.finished {
            row.queue_pos = Some(seed.queue_pos);
        }
        row
    }

    /// What the list itself says of a torrent.
    fn row_of_record(&self, seed: &Seed, at: &Lists) -> TorrentRow {
        let stopped = stopped_state(seed);
        let selected_bytes = selected_seed_bytes(seed, &at.metadata);
        let limits = crate::share::resolve(seed, &at.settings);
        TorrentRow {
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
            asked: at.asked.get(&seed.info_hash).map(|(_, what)| *what),
            category: seed.category.clone(),
            tags: seed.tags.clone(),
            kind: seed.kind,
            state: match seed.kind {
                Kind::Air => stopped.unwrap_or(SeedState::WaitingAdapter),
                // Its session runs and takes the list in steps: this one's turn comes.
                Kind::Intake if at.unloaded.contains(&seed.info_hash) => {
                    load::unloaded_state(seed)
                }
                Kind::Intake => stopped.unwrap_or(SeedState::WaitingNetwork),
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
            root: match at.metadata.get(&seed.info_hash) {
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
            up_hours: seed.up_hours.aligned(at.at_unix).to_vec(),
            ratio_limit: limits.ratio,
            pause_reason: seed.pause_reason,
            paused_with_all: seed.paused_with_all,
            super_seeding: seed.super_seeding,
            web_seeds: match (&seed.web_seeds, &seed.http_seeds) {
                (Some(web), Some(http)) => {
                    u32::try_from(web.len() + http.len()).unwrap_or(u32::MAX)
                }
                _ => at.metadata.get(&seed.info_hash).map_or(0, |meta| meta.web_seeds),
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
            info_hash_v2: at
                .metadata
                .get(&seed.info_hash)
                .and_then(|meta| meta.info_hash_v2.clone()),
            private: at.metadata.get(&seed.info_hash).is_some_and(|meta| meta.private),
            ..TorrentRow::default()
        }
    }

    /// The most a network moved in a second of this day.
    fn note_peak(&self, now: SystemTime, air: u64, intake: u64) {
        if air.max(intake) == 0 {
            return;
        }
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
}

/// The engine's lists at one moment, for the rows of a snapshot.
struct Lists {
    now: SystemTime,
    at_unix: u64,
    settings: EngineSettings,
    metadata: HashMap<String, Arc<Metainfo>>,
    errors: HashMap<String, String>,
    verifying: HashMap<String, Arc<relocate::Verifying>>,
    unloaded: HashSet<String>,
    asked: HashMap<String, (u64, Asked)>,
    /// How long each has been running, seconds.
    running: HashMap<String, u64>,
    /// Moving with how far it is, or only waiting for its turn.
    moves: HashMap<String, Option<f32>>,
}

/// The state of a torrent that somebody or something stopped.
fn stopped_state(seed: &Seed) -> Option<SeedState> {
    match seed.pause_reason {
        Some(PauseReason::Manual | PauseReason::DiskGuard | PauseReason::Session) => {
            Some(SeedState::Paused)
        }
        Some(PauseReason::Queue) => Some(SeedState::Queued),
        Some(PauseReason::Ratio) => Some(SeedState::Done),
        None => None,
    }
}

/// What the session of a torrent adds to its row.
fn row_in_session(
    row: &mut TorrentRow,
    seed: &Seed,
    handle: &ManagedTorrent,
    at: &Lists,
    previous: &PeerUploadSamples,
    samples: &mut PeerUploadSamples,
) {
    let stats = handle.stats();
    row.running_secs = at.running.get(&seed.info_hash).copied().unwrap_or(0);
    let rest = rest::row(&stats);
    row.rest = rest.as_ref().map(|(row, _)| *row);
    row.state = match stats.state {
        TorrentStatsState::Error => SeedState::Error,
        state => stopped_state(seed).unwrap_or_else(|| match state {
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
            None => stats.file_progress.iter().sum::<u64>().min(row.selected_bytes),
        };
    }
    row.error = stats.error.as_deref().map(sanitize);
    // Issue #9: the file the check reads now. One paused midway keeps its row (the
    // window says the check stopped); one paused before it read anything has none.
    let paused = checking::held(stats.state, seed.pause_reason.is_some());
    let meta = at.metadata.get(&seed.info_hash);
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
            row.peers = snapshot_peers(handle, previous, samples);
        }
        if stats.finished && row.peers_connected == 0 && stats.total_bytes > 0 {
            // Nobody's pieces to count, and none are missed.
            (row.availability, row.lone_pieces) = (Some(0.0), Some(0));
        } else if let Some(l) = handle.live() {
            let copies = l.piece_availability();
            row.availability = crate::peer_facts::distributed_copies(&copies);
            row.lone_pieces = handle.pieces_without_a_source(&copies).ok();
        }
    }
    let not_asked = TrackerStatus::default();
    handle.each_tracker(|url, known| {
        let t = known.unwrap_or(&not_asked);
        row.trackers.push(TrackerRow {
            host: host_of(url),
            seeders: t.seeders,
            leechers: t.leechers,
            last_ok_secs: t
                .last_ok
                .and_then(|ok| at.now.duration_since(ok).ok())
                .map(|d| d.as_secs()),
            next_announce_secs: next_announce_secs(t, at.now),
            error: t.error.as_deref().map(sanitize),
            contacted: t.last_attempt.is_some(),
            updating: t.request.strong_count() > 0,
            warning: t.warning.as_deref().map(sanitize),
            sent_peers: t.sent_peers,
        });
    });
    row.seeders = row.trackers.iter().filter_map(|t| t.seeders).max();
    row.leechers = row.trackers.iter().filter_map(|t| t.leechers).max();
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
    use std::time::UNIX_EPOCH;

    use super::*;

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
}
