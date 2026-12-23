//! What makes a download slow, in numbers: what "Why is it slow?" in the details and the search
//! for more peers (issue #53, `more_peers`) both go by, so the one never looks for peers where the
//! other names another reason.

/// Slower than this with a while to go, and a cause is looked for that a fast download hides.
pub const SLOW_BPS: u64 = 256 * 1024;
/// A download younger than this in its session: trackers and peers are still answering, after a
/// restart too, and the DHT is asked every minute as it is.
pub const YOUNG_SECS: u64 = 5 * 60;
/// A disk write waits this long on average, and the disk is what holds the download.
pub const DISK_WAIT_MS: u32 = 250;
/// Fewer disk jobs than this between two looks say nothing.
const ENOUGH_JOBS: u64 = 20;

/// `bps` is as good as `limit`: nine tenths of it or more.
pub fn reaches(bps: u64, limit: u64) -> bool {
    bps > 0 && bps.saturating_mul(10) >= limit.saturating_mul(9)
}

/// The same with a limit in KiB/s, as the settings have them.
pub fn at_limit(bps: u64, kib: u32) -> bool {
    reaches(bps, u64::from(kib) * 1024)
}

/// How long disk jobs wait for their turn, from the session's running totals.
#[derive(Debug, Default)]
pub struct DiskWait {
    /// Jobs that started and how long they waited in all (microseconds), at the last look.
    last: Option<(u64, u64)>,
}

impl DiskWait {
    /// The average wait of the jobs since the last look, milliseconds; None: too few to tell.
    pub fn look(&mut self, started_jobs: u64, wait_us_total: u64) -> Option<u32> {
        let (jobs, waited) = self.last.replace((started_jobs, wait_us_total))?;
        let jobs = started_jobs.checked_sub(jobs).filter(|n| *n >= ENOUGH_JOBS)?;
        u32::try_from(wait_us_total.saturating_sub(waited) / jobs / 1000).ok()
    }

    /// Nobody looked for a while: the next look begins anew.
    pub fn forget(&mut self) {
        self.last = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nine_tenths_of_a_limit_reach_it() {
        assert!(at_limit(900 * 1024, 1000) && !at_limit(899 * 1024, 1000));
        assert!(!at_limit(0, 0), "nothing reaches no limit");
        assert!(reaches(u64::MAX, u64::MAX));
    }

    #[test]
    fn the_disk_is_judged_by_enough_jobs() {
        let mut d = DiskWait::default();
        assert_eq!(d.look(100, 0), None, "one look tells nothing of now");
        assert_eq!(d.look(140, 40 * 400_000), Some(400));
        assert_eq!(d.look(145, 41 * 400_000), None, "five jobs are too few");
        assert_eq!(d.look(10, 0), None, "another session began to count");
        d.forget();
        assert_eq!(d.look(500, 0), None);
    }
}
