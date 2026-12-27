use std::{
    sync::{Arc, atomic::Ordering},
    time::{Duration, Instant},
};

use anyhow::Context;
use librqbit_core::speed_estimator::SpeedEstimator;
use parking_lot::Mutex;
use snapshot::SessionStatsSnapshot;
use tracing::debug_span;

use crate::{
    Session,
    torrent_state::{live::{SILENT_AFTER, speed::{self, Measured}}, peers::stats::AggregatePeerStatsAtomic},
};

mod seen_as;
pub mod snapshot;

gen_stats!(SessionCountersAtomic SessionCountersSnapshot, [
    fetched_bytes u64,
    uploaded_bytes u64,
    incoming u64,
    incoming_peers u64,
    incoming_public u64,
    blocked_incoming u64,
    blocked_outgoing u64,
    wasted_bytes u64,
    request_latency_ms u64,
    requests_answered u64
], []);

pub struct SessionStats {
    /// BoltTorrent (issue #157): `incoming` is every connection somebody opened to
    /// us; `incoming_peers` those that said the BitTorrent handshake, I2P aside, and
    /// `incoming_public` those of them that came from an address of the internet.
    pub counters: SessionCountersAtomic,
    pub peers: Arc<AggregatePeerStatsAtomic>,
    pub down_speed_estimator: SpeedEstimator,
    pub up_speed_estimator: SpeedEstimator,
    pub startup_time: Instant,
    /// BoltTorrent: the live torrents, whose speed is measured (`start_measuring_torrents`).
    pub(crate) measured: Mutex<Vec<Measured>>,
    /// BoltTorrent: the address that peers see us at.
    pub(crate) seen_as: Mutex<seen_as::SeenAs>,
}

impl SessionStats {
    pub fn new() -> Self {
        SessionStats {
            counters: Default::default(),
            peers: Default::default(),
            down_speed_estimator: Default::default(),
            up_speed_estimator: Default::default(),
            startup_time: Instant::now(),
            measured: Default::default(),
            seen_as: Default::default(),
        }
    }
}

impl Default for SessionStats {
    fn default() -> Self {
        Self::new()
    }
}

impl Session {
    /// BoltTorrent: how many of the peers heard last say that they see this session at `ip`.
    pub fn peers_that_see(&self, ip: std::net::IpAddr) -> usize {
        self.stats.seen_as.lock().at(ip)
    }

    pub(crate) fn start_speed_estimator_updater(self: &Arc<Self>) {
        self.spawn(
            debug_span!(parent: self.rs(), "speed_estimator"),
            "speed_estimator",
            {
                let s = Arc::downgrade(self);

                async move {
                    let mut i = tokio::time::interval(Duration::from_secs(1));
                    loop {
                        i.tick().await;
                        let s = s.upgrade().context("session is dead")?;
                        let now = Instant::now();
                        let fetched = s.stats.counters.fetched_bytes.load(Ordering::Relaxed);
                        let uploaded = s.stats.counters.uploaded_bytes.load(Ordering::Relaxed);
                        s.stats
                            .down_speed_estimator
                            .add_snapshot(fetched, None, now);
                        s.stats.up_speed_estimator.add_snapshot(uploaded, None, now);
                    }
                }
            },
        )
    }

    /// BoltTorrent: the speeds of all live torrents, in one task. A task of each, asleep for a
    /// tenth of a second at a time, woke the computer thirty thousand times a second for a list of
    /// three thousand torrents at rest.
    pub(crate) fn start_measuring_torrents(self: &Arc<Self>) {
        let stats = Arc::downgrade(&self.stats);
        self.spawn(debug_span!(parent: self.rs(), "torrent_speeds"), "torrent_speeds", async move {
            let mut last = Instant::now();
            let mut looked = last;
            loop {
                {
                    let stats = stats.upgrade().context("session is dead")?;
                    let now = Instant::now();
                    let step = now.duration_since(std::mem::replace(&mut last, now));
                    let mut measured = stats.measured.lock();
                    measured.retain_mut(|torrent| torrent.measure(now, step));
                    if now.duration_since(looked) >= SILENT_AFTER {
                        looked = now;
                        measured.iter().filter_map(Measured::torrent).for_each(|t| t.look_for_silent_peers());
                    }
                }
                tokio::time::sleep(speed::STEP).await;
            }
        })
    }

    pub fn stats_snapshot(&self) -> SessionStatsSnapshot {
        SessionStatsSnapshot::from((&*self.stats, self.connector.stats().snapshot()))
    }
}
