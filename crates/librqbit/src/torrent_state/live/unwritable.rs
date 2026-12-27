//! BoltTorrent (issue #121): a write that fails for a reason that passes by itself. An antivirus or a backup holds
//! the file for a moment, a share does not answer in time. The piece is given back and its file left alone for a while;
//! then the pieces of it are fetched again, with longer pauses, for about a minute. Only then the torrent stops
//! with the error. Nothing counts as written that was not: the piece begins anew.

use std::{
    ops::Range,
    time::{Duration, Instant},
};

use librqbit_core::lengths::{ChunkInfo, ValidPieceIndex};
use parking_lot::Mutex;
use tracing::warn;

use super::TorrentStateLive;
use crate::{torrent_state::check_progress::files_in, type_aliases::PeerHandle};

/// At least this long and this many times.
const FOR: Duration = Duration::from_secs(60);
const TIMES: u32 = 5;
const LONGEST_PAUSE: Duration = Duration::from_secs(15);

/// Whether what failed may work in a moment, with nobody doing anything: another program holds the file, or a share
/// is slow or away. Not a full disk, and not "access denied".
pub fn passes_by_itself(error: &anyhow::Error) -> bool {
    use std::io::ErrorKind as K;
    let passes = |e: &std::io::Error| {
        let kind = matches!(
            e.kind(),
            K::TimedOut | K::ResourceBusy | K::HostUnreachable | K::NetworkUnreachable | K::NetworkDown
        );
        // Held by another program (32, 33), then what a share says while it is away: not reachable (51), path not
        // found (53), busy (54), unexpected error (59), name gone (64), no answer in time (121), no way there (1231).
        let code = e.raw_os_error();
        kind || cfg!(windows) && matches!(code, Some(32 | 33 | 51 | 53 | 54 | 59 | 64 | 121 | 1231))
    };
    error.chain().any(|e| {
        #[cfg(unix)]
        if let Some(e) = e.downcast_ref::<nix::errno::Errno>() {
            return passes(&std::io::Error::from_raw_os_error(*e as i32));
        }
        e.downcast_ref::<std::io::Error>().is_some_and(passes)
    })
}

/// The files that could not be written to.
struct Failing {
    /// Their pieces.
    pieces: Vec<Range<u32>>,
    since: Instant,
    times: u32,
    /// Nobody asks for those pieces before.
    until: Instant,
}

#[derive(Default)]
pub(super) struct Unwritable(Mutex<Option<Failing>>);

#[derive(Debug, PartialEq, Eq)]
enum Next {
    /// Again after so long.
    Wait(Duration),
    /// What was on its way when it failed: the pause is on already.
    Waits,
    Stop,
}

impl Unwritable {
    fn failed(&self, pieces: Vec<Range<u32>>, now: Instant) -> Next {
        let mut g = self.0.lock();
        let failing = g.get_or_insert(Failing { pieces: Vec::new(), since: now, times: 0, until: now });
        for range in pieces {
            if !failing.pieces.contains(&range) {
                failing.pieces.push(range);
            }
        }
        if now < failing.until {
            return Next::Waits;
        }
        failing.times += 1;
        if failing.times > TIMES && now.duration_since(failing.since) >= FOR {
            return Next::Stop;
        }
        let pause = Duration::from_secs(1 << (failing.times - 1).min(4)).min(LONGEST_PAUSE);
        failing.until = now + pause;
        Next::Wait(pause)
    }

    /// A block of `piece` is on the disk: its files can be written to.
    fn worked(&self, piece: u32) {
        let mut g = self.0.lock();
        if let Some(failing) = &mut *g {
            failing.pieces.retain(|r| !r.contains(&piece));
            if failing.pieces.is_empty() {
                *g = None;
            }
        }
    }

    /// The pieces not to ask for now.
    pub(super) fn held(&self) -> Vec<Range<u32>> {
        match &*self.0.lock() {
            Some(failing) if Instant::now() < failing.until => failing.pieces.clone(),
            _ => Vec::new(),
        }
    }
}

pub(super) fn is_held(held: &[Range<u32>], piece: ValidPieceIndex) -> bool {
    held.iter().any(|r| r.contains(&piece.get()))
}

impl TorrentStateLive {
    pub(super) fn block_written(&self, block: &ChunkInfo) {
        self.unwritable.worked(block.piece_index.get());
    }

    /// `block` from `addr` could not be written. Ok: its piece is to be given back (`give_back`) and comes again.
    /// Else the torrent stops.
    pub(super) fn block_not_written(&self, block: &ChunkInfo, error: anyhow::Error) -> anyhow::Result<()> {
        if passes_by_itself(&error) {
            let infos = &self.metadata.file_infos;
            let start = self.lengths.chunk_absolute_offset(block);
            let files = files_in(infos, start, start + u64::from(block.size));
            let pieces = files.filter(|(_, f)| !f.attrs.padding).map(|(_, f)| f.piece_range.clone());
            match self.unwritable.failed(pieces.collect(), Instant::now()) {
                Next::Waits => return Ok(()),
                Next::Wait(pause) => {
                    warn!(
                        id = self.shared.id,
                        info_hash = ?self.shared.info_hash,
                        "could not write to the disk, trying again in {pause:?}: {error:#}"
                    );
                    self.start("write_again", async move |state| {
                        tokio::time::sleep(pause).await;
                        state.new_pieces_notify.notify_waiters();
                        Ok(())
                    });
                    return Ok(());
                }
                Next::Stop => {}
            }
        }
        tracing::error!(
            id = self.shared.id,
            info_hash = ?self.shared.info_hash,
            "FATAL: error writing chunk to disk: {error:#}"
        );
        self.on_fatal_error(error)
    }

    /// Gives back a piece `addr` could not deliver, or that could not be written, if it still holds it.
    pub(super) fn give_back(&self, addr: PeerHandle, piece: ValidPieceIndex) {
        {
            let mut g = self.lock_write("give_back");
            if let Ok(pieces) = g.get_pieces_mut()
                && pieces.get_inflight(piece).is_some_and(|i| i.peer == addr)
            {
                pieces.take_inflight(piece);
                pieces.mark_piece_hash_failed(piece);
            }
        }
        self.new_pieces_notify.notify_waiters();
    }
}

#[cfg(test)]
// One file, the pieces it lies in.
#[allow(clippy::single_range_in_vec_init)]
mod tests {
    use super::*;

    #[test]
    fn a_file_is_tried_for_a_minute_and_a_success_starts_it_over() {
        let (u, start) = (Unwritable::default(), Instant::now());
        let at = |secs| start + Duration::from_secs(secs);
        let secs = |s| Next::Wait(Duration::from_secs(s));
        let mut now = 0;
        for pause in [1, 2, 4, 8, 15, 15, 15] {
            assert_eq!(u.failed(vec![0..4], at(now)), secs(pause));
            assert_eq!(u.failed(vec![0..4], at(now)), Next::Waits, "on its way already");
            now += pause;
        }
        assert_eq!(u.failed(vec![0..4], at(now)), Next::Stop, "after {now} s");
        // Another file does not make up for this one.
        u.worked(9);
        assert_eq!(u.failed(vec![0..4], at(now)), Next::Stop);
        u.worked(3);
        assert_eq!(u.failed(vec![0..4], at(now)), secs(1));
        // One failure long ago is no reason to stop at the next.
        assert_eq!(u.failed(vec![0..4], at(now + 600)), secs(2));
    }

    #[test]
    fn what_passes_by_itself() {
        use std::io::{Error, ErrorKind};
        let passes = |e: Error| passes_by_itself(&anyhow::Error::from(e).context("error writing"));
        assert!(passes(ErrorKind::TimedOut.into()));
        assert!(!passes(ErrorKind::StorageFull.into()) && !passes(ErrorKind::PermissionDenied.into()));
        assert!(!passes_by_itself(&anyhow::anyhow!("the file is closed")));
        #[cfg(windows)]
        for (code, is) in [(32, true), (33, true), (64, true), (5, false), (112, false), (39, false), (2, false)] {
            assert_eq!(passes(Error::from_raw_os_error(code)), is, "{code}");
        }
        #[cfg(unix)]
        {
            use nix::errno::Errno;
            let passes = |e: Errno| passes_by_itself(&anyhow::Error::from(e).context("error calling pwritev"));
            assert!(passes(Errno::ETIMEDOUT) && passes(Errno::EBUSY));
            assert!(!passes(Errno::ENOSPC) && !passes(Errno::EACCES));
        }
    }
}
