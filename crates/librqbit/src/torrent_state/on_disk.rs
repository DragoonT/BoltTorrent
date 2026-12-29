//! BoltTorrent (issue #32): what a check knows without reading a byte. A piece with a byte in a
//! file that is on no disk, or past the end of a file shorter than it should be, is missing,
//! whatever a saved bitfield says of it: it is not read. A download none of whose files are there
//! reads nothing at all and needs no check slot.

use std::{
    ops::Range,
    time::{Duration, Instant},
};

use bitvec::{order::Msb0, slice::BitSlice};
use librqbit_core::lengths::{Lengths, ValidPieceIndex};

use super::check_progress::files_in;
use crate::{
    file_info::FileInfo,
    storage::{DoesNotSay, FileStamp, TorrentStorage},
    type_aliases::BF,
};

/// What one look at each file found.
pub(crate) struct Looked {
    /// The length of each file on the disk now, as the storage says: None for a file that is under
    /// none of its names. A file the storage cannot say about (an error, a storage that does not
    /// know) counts as there and whole: its pieces are read, never taken for missing.
    pub(crate) lengths: Vec<Option<u64>>,
    /// The stamp of each file, where the storage can tell (issue #72).
    pub(crate) stamps: Vec<Option<FileStamp>>,
    /// False when there was a file the storage could not say about.
    pub(crate) all_asked: bool,
}

pub(crate) fn look_now(storage: &dyn TorrentStorage, files: &[FileInfo]) -> Looked {
    let mut looked = Looked {
        lengths: Vec::with_capacity(files.len()),
        stamps: Vec::with_capacity(files.len()),
        all_asked: true,
    };
    for (index, f) in files.iter().enumerate() {
        let (length, stamp) = if f.attrs.padding || f.len == 0 {
            (Some(f.len), None)
        } else {
            match storage.look_on_disk(index) {
                Ok(there) => (there.map(|t| t.length), there.and_then(|t| t.stamp)),
                Err(e) => {
                    tracing::debug!(index, "could not look at the file, it will be read: {e:#}");
                    looked.all_asked = false;
                    (Some(f.len), None)
                }
            }
        };
        looked.lengths.push(length);
        looked.stamps.push(stamp);
    }
    looked
}

/// The pieces with a byte that is on no disk, by `on_disk` (`look_now`).
pub(crate) fn missing_pieces(lengths: &Lengths, files: &[FileInfo], on_disk: &[Option<u64>]) -> BF {
    let mut missing = BF::from_boxed_slice(vec![0u8; lengths.piece_bitfield_bytes()].into());
    for (f, there) in files.iter().zip(on_disk) {
        if f.attrs.padding || f.len == 0 {
            continue;
        }
        let have = there.unwrap_or(0).min(f.len);
        if have == f.len {
            continue;
        }
        for piece in lengths.iter_pieces_within_offset(f.offset_in_torrent + have, f.len - have) {
            if let Some(mut bit) = missing.get_mut(piece as usize) {
                *bit = true;
            }
        }
    }
    missing
}

/// Issue #34: the pieces of files deleted from the disk that no other file needs are missing too,
/// although what is kept of those files is there (`TorrentStorage::gone_from_disk`).
pub(crate) fn mark_gone(
    missing: &mut BF,
    lengths: &Lengths,
    files: &[FileInfo],
    storage: &dyn TorrentStorage,
) {
    for (index, f) in files.iter().enumerate() {
        if f.attrs.padding || f.len == 0 {
            continue;
        }
        let Some(gone) = storage.gone_from_disk(index).filter(|g| !g.is_empty()) else {
            continue;
        };
        let from = f.offset_in_torrent + gone.start;
        for piece in lengths.iter_pieces_within_offset(from, gone.end - gone.start) {
            if let Some(mut bit) = missing.get_mut(piece as usize) {
                *bit = true;
            }
        }
    }
}

/// Issue #190: those of `pieces` that something was written to in each of their files, as the drive tells without a
/// read. None that lies in a file of which it cannot tell. A part nobody wrote to is passed over with one question.
pub(crate) fn written_pieces(
    mut pieces: BF,
    lengths: &Lengths,
    files: &[FileInfo],
    storage: &dyn TorrentStorage,
) -> BF {
    for (index, f) in files.iter().enumerate().filter(|(_, f)| !f.attrs.padding && f.len > 0) {
        if !f.piece_range_usize().any(|p| pieces[p]) {
            continue;
        }
        if !storage.has_holes(index) {
            pieces[f.piece_range_usize()].fill(false);
            continue;
        }
        // Nothing was written before this byte since the place last asked about.
        let mut written = 0;
        for piece in f.piece_range.clone().filter_map(|p| lengths.validate_piece_index(p)) {
            if !pieces[piece.get_usize()] {
                continue;
            }
            let start = lengths.piece_offset(piece);
            let end = (start + u64::from(lengths.piece_length(piece))).min(f.offset_in_torrent + f.len);
            let (from, to) = (start.max(f.offset_in_torrent) - f.offset_in_torrent, end - f.offset_in_torrent);
            if written <= from {
                written = storage.next_written(index, from..f.len).unwrap_or(u64::MAX);
            }
            if written >= to {
                pieces.set(piece.get_usize(), false);
            }
        }
    }
    pieces
}

/// How long a drive that was pulled out may still seem to be there, by the names of its files.
const UNTIL_IT_IS_GONE: Duration = Duration::from_secs(1);
/// After such a wait, read errors are not waited for again so soon.
const BETWEEN_WAITS: Duration = Duration::from_secs(30);

/// Issue #190: what a read that failed says of the disk. A place that cannot be read holds nothing, and is
/// downloaded again. A drive that went away in the middle of a check fails every read after it too, and nothing on
/// it is missing.
#[derive(Default)]
pub(crate) struct ReadErrors {
    waited: Option<Instant>,
}

impl ReadErrors {
    /// The bytes `at` of the torrent could not be read. An error: the drive of their files is away. Blocks.
    pub(crate) fn ensure_drive(
        &mut self,
        storage: &dyn TorrentStorage,
        files: &[FileInfo],
        at: Range<u64>,
    ) -> anyhow::Result<()> {
        let is_there = |index| match storage.look_on_disk(index) {
            Err(e) if e.is::<DoesNotSay>() => Ok(false),
            there => there.map(|there| there.is_some()),
        };
        for (index, _) in files_in(files, at.start, at.end).filter(|(_, f)| !f.attrs.padding) {
            if is_there(index)?
                && self.waited.is_none_or(|waited| waited.elapsed() > BETWEEN_WAITS)
            {
                std::thread::sleep(UNTIL_IT_IS_GONE);
                self.waited = Some(Instant::now());
                is_there(index)?;
            }
        }
        Ok(())
    }

    pub(crate) fn ensure_drive_of(
        &mut self,
        storage: &dyn TorrentStorage,
        files: &[FileInfo],
        lengths: &Lengths,
        piece: ValidPieceIndex,
    ) -> anyhow::Result<()> {
        let start = lengths.piece_offset(piece);
        self.ensure_drive(storage, files, start..start + u64::from(lengths.piece_length(piece)))
    }
}

/// Every piece of the torrent is missing: there is nothing to read.
pub(crate) fn all_missing(lengths: &Lengths, missing: &BF) -> bool {
    missing.count_ones() >= lengths.total_pieces() as usize
}

/// A saved bitfield that has a piece known to be missing was saved for other files than the
/// ones there now: it cannot be trusted with anything.
pub(crate) fn claims_missing(have: &BitSlice<u8, Msb0>, missing: &BF) -> bool {
    have.iter_ones().any(|p| missing.get(p).is_some_and(|b| *b))
}

/// The files with a byte on no disk (`CheckProgress::mark_unreadable`, as a read of them would
/// have found).
pub(crate) fn short_files<'a>(
    files: &'a [FileInfo],
    on_disk: &'a [Option<u64>],
) -> impl Iterator<Item = usize> + 'a {
    files
        .iter()
        .zip(on_disk)
        .enumerate()
        .filter(|(_, (f, there))| {
            !f.attrs.padding && f.len > 0 && there.unwrap_or(0) < f.len
        })
        .map(|(i, _)| i)
}

/// The files the caller found on no disk (`AddTorrentOptions::absent_files`) are every file with
/// bytes of its own: a check would read nothing.
pub(crate) fn nothing_expected(files: &[FileInfo], absent: &[usize]) -> bool {
    files
        .iter()
        .enumerate()
        .all(|(i, f)| f.attrs.padding || f.len == 0 || absent.contains(&i))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use crate::file_info::FileInfo;

    use super::*;

    /// Files of these lengths one after another, `padding` the ones that are pad files.
    fn files(lens: &[u64], padding: &[usize], piece: u32) -> (Lengths, Vec<FileInfo>) {
        let total: u64 = lens.iter().sum();
        let lengths = Lengths::new(total, piece).unwrap();
        let mut offset = 0;
        let infos = lens
            .iter()
            .enumerate()
            .map(|(i, &len)| {
                let mut f = FileInfo {
                    relative_filename: PathBuf::from(format!("{i}")),
                    offset_in_torrent: offset,
                    piece_range: lengths.iter_pieces_within_offset(offset, len),
                    attrs: Default::default(),
                    len,
                };
                f.attrs.padding = padding.contains(&i);
                offset += len;
                f
            })
            .collect();
        (lengths, infos)
    }

    fn ones(bf: &BF) -> Vec<usize> {
        bf.iter_ones().collect()
    }

    #[test]
    fn a_piece_is_missing_when_a_byte_of_it_is_on_no_disk() {
        // Pieces of 10: a = 0..25 (pieces 0, 1, 2), b = 25..40 (2, 3), c = 40..45 (4).
        let (lengths, infos) = files(&[25, 15, 5], &[], 10);
        // All there and whole: nothing known.
        let whole = [Some(25), Some(15), Some(5)];
        assert!(ones(&missing_pieces(&lengths, &infos, &whole)).is_empty());
        // b gone: its pieces, the one it shares with a included.
        let m = missing_pieces(&lengths, &infos, &[Some(25), None, Some(5)]);
        assert_eq!(ones(&m), [2, 3]);
        assert!(!all_missing(&lengths, &m));
        // a cut at 12: from piece 1 on, up to its end (piece 2, shared with b).
        let m = missing_pieces(&lengths, &infos, &[Some(12), Some(15), Some(5)]);
        assert_eq!(ones(&m), [1, 2]);
        // Cut exactly at a piece's end: that piece is whole.
        let m = missing_pieces(&lengths, &infos, &[Some(10), Some(15), Some(5)]);
        assert_eq!(ones(&m), [1, 2]);
        // Longer than it should be: what is there of it is read.
        let m = missing_pieces(&lengths, &infos, &[Some(99), Some(15), Some(5)]);
        assert!(ones(&m).is_empty());
        // None there, or there but empty: every piece, nothing to read.
        let m = missing_pieces(&lengths, &infos, &[None, Some(0), None]);
        assert_eq!(ones(&m), [0, 1, 2, 3, 4]);
        assert!(all_missing(&lengths, &m));
        assert_eq!(short_files(&infos, &[Some(12), Some(15), None]).collect::<Vec<_>>(), [0, 2]);
    }

    #[test]
    fn pad_files_and_empty_files_are_never_missing() {
        // a = 0..6, pad = 6..10, empty, b = 10..14.
        let (lengths, infos) = files(&[6, 4, 0, 4], &[1], 10);
        let m = missing_pieces(&lengths, &infos, &[Some(6), None, None, None]);
        assert_eq!(ones(&m), [1]);
        assert!(nothing_expected(&infos, &[0, 3]));
        assert!(!nothing_expected(&infos, &[0]));
        assert!(!nothing_expected(&infos, &[1, 2, 3]));
    }

    #[test]
    fn a_saved_bitfield_with_a_missing_piece_is_stale() {
        let (lengths, infos) = files(&[25, 15, 5], &[], 10);
        let m = missing_pieces(&lengths, &infos, &[Some(25), None, Some(5)]);
        let mut have = BF::from_boxed_slice(vec![0u8; lengths.piece_bitfield_bytes()].into());
        have.set(0, true);
        have.set(4, true);
        assert!(!claims_missing(&have, &m));
        have.set(3, true);
        assert!(claims_missing(&have, &m));
    }
}
