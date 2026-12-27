//! BoltTorrent: how fast a live torrent sends and receives, measured ten times a second while
//! something moves. One task of the session goes over all of them
//! (`Session::start_measuring_torrents`).

use std::{
    sync::{Arc, Weak, atomic::Ordering},
    time::{Duration, Instant},
};

use librqbit_core::speed_estimator::WINDOW;

use super::TorrentStateLive;

pub(crate) const STEP: Duration = Duration::from_millis(100);
/// Nothing moved for as long as the window of the speeds: both are 0.
#[allow(clippy::cast_possible_truncation)] // five thousand
const REST_MS: u32 = WINDOW.as_millis() as u32;

pub(crate) struct Measured {
    torrent: Weak<TorrentStateLive>,
    /// Received and sent, at the last step.
    moved: [u64; 2],
    /// How long nothing has moved, milliseconds: no more is counted than makes a rest.
    still_ms: u32,
}

impl Measured {
    pub(super) fn new(torrent: &Arc<TorrentStateLive>) -> Self {
        Self { torrent: Arc::downgrade(torrent), moved: [0; 2], still_ms: 0 }
    }

    pub(crate) fn torrent(&self) -> Option<Arc<TorrentStateLive>> {
        self.torrent.upgrade()
    }

    /// Takes the next step, `step` after the last one; false when the torrent is live no more.
    pub(crate) fn measure(&mut self, now: Instant, step: Duration) -> bool {
        let Some(t) = self.torrent.upgrade() else {
            return false;
        };
        let moved = [&t.stats.fetched_bytes, &t.stats.uploaded_bytes]
            .map(|bytes| bytes.load(Ordering::Relaxed));
        if moved != self.moved {
            if self.still_ms >= REST_MS {
                t.down_speed_estimator.rested(self.moved[0], now, step);
                t.up_speed_estimator.rested(self.moved[1], now, step);
            }
            (self.moved, self.still_ms) = (moved, 0);
        } else if self.still_ms >= REST_MS {
            return true;
        } else {
            let step = u32::try_from(step.as_millis()).unwrap_or(REST_MS);
            self.still_ms = self.still_ms.saturating_add(step).min(REST_MS);
            if self.still_ms == REST_MS {
                t.down_speed_estimator.reset();
                t.up_speed_estimator.reset();
                return true;
            }
        }
        let remaining = {
            let g = t.lock_read("get_remaining_bytes");
            g.get_chunks().ok().map(|chunks| chunks.get_remaining_bytes())
        };
        if remaining.is_some() {
            t.down_speed_estimator.add_snapshot(moved[0], remaining, now);
            t.up_speed_estimator.add_snapshot(moved[1], None, now);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AddTorrent, AddTorrentOptions, CreateTorrentOptions, Session, SessionOptions};

    /// A torrent that moved something is measured until its speeds are 0, however long the steps are, then it rests; what
    /// moves after that is a speed over the whole window again.
    #[tokio::test]
    async fn a_torrent_rests_when_the_window_is_over() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.bin");
        std::fs::write(&file, vec![7u8; 100_000]).unwrap();
        let spawner = crate::spawn_utils::BlockingSpawner::new(1);
        let made = crate::create_torrent(&file, CreateTorrentOptions::default(), &spawner).await.unwrap();
        let options = SessionOptions {
            disable_persistence_restore: true,
            persistence: None,
            listen: None,
            dht: None,
            disable_trackers: true,
            disable_local_service_discovery: true,
            ..Default::default()
        };
        let session = Session::new_with_opts(dir.path().into(), options).await.unwrap();
        let options = AddTorrentOptions {
            overwrite: true,
            output_folder: Some(dir.path().to_str().unwrap().to_owned()),
            ..Default::default()
        };
        let added = session.add_torrent(AddTorrent::from_bytes(made.as_bytes().unwrap()), Some(options)).await;
        let handle = added.unwrap().into_handle().unwrap();
        let live = handle.live_wait_initializing(Duration::from_secs(20)).await.unwrap();
        // The session's own task would measure it too.
        session.stats.measured.lock().clear();

        for step in [STEP, STEP * 3 / 2] {
            let mut measured = Measured::new(&live);
            live.down_speed_estimator.reset();
            live.up_speed_estimator.reset();
            let up = || live.up_speed_estimator.bps();
            let mut now = Instant::now();
            let mut go = |time: Duration, bytes: u64| {
                let till = now + time;
                while now < till {
                    now += step;
                    live.stats.uploaded_bytes.fetch_add(bytes, Ordering::Relaxed);
                    assert!(measured.measure(now, step));
                }
                measured.still_ms
            };
            let a_step = 1000 * u64::try_from(step.as_millis()).unwrap();
            go(Duration::from_secs(8), a_step);
            assert!(up().abs_diff(1_000_000) < 1000, "{}", up());
            assert!(go(Duration::from_secs(3), 0) < REST_MS && up() > 0);
            assert_eq!(go(Duration::from_millis(2200), 0), REST_MS);
            assert_eq!(up(), 0);
            // It rests, and is told nothing. Then one step moves something: its bytes over the five seconds.
            go(Duration::from_secs(60), 0);
            go(step, 50_000);
            assert_eq!(up(), 10_000);
            go(Duration::from_secs(7), a_step);
            assert!(up().abs_diff(1_000_000) < 1000, "{}", up());
        }
        session.stop().await;
    }
}
