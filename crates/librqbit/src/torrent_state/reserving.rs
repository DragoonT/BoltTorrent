//! BoltTorrent (issue #176): the room for whole files is taken on their drive before anything is
//! downloaded into them. On a slow drive that lasts for minutes: how far it is, for whoever shows the
//! torrent.

use std::time::{Duration, Instant};

use parking_lot::Mutex;
use serde::Serialize;

/// Shorter than this it is not told of: a state that comes and goes says nothing.
const TOLD_AFTER: Duration = Duration::from_secs(1);

/// How far the room for the files is taken, in bytes (`TorrentStats::reserving`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct ReservedRoom {
    pub done: u64,
    pub total: u64,
}

struct Run {
    since: Instant,
    /// Of the files that are done.
    before: u64,
    room: ReservedRoom,
}

#[derive(Default)]
pub(crate) struct Reserving(Mutex<Option<Box<Run>>>);

/// Ends the run it began.
pub(crate) struct Begun<'a>(Option<&'a Reserving>);

impl Drop for Begun<'_> {
    fn drop(&mut self) {
        if let Some(of) = self.0 {
            *of.0.lock() = None;
        }
    }
}

impl Reserving {
    /// Room for `total` bytes is taken from now on. Within another run it is a part of that one.
    pub(crate) fn begin(&self, total: u64) -> Begun<'_> {
        let mut run = self.0.lock();
        if run.is_some() || total == 0 {
            return Begun(None);
        }
        let room = ReservedRoom { done: 0, total };
        *run = Some(Box::new(Run { since: Instant::now(), before: 0, room }));
        Begun(Some(self))
    }

    /// So many bytes of the file under way have their room.
    pub(crate) fn reached(&self, of_file: u64) {
        if let Some(run) = &mut *self.0.lock() {
            run.room.done = (run.before + of_file).min(run.room.total);
        }
    }

    /// A file of `length` is done with.
    pub(crate) fn file_done(&self, length: u64) {
        if let Some(run) = &mut *self.0.lock() {
            run.before += length;
            run.room.done = run.before.min(run.room.total);
        }
    }

    /// None while nothing is taken, or not for long yet.
    pub(crate) fn told(&self) -> Option<ReservedRoom> {
        self.0.lock().as_ref().filter(|r| r.since.elapsed() >= TOLD_AFTER).map(|r| r.room)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_one_is_not_told_of_and_a_part_does_not_end_the_whole() {
        let r = Reserving::default();
        let whole = r.begin(100);
        r.reached(40);
        assert_eq!(r.told(), None, "it has just begun");
        r.0.lock().as_mut().unwrap().since -= TOLD_AFTER;
        assert_eq!(r.told(), Some(ReservedRoom { done: 40, total: 100 }));
        drop(r.begin(60));
        r.file_done(60);
        r.reached(70);
        assert_eq!(r.told(), Some(ReservedRoom { done: 100, total: 100 }), "never past its end");
        drop(whole);
        assert_eq!(r.told(), None);
        drop(r.begin(0));
        assert!(r.0.lock().is_none());
    }
}
