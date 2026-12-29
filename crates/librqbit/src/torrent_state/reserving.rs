//! BoltTorrent (issue #176): the room for whole files is taken on their drive before anything is
//! downloaded into them. On a slow drive that lasts for minutes: how far it is, for whoever shows the
//! torrent.

use std::time::{Duration, Instant};

use parking_lot::Mutex;
use serde::Serialize;

use super::{
    ManagedTorrentShared, TorrentMetadata,
    paused::{log_sized, own_change, to_be_sized},
};
use crate::storage::{Portions, TorrentStorage};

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
    /// Issue #181: when a portion or a file was last done, and the file under way.
    moved: Option<Instant>,
    file: Option<usize>,
    /// That file gets its room in one piece: nothing is heard of it until it is over.
    at_once: bool,
    /// Of the files that are done.
    before: u64,
    room: ReservedRoom,
}

#[derive(Default)]
pub(crate) struct Reserving(Mutex<Option<Box<Run>>>);

/// Issue #181: what a torrent does with the disk now, in bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DiskWork {
    pub done: u64,
    pub total: u64,
    /// The file under way, by index.
    pub file: Option<usize>,
    pub since: Instant,
    /// When something of it was last done.
    pub moved: Option<Instant>,
    /// The drive does it in one piece: until that is over there is nothing to tell.
    pub at_once: bool,
}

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
        *run = Some(Box::new(Run {
            since: Instant::now(),
            moved: None,
            file: None,
            at_once: false,
            before: 0,
            room,
        }));
        Begun(Some(self))
    }

    /// So many bytes of the file under way have their room.
    pub(crate) fn reached(&self, of_file: u64) {
        if let Some(run) = &mut *self.0.lock() {
            run.room.done = (run.before + of_file).min(run.room.total);
            run.moved = Some(Instant::now());
        }
    }

    /// A file of `length` is done with.
    pub(crate) fn file_done(&self, length: u64) {
        if let Some(run) = &mut *self.0.lock() {
            run.before += length;
            run.room.done = run.before.min(run.room.total);
            (run.file, run.at_once) = (None, false);
            if length > 0 {
                run.moved = Some(Instant::now());
            }
        }
    }

    /// So much is to come after the files that are done: some were chosen or unchosen meanwhile.
    pub(crate) fn to_come(&self, bytes: u64) {
        if let Some(run) = &mut *self.0.lock() {
            run.room.total = run.before + bytes;
        }
    }

    /// The room for this file comes now.
    fn file(&self, file: usize, at_once: bool) {
        if let Some(run) = &mut *self.0.lock() {
            (run.file, run.at_once) = (Some(file), at_once);
        }
    }

    /// What is done now, however short that is (issue #181).
    pub(crate) fn work(&self) -> Option<DiskWork> {
        self.0.lock().as_ref().map(|run| DiskWork {
            done: run.room.done,
            total: run.room.total,
            file: run.file,
            since: run.since,
            moved: run.moved,
            at_once: run.at_once,
        })
    }

    /// Room is taken now, however short that is.
    pub(crate) fn is_on(&self) -> bool {
        self.0.lock().is_some()
    }

    /// None while nothing is taken, or not for long yet.
    pub(crate) fn told(&self) -> Option<ReservedRoom> {
        self.0.lock().as_ref().filter(|r| r.since.elapsed() >= TOLD_AFTER).map(|r| r.room)
    }
}

/// `paused::size_chosen_files` where that takes the room too. Each portion has a place of its own among the
/// jobs of the disk: the other torrents need those, and all of it can last. Between two of them it is asked
/// whether the torrent still `runs` and the file is still `wanted`. Returns the files that did not get all.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn size_in_portions(
    shared: &ManagedTorrentShared,
    metadata: &TorrentMetadata,
    files: &dyn TorrentStorage,
    chosen: &[usize],
    on_disk: Option<&[Option<u64>]>,
    keeps_tail: impl Fn(usize) -> bool,
    runs: impl Fn() -> bool,
    wanted: impl Fn(usize) -> bool,
) -> Vec<usize> {
    let to_do = |idx: usize| {
        let length = metadata.file_infos.get(idx).filter(|f| !f.attrs.padding).map_or(0, |f| f.len);
        let there = on_disk.and_then(|all| all.get(idx).copied().flatten());
        if there == Some(length) { 0 } else { length }
    };
    let _run = shared.reserving.begin(chosen.iter().map(|i| to_do(*i)).sum());
    let mut left = Vec::new();
    for &idx in chosen {
        if !runs() || !wanted(idx) {
            shared.reserving.file_done(to_do(idx));
            left.push(idx);
            continue;
        }
        let Some(fi) = to_be_sized(metadata, files, idx, on_disk, keeps_tail(idx)) else {
            shared.reserving.file_done(to_do(idx));
            continue;
        };
        shared.reserving.file(idx, !files.takes_portions(idx, fi.len));
        let _ours = own_change(shared, files, idx, fi.len, on_disk);
        let now = Instant::now();
        let mut at = Portions::default();
        let sized = loop {
            let portion = || files.size_portion(idx, fi.len, &mut at);
            if let Err(e) = shared.spawner.block_in_place_with_semaphore(portion).await {
                // Whoever stopped it has taken the files away by now.
                break runs().then_some(Err(e));
            }
            if at.done >= fi.len {
                break Some(Ok(()));
            }
            shared.reserving.reached(at.done);
            if !runs() {
                break None;
            }
            if !wanted(idx) {
                let back = || files.give_room_back(idx);
                shared.spawner.block_in_place_with_semaphore(back).await;
                break None;
            }
        };
        shared.reserving.file_done(to_do(idx));
        match sized {
            Some(sized) => log_sized(shared, fi, sized, now),
            None => left.push(idx),
        }
    }
    left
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
        r.to_come(200);
        assert_eq!(r.told().unwrap().total, 260);
        drop(whole);
        assert_eq!(r.told(), None);
        drop(r.begin(0));
        assert!(r.0.lock().is_none());
    }
}
