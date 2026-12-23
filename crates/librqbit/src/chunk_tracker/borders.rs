//! BoltTorrent (issue #54): border pieces. A piece in which a chosen file meets a file left out has
//! bytes of both. When the part of the file left out is on no disk any more, the piece cannot be put
//! together: it is not had, nobody is told of it, and it is asked for like any other. Yet nothing of
//! the chosen files is missing when their parts of it were whole while it was: such a piece does not
//! count as needed, and the torrent is finished without it.
//!
//! Which parts those are is vouched for by a piece map that had the piece whole
//! (`torrent_state/left_out.rs`), never by a guess: a piece that was never here is missing, whatever
//! lies on the disk. The parts vouched for are not written over when the piece comes again
//! (`live/border_writes.rs`).

use std::collections::{BTreeMap, BTreeSet};

use librqbit_core::lengths::ValidPieceIndex;

use crate::{file_info::FileInfo, torrent_state::check_progress::files_in, type_aliases::FileInfos};

use super::ChunkTracker;

/// By piece: the files (by index) whose part of it is known to be whole.
pub(crate) type Vouched = BTreeMap<u32, Vec<usize>>;

/// What is known of the pieces we lack for want of bytes of files left out.
#[derive(Debug, Default)]
pub(super) struct Borders {
    vouched: Vouched,
    /// Of them, the ones no chosen file lacks anything of, by the files chosen now.
    whole: BTreeSet<u32>,
}

impl ChunkTracker {
    /// Takes `vouched` for the pieces that are not here and wait for no check; what was known of
    /// others before is forgotten. `chosen`: the files chosen.
    pub(crate) fn set_borders(
        &mut self,
        vouched: Vouched,
        file_infos: &FileInfos,
        chosen: impl Fn(usize) -> bool,
    ) {
        for (piece, files) in std::mem::take(&mut self.borders).vouched {
            for index in files {
                self.uncount(piece, index, file_infos);
            }
        }
        let have = self.have.as_slice();
        let vouched: Vouched = vouched
            .into_iter()
            .filter(|(piece, _)| have.get(*piece as usize).is_some_and(|h| !*h))
            .filter(|(piece, _)| !self.unread.as_ref().is_some_and(|u| u.has(*piece as usize)))
            .collect();
        for (piece, files) in &vouched {
            for index in files {
                let part = self.part_of(*piece, file_infos.get(*index));
                if let Some(bytes) = self.per_file_bytes.get_mut(*index) {
                    *bytes += part;
                }
            }
        }
        self.borders.vouched = vouched;
        self.choose_borders(file_infos, chosen);
        self.hns = self.calc_hns();
    }

    /// Other files are chosen: which border pieces are still of no use to them.
    pub(super) fn choose_borders(&mut self, file_infos: &FileInfos, chosen: impl Fn(usize) -> bool) {
        let lengths = self.lengths;
        self.borders.whole = self
            .borders
            .vouched
            .iter()
            .filter(|(piece, files)| {
                let start = u64::from(**piece) * u64::from(lengths.default_piece_length());
                let end = start + u64::from(lengths.default_piece_length());
                files_in(file_infos, start, end)
                    .filter(|(index, f)| !f.attrs.padding && chosen(*index))
                    .all(|(index, _)| files.contains(&index))
            })
            .map(|(piece, _)| *piece)
            .collect();
    }

    /// Every file was read: what is known of a file that lacks a piece of its own is not true any
    /// more, nor is anything when `all`. What is left when something went.
    pub(crate) fn doubt_borders(&mut self, file_infos: &FileInfos, all: bool) -> Option<Vouched> {
        let have = self.have.as_slice();
        let is_same = |index: usize| {
            let mut own = file_infos.get(index).map(|f| f.piece_range.clone()).into_iter().flatten();
            !all && own.all(|p| have[p as usize] || self.borders.vouched.contains_key(&p))
        };
        let gone: Vec<(u32, usize)> = self
            .borders
            .vouched
            .iter()
            .flat_map(|(piece, files)| files.iter().map(move |index| (*piece, *index)))
            .filter(|(_, index)| !is_same(*index))
            .collect();
        if gone.is_empty() {
            return None;
        }
        for (piece, index) in gone {
            self.uncount(piece, index, file_infos);
            self.borders.whole.remove(&piece);
            if let Some(files) = self.borders.vouched.get_mut(&piece) {
                files.retain(|f| *f != index);
                if files.is_empty() {
                    self.borders.vouched.remove(&piece);
                }
            }
        }
        self.hns = self.calc_hns();
        Some(self.borders.vouched.clone())
    }

    fn uncount(&mut self, piece: u32, index: usize, file_infos: &FileInfos) {
        let part = self.part_of(piece, file_infos.get(index));
        if let Some(bytes) = self.per_file_bytes.get_mut(index) {
            *bytes = bytes.saturating_sub(part);
        }
    }

    fn part_of(&self, piece: u32, file: Option<&FileInfo>) -> u64 {
        file.map_or(0, |f| self.lengths.size_of_piece_in_file(piece, f.offset_in_torrent, f.len))
    }

    /// We lack this piece, and no chosen file lacks anything of it.
    pub(crate) fn is_border(&self, piece: usize) -> bool {
        !self.borders.whole.is_empty()
            && u32::try_from(piece).is_ok_and(|p| self.borders.whole.contains(&p))
            && self.have.as_slice().get(piece).is_some_and(|h| !*h)
    }

    /// Border pieces are still to be downloaded, when somebody has them.
    pub(crate) fn wants_borders(&self) -> bool {
        self.borders
            .whole
            .iter()
            .map(|p| *p as usize)
            .any(|p| self.selected[p] && !self.have.as_slice()[p] && !self.is_barred(p))
    }

    /// Issue #55: nobody is asked for these pieces until the torrent is started anew: a file they
    /// lie in cannot be written now. Those that are here are here, and one that is needed is.
    pub(crate) fn bar(&mut self, pieces: crate::type_aliases::BF) {
        for piece in pieces.iter_ones() {
            self.queue_pieces.set(piece, false);
        }
        self.barred = pieces.any().then_some(pieces);
    }

    pub(crate) fn is_barred(&self, piece: usize) -> bool {
        self.barred.as_ref().is_some_and(|b| b.get(piece).is_some_and(|b| *b))
    }

    /// How many chosen pieces are such ones.
    pub(crate) fn border_pieces(&self) -> u32 {
        let lacked = self.borders.whole.iter().filter(|p| self.is_border(**p as usize));
        u32::try_from(lacked.count()).unwrap_or(u32::MAX)
    }

    /// The files whose part of this piece is whole on the disk although we lack the piece.
    pub(crate) fn whole_parts(&self, piece: ValidPieceIndex) -> &[usize] {
        if self.is_piece_have(piece) {
            return &[];
        }
        self.borders.vouched.get(&piece.get()).map_or(&[], Vec::as_slice)
    }

    /// Counts the bytes `file` has in a piece that is here now, unless they were counted while it
    /// was not.
    pub(super) fn count_part(&mut self, piece: ValidPieceIndex, index: usize, file: &FileInfo) {
        if let Some(files) = self.borders.vouched.get_mut(&piece.get())
            && let Some(at) = files.iter().position(|f| *f == index)
        {
            files.swap_remove(at);
            if files.is_empty() {
                self.borders.vouched.remove(&piece.get());
                self.borders.whole.remove(&piece.get());
            }
            return;
        }
        self.per_file_bytes[index] += self.part_of(piece.get(), Some(file));
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use librqbit_core::{constants::CHUNK_SIZE, lengths::Lengths};

    use crate::{bitv::BitV, chunk_tracker::no_pieces, type_aliases::BF};

    use super::*;

    const PIECE: u64 = CHUNK_SIZE as u64 * 2;

    fn bits(lengths: &Lengths, set: &[usize]) -> BF {
        let mut b = no_pieces(lengths);
        for i in set {
            b.set(*i, true);
        }
        b
    }

    /// Three files of two and a half pieces, in the pieces 0-2, 2-4, 5-7.
    fn tracker(have: &[usize], chosen: &[usize]) -> (ChunkTracker, FileInfos) {
        let len = PIECE * 5 / 2;
        let lengths = Lengths::new(len * 3, CHUNK_SIZE * 2).unwrap();
        let files: FileInfos = (0..3u64)
            .map(|i| FileInfo {
                relative_filename: format!("{i}").into(),
                offset_in_torrent: i * len,
                piece_range: lengths.iter_pieces_within_offset(i * len, len),
                len,
                attrs: Default::default(),
            })
            .collect();
        let selected =
            super::super::compute_selected_pieces(&lengths, |i| chosen.contains(&i), &files);
        let ct = ChunkTracker::new(bits(&lengths, have).into_dyn(), selected, lengths, &files);
        (ct.unwrap(), files)
    }

    fn piece(ct: &ChunkTracker, id: u32) -> ValidPieceIndex {
        ct.lengths.validate_piece_index(id).unwrap()
    }

    #[test]
    fn a_torrent_is_finished_without_a_border_piece() {
        // The first file is chosen; piece 2 lies in the second one too.
        let (mut ct, files) = tracker(&[0, 1], &[0]);
        assert!(!ct.is_finished());
        ct.set_borders(Vouched::from([(2, vec![0])]), &files, |i| i == 0);
        assert!(ct.is_finished() && ct.wants_borders() && ct.is_border(2));
        assert_eq!((ct.border_pieces(), ct.get_remaining_bytes()), (1, 0));
        assert_eq!(ct.per_file_have_bytes(), [PIECE * 5 / 2, 0, 0], "the file has all of it");
        assert_eq!(ct.whole_parts(piece(&ct, 2)), [0]);
        assert!(!ct.is_piece_have(piece(&ct, 2)), "and nobody is told of the piece");
        assert!(ct.queue_pieces[2], "it is asked for all the same");

        // It comes: counted once.
        ct.mark_piece_downloaded(piece(&ct, 2));
        assert!(ct.is_finished() && !ct.wants_borders());
        assert_eq!(ct.border_pieces(), 0);
        assert!(ct.whole_parts(piece(&ct, 2)).is_empty());
        for (i, f) in files.iter().enumerate().take(2) {
            ct.update_file_have_on_piece_completed(piece(&ct, 2), i, f);
        }
        assert_eq!(ct.per_file_have_bytes(), [PIECE * 5 / 2, PIECE / 2, 0]);
        assert_eq!(ct.hns, ct.calc_hns());
    }

    #[test]
    fn a_border_piece_is_needed_once_the_other_file_is_chosen() {
        let (mut ct, files) = tracker(&[0, 1], &[0]);
        ct.set_borders(Vouched::from([(2, vec![0])]), &files, |i| i == 0);
        let both: HashSet<usize> = [0, 1].into();
        ct.update_only_files(&files, &both).unwrap();
        assert!(!ct.is_finished() && !ct.is_border(2) && !ct.wants_borders());
        assert_eq!(ct.get_remaining_bytes(), PIECE * 3);
        assert_eq!(ct.whole_parts(piece(&ct, 2)), [0], "the first file's part is still whole");
        // And of no use again when it is not.
        ct.update_only_files(&files, &[0].into()).unwrap();
        assert!(ct.is_finished() && ct.wants_borders());
        assert_eq!(ct.hns, ct.calc_hns());
    }

    #[test]
    fn what_is_here_or_waits_for_its_check_is_no_border_piece() {
        let (mut ct, files) = tracker(&[0, 1, 2], &[0]);
        ct.set_borders(Vouched::from([(2, vec![0]), (99, vec![0])]), &files, |i| i == 0);
        assert!(!ct.wants_borders() && ct.borders.vouched.is_empty());
        assert_eq!(ct.per_file_have_bytes()[0], PIECE * 5 / 2);
        // Damaged later: needed like any other.
        assert!(ct.revoke_piece(piece(&ct, 2), &files));
        assert!(!ct.is_finished());

        let (mut ct, files) = tracker(&[0, 1], &[0]);
        ct.set_borders(Vouched::from([(2, vec![0])]), &files, |i| i == 0);
        // Forgotten: as if never known.
        ct.set_borders(Vouched::new(), &files, |i| i == 0);
        assert!(!ct.is_finished());
        assert_eq!(ct.per_file_have_bytes()[0], PIECE * 2);
        assert_eq!(ct.hns, ct.calc_hns());
    }

    #[test]
    fn a_barred_piece_is_asked_of_nobody() {
        let (mut ct, files) = tracker(&[0, 1], &[0]);
        ct.bar(bits(&ct.lengths, &[2]));
        assert!(!ct.queue_pieces[2] && !ct.is_finished(), "it is needed all the same");
        ct.mark_piece_broken_if_not_have(piece(&ct, 2));
        ct.queue_missing_pieces();
        ct.update_only_files(&files, &[0, 1].into()).unwrap();
        assert!(!ct.queue_pieces[2] && ct.queue_pieces[3]);
        ct.set_borders(Vouched::from([(2, vec![0])]), &files, |i| i == 0);
        assert!(!ct.wants_borders(), "nor is it waited for");
    }

    #[test]
    fn a_file_that_lacks_a_piece_of_its_own_is_not_vouched_for() {
        // The first and the last file are chosen; the pieces 2 and 5 are border ones.
        let (mut ct, files) = tracker(&[0, 1, 6], &[0, 2]);
        let vouched = Vouched::from([(2, vec![0]), (5, vec![2])]);
        ct.set_borders(vouched, &files, |i| i != 1);
        assert_eq!(ct.border_pieces(), 2);
        assert_eq!(ct.doubt_borders(&files, false), Some(Vouched::from([(2, vec![0])])));
        assert_eq!(ct.doubt_borders(&files, false), None);
        assert_eq!(ct.doubt_borders(&files, true), Some(Vouched::new()));
        assert!(!ct.wants_borders());
        assert_eq!(ct.per_file_have_bytes()[0], PIECE * 2);
        assert_eq!(ct.hns, ct.calc_hns());
    }
}
