use std::{
    collections::VecDeque,
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, Instant},
};

use parking_lot::Mutex;

/// BoltTorrent (issue #102): a speed is the average over this much real time, however often it is
/// told what has moved.
pub const WINDOW: Duration = Duration::from_secs(5);
/// Of what it is told it keeps one snapshot in so long; between two of them the bytes are taken to
/// have come evenly.
const APART: Duration = Duration::from_millis(800);
/// The most it keeps: those within the window, and the one before it.
const KEPT: usize = 8;
/// What came in the very first moment is no speed yet: it is spread over this much at least.
const LEAST: Duration = Duration::from_secs(1);

#[derive(Clone, Copy)]
struct ProgressSnapshot {
    progress_bytes: u64,
    instant: Instant,
}

/// Estimates download/upload speed in a sliding time window.
#[derive(Default)]
pub struct SpeedEstimator {
    /// Oldest first. The first may lie before the window, the second never does.
    snapshots: Mutex<VecDeque<ProgressSnapshot>>,
    bytes_per_second: AtomicU64,
    time_remaining_millis: AtomicU64,
}

/// Bytes moved in the window that ends with `now`, and how long it is.
fn moved(kept: &VecDeque<ProgressSnapshot>, now: ProgressSnapshot) -> Option<(f64, Duration)> {
    let first = kept.front()?;
    let since_first = now.instant.saturating_duration_since(first.instant);
    let all = now.progress_bytes.saturating_sub(first.progress_bytes) as f64;
    let over = since_first.saturating_sub(WINDOW);
    let Some(second) = kept.get(1).filter(|_| !over.is_zero()) else {
        return Some((all, since_first));
    };
    let after = now.progress_bytes.saturating_sub(second.progress_bytes) as f64;
    // Nothing for nearly the whole window: what is left of the last bytes is no speed.
    if after == 0. {
        return Some((0., WINDOW));
    }
    let step = second.instant.saturating_duration_since(first.instant);
    let gone = (all - after) * (over.as_secs_f64() / step.as_secs_f64()).min(1.);
    Some((all - gone, WINDOW))
}

impl SpeedEstimator {
    /// BoltTorrent (issue #46): what is measured starts anew, maybe from a smaller number. Also for a rest: nothing
    /// is kept of the steps before.
    pub fn reset(&self) {
        *self.snapshots.lock() = VecDeque::new();
        self.bytes_per_second.store(0, Ordering::Relaxed);
        self.time_remaining_millis.store(0, Ordering::Relaxed);
    }

    /// BoltTorrent: something moves at `now` after a rest longer than the window, whose steps were
    /// not told (`add_snapshot`): as if each had been, with nothing moved until the last, `step` ago.
    pub fn rested(&self, progress_bytes: u64, now: Instant, step: Duration) {
        let mut g = self.snapshots.lock();
        g.clear();
        g.reserve_exact(KEPT);
        let told = |ago| Some(ProgressSnapshot { progress_bytes, instant: now.checked_sub(ago)? });
        g.extend([WINDOW, step.min(WINDOW)].into_iter().filter_map(told));
    }

    pub fn time_remaining(&self) -> Option<Duration> {
        let tr = self.time_remaining_millis.load(Ordering::Relaxed);
        if tr == 0 {
            return None;
        }
        Some(Duration::from_millis(tr))
    }

    pub fn bps(&self) -> u64 {
        self.bytes_per_second.load(Ordering::Relaxed)
    }

    pub fn mbps(&self) -> f64 {
        self.bps() as f64 / 1024f64 / 1024f64
    }

    pub fn add_snapshot(
        &self,
        progress_bytes: u64,
        remaining_bytes: Option<u64>,
        instant: Instant,
    ) {
        let now = ProgressSnapshot {
            progress_bytes,
            instant,
        };
        let moved = {
            let mut g = self.snapshots.lock();
            let before = |s: &ProgressSnapshot| instant.saturating_duration_since(s.instant) >= WINDOW;
            while g.get(1).is_some_and(before) {
                g.pop_front();
            }
            let moved = moved(&g, now);
            if g.is_empty() {
                g.reserve_exact(KEPT);
            }
            if g.back().is_none_or(|last| instant.saturating_duration_since(last.instant) >= APART) {
                g.push_back(now);
            }
            moved
        };
        let Some((bytes, time)) = moved else { return };
        let bps = bytes / time.max(LEAST).as_secs_f64();

        let time_remaining_millis_rounded: u64 = if bps > 0. {
            let time_remaining_secs = remaining_bytes.unwrap_or_default() as f64 / bps;
            (time_remaining_secs * 1000f64) as u64
        } else {
            0
        };
        self.time_remaining_millis
            .store(time_remaining_millis_rounded, Ordering::Relaxed);
        self.bytes_per_second.store(bps.round() as u64, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEP: Duration = Duration::from_millis(100);

    /// Issue #102: ten times a second it is told of a transfer that comes in lumps, 4 MB every 400 ms.
    #[test]
    fn a_steady_transfer_in_lumps_has_a_steady_speed() {
        const LUMP: u64 = 4_000_000;
        let speed = SpeedEstimator::default();
        let start = Instant::now();
        let mut most = 0;
        for i in 0..200u32 {
            let bytes = u64::from(i / 4) * LUMP;
            speed.add_snapshot(bytes, Some(1_000_000_000 - bytes), start + STEP * i);
            let kept = speed.snapshots.lock();
            assert!(kept.len() <= KEPT && kept.capacity() == KEPT, "{} at {i}", kept.len());
            if i >= 50 {
                let off = speed.bps().abs_diff(10_000_000);
                assert!(off <= 900_000, "{} at {i}", speed.bps());
                let left = speed.time_remaining().unwrap().as_secs_f64();
                let real = (1_000_000_000 - bytes) as f64 / 1e7;
                assert!((left / real - 1.).abs() < 0.1, "{left} for {real} at {i}");
            }
            most = most.max(speed.bps());
        }
        assert!(most <= 11_000_000, "no leap at the start either: {most}");
    }

    /// The same speed whatever the rhythm it is told in, and a late look is no leap.
    #[test]
    fn the_rhythm_of_the_snapshots_does_not_matter() {
        for rhythm in [&[100u64][..], &[1000], &[990, 1010], &[30, 470, 2600], &[7000]] {
            let speed = SpeedEstimator::default();
            let start = Instant::now();
            let mut ms = 0;
            for step in rhythm.iter().cycle().take(200) {
                speed.add_snapshot(ms * 1000, None, start + Duration::from_millis(ms));
                assert!(ms < 1000 || speed.bps().abs_diff(1_000_000) <= 1, "{} at {ms}, {rhythm:?}", speed.bps());
                ms += step;
            }
        }
    }

    #[test]
    fn it_begins_soon_and_is_nothing_when_the_window_is_over() {
        let speed = SpeedEstimator::default();
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        speed.add_snapshot(0, Some(100), at(0));
        speed.add_snapshot(200_000, Some(100), at(200));
        assert_eq!(speed.bps(), 200_000, "seen at once, and no more than came");
        for ms in (300..=3000).step_by(100) {
            speed.add_snapshot(ms * 1000, Some(9), at(ms));
        }
        assert_eq!(speed.bps(), 1_000_000);
        // It stops: down, step by step, and 0 when the window has passed.
        let mut last = speed.bps();
        for ms in (3100..=8000).step_by(100) {
            speed.add_snapshot(3_000_000, Some(9), at(ms));
            assert!(speed.bps() <= last, "at {ms}");
            last = speed.bps();
            assert!(ms > 7000 || last > 0, "at {ms}");
        }
        assert_eq!((last, speed.time_remaining()), (0, None));
        // A smaller number than before is no speed, and nothing breaks.
        speed.add_snapshot(5, Some(9), at(8100));
        assert_eq!(speed.bps(), 0);
    }

    /// The speeds after a rest are those an estimator told of every step has.
    #[test]
    fn a_rest_needs_no_steps() {
        let (told, rested) = (SpeedEstimator::default(), SpeedEstimator::default());
        let start = Instant::now();
        let at = |i: u32| start + STEP * i;
        for i in 0..80 {
            told.add_snapshot(700, Some(9_000), at(i));
        }
        assert_eq!(told.bps(), 0);
        rested.rested(700, at(80), STEP);
        for (i, bytes) in [(80, 1_000), (81, 1_900), (82, 1_900), (83, 5_000), (100, 9_000), (120, 9_500)] {
            told.add_snapshot(bytes, Some(9_000), at(i));
            rested.add_snapshot(bytes, Some(9_000), at(i));
            assert!(told.bps() > 0);
            assert_eq!(told.bps(), rested.bps(), "at {i}");
            assert_eq!(told.time_remaining(), rested.time_remaining(), "at {i}");
        }
    }
}
