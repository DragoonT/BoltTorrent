//! BoltTorrent (issue #54): what a saved piece map is worth when a file left out is not where it
//! was. The files left out lie on the disk only in part, for the pieces they share with chosen
//! ones, under a name that asks to be deleted; another client keeps them in a folder of its own. One
//! that is gone or cut short takes with it the pieces it lies in and nothing else: every piece that
//! lies wholly in chosen files is as good as it was, and is not read again.
//!
//! What still makes the whole map worthless is a chosen file that is gone, cut short or grown: then
//! these are other files than the map was made for (`on_disk::claims_missing`,
//! `upload_gate::trustworthy_bitfield`), and all of them are read.
//!
//! A piece lost that way was whole when the map was made, so the parts of it in the files that stay
//! are whole. That is remembered (`chunk_tracker::Vouched`, `<hash>.border` next to the map): the
//! torrent is finished without the piece. A check of every file settles it anew: a file keeps its
//! part only while every piece of its own is found whole.

use bitvec::{order::Msb0, slice::BitSlice};
use librqbit_core::lengths::Lengths;
use serde_derive::{Deserialize, Serialize};

use super::check_progress::files_in;
use crate::{
    chunk_tracker::{Vouched, no_pieces},
    file_info::FileInfo,
    type_aliases::BF,
};

/// What is saved of the border pieces of a torrent.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct SavedBorders {
    /// The pieces that lack bytes of files left out, with the files whose part is whole.
    #[serde(default)]
    pub(crate) lacking: Vouched,
    /// A map had these whole, and every file is to be read now: what is not found of them for want
    /// of a file left out was whole in the others.
    #[serde(default)]
    pub(crate) claimed: Vouched,
}

impl SavedBorders {
    pub(crate) fn is_empty(&self) -> bool {
        self.lacking.is_empty() && self.claimed.is_empty()
    }
}

/// The files of a torrent as a check sees them: which are chosen, and how long each is on the disk.
pub(crate) struct LeftOut<'a> {
    pub(crate) lengths: &'a Lengths,
    pub(crate) files: &'a [FileInfo],
    pub(crate) chosen: Option<&'a [usize]>,
    /// By file; None for one that is on no disk (`on_disk::lengths_now`).
    pub(crate) on_disk: &'a [Option<u64>],
}

/// Pieces of a saved map that are not here after all, because of files left out.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Lost {
    pub(crate) pieces: Vec<u32>,
    /// Of them, those that chosen files lie in, and whose parts are whole.
    pub(crate) vouched: Vouched,
}

impl LeftOut<'_> {
    pub(crate) fn is_chosen(&self, index: usize) -> bool {
        self.chosen.is_none_or(|c| c.contains(&index))
    }

    fn is_left_out(&self, index: usize) -> bool {
        self.files
            .get(index)
            .is_some_and(|f| !f.attrs.padding && f.len > 0 && !self.is_chosen(index))
    }

    /// The files (padding left out) with a byte in the piece, and where their part of it ends.
    fn files_of(&self, piece: u32) -> impl Iterator<Item = (usize, u64)> + '_ {
        let start = u64::from(piece) * u64::from(self.lengths.default_piece_length());
        let end = start + u64::from(self.lengths.default_piece_length());
        files_in(self.files, start, end)
            .filter(|(_, f)| !f.attrs.padding)
            .map(move |(i, f)| (i, end.min(f.offset_in_torrent + f.len) - f.offset_in_torrent))
    }

    /// The bytes of `index` up to `end` are on the disk, in a file that can be the torrent's.
    fn has_part(&self, index: usize, end: u64) -> bool {
        self.files.get(index).is_some_and(|f| {
            self.on_disk.get(index).copied().flatten().is_some_and(|len| len >= end && len <= f.len)
        })
    }

    /// A file left out is longer than the torrent says: it is another one.
    pub(crate) fn has_longer(&self) -> bool {
        self.files.iter().zip(self.on_disk).enumerate().any(|(index, (f, there))| {
            there.is_some_and(|len| len > f.len) && self.is_left_out(index)
        })
    }

    /// No chosen file lies in the piece but those in `files`.
    pub(crate) fn covers_chosen(&self, piece: u32, files: &[usize]) -> bool {
        self.files_of(piece).all(|(i, _)| !self.is_chosen(i) || files.contains(&i))
    }

    /// The pieces that lie in a file left out, and in a chosen one too when `shared`.
    fn border_pieces(&self, shared: bool) -> BF {
        let mut out = no_pieces(self.lengths);
        for index in (0..self.files.len()).filter(|i| self.is_left_out(*i)) {
            let range = self.files[index].piece_range_usize();
            if !shared {
                out[range].fill(true);
                continue;
            }
            // The others are the file's own.
            for piece in [range.start, range.end - 1] {
                let mut files = self.files_of(u32::try_from(piece).unwrap_or(u32::MAX));
                if files.any(|(i, _)| self.is_chosen(i)) {
                    out.set(piece, true);
                }
            }
        }
        out
    }

    /// The pieces of `have` with a byte in a file left out.
    pub(crate) fn claimed_borders(&self, have: &BitSlice<u8, Msb0>) -> BF {
        let mut borders = self.border_pieces(false);
        borders &= have;
        borders
    }

    /// Of the pieces of a map, those that chosen files share with files left out, with the files
    /// that have their part of it on the disk now.
    pub(crate) fn claims(&self, have: &BitSlice<u8, Msb0>) -> Vouched {
        self.border_pieces(true)
            .iter_ones()
            .filter(|p| have.get(*p).is_some_and(|b| *b))
            .filter_map(|p| {
                let piece = u32::try_from(p).ok()?;
                let files: Vec<usize> = self
                    .files_of(piece)
                    .filter(|(i, end)| self.has_part(*i, *end))
                    .map(|(i, _)| i)
                    .collect();
                files.iter().any(|i| self.is_chosen(*i)).then_some((piece, files))
            })
            .collect()
    }

    /// The pieces of the map `have` that lie in a file left out which is gone, too short for them
    /// or longer than the torrent says. None: a chosen file lacks bytes of a piece of the map.
    pub(crate) fn lost(&self, have: &BitSlice<u8, Msb0>) -> Option<Lost> {
        let mut out = Lost::default();
        for piece in have.iter_ones().filter_map(|p| u32::try_from(p).ok()) {
            if self.files_of(piece).all(|(i, end)| self.has_part(i, end)) {
                continue;
            }
            let short = |i: usize, end: u64| self.on_disk.get(i).copied().flatten().unwrap_or(0) < end;
            if self.files_of(piece).any(|(i, end)| self.is_chosen(i) && short(i, end)) {
                return None;
            }
            if self.files_of(piece).any(|(i, end)| !self.is_chosen(i) && !self.has_part(i, end)) {
                out.pieces.push(piece);
            }
        }
        let mut lost = no_pieces(self.lengths);
        for piece in &out.pieces {
            lost.set(*piece as usize, true);
        }
        out.vouched = self.claims(&lost);
        Some(out)
    }

    /// Files whose every piece is one of `vouched` have none that says they are the same files as
    /// before: when the map turned out wrong, nothing is known of them.
    pub(crate) fn only_checkable(&self, vouched: Vouched) -> Vouched {
        let own = |index: usize| {
            self.files[index].piece_range.clone().any(|p| !vouched.contains_key(&p))
        };
        let checkable: Vec<bool> = (0..self.files.len()).map(own).collect();
        vouched
            .into_iter()
            .map(|(piece, mut files)| {
                files.retain(|i| checkable[*i]);
                (piece, files)
            })
            .filter(|(_, files)| !files.is_empty())
            .collect()
    }

    /// The border pieces saved as lacking bytes that are on the disk now: they may be read again.
    pub(crate) fn back(&self, saved: &SavedBorders, have: &BitSlice<u8, Msb0>) -> Vec<u32> {
        saved
            .lacking
            .keys()
            .copied()
            .filter(|p| *p < self.lengths.total_pieces() && !have[*p as usize])
            .filter(|p| self.files_of(*p).all(|(i, end)| self.has_part(i, end)))
            .collect()
    }

    /// What is known of the pieces that are not in `have` once the files were looked at.
    /// `read_all`: every piece was read for it, and a file one of whose own pieces is not whole is
    /// not the file it was.
    pub(crate) fn vouched(
        &self,
        saved: &SavedBorders,
        have: &BitSlice<u8, Msb0>,
        read_all: bool,
    ) -> Vouched {
        let known = |p: u32| saved.lacking.contains_key(&p) || saved.claimed.contains_key(&p);
        let is_same = |index: usize| {
            !read_all
                || self.files[index]
                    .piece_range
                    .clone()
                    .all(|p| have.get(p as usize).is_some_and(|b| *b) || known(p))
        };
        let gone = |p: u32| !self.files_of(p).all(|(i, end)| self.has_part(i, end));
        // Its bytes were there and it did not match: which file is damaged nobody can say.
        let claimed = saved.claimed.iter().filter(|(p, _)| gone(**p));
        let mut out = Vouched::new();
        for (piece, files) in claimed.chain(&saved.lacking) {
            if *piece >= self.lengths.total_pieces() || have[*piece as usize] {
                continue;
            }
            let parts: Vec<(usize, u64)> = self.files_of(*piece).collect();
            let whole: Vec<usize> = parts
                .iter()
                .filter(|(i, end)| files.contains(i) && self.has_part(*i, *end) && is_same(*i))
                .map(|(i, _)| *i)
                .collect();
            if !whole.is_empty() && whole.len() < parts.len() {
                out.insert(*piece, whole);
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    /// Files of these lengths one after another, in pieces of 10.
    fn files(lens: &[u64]) -> (Lengths, Vec<FileInfo>) {
        let lengths = Lengths::new(lens.iter().sum(), 10).unwrap();
        let mut offset = 0;
        let infos = lens
            .iter()
            .enumerate()
            .map(|(i, &len)| {
                offset += len;
                FileInfo {
                    relative_filename: PathBuf::from(format!("{i}")),
                    offset_in_torrent: offset - len,
                    piece_range: lengths.iter_pieces_within_offset(offset - len, len),
                    attrs: Default::default(),
                    len,
                }
            })
            .collect();
        (lengths, infos)
    }

    fn map(lengths: &Lengths, pieces: impl IntoIterator<Item = usize>) -> BF {
        let mut b = no_pieces(lengths);
        for p in pieces {
            b.set(p, true);
        }
        b
    }

    fn pieces(bits: &BF) -> Vec<usize> {
        bits.iter_ones().collect()
    }

    /// a = 0..25 (pieces 0-2), b = 25..58 (2-5), c = 58..80 (5-7), b left out.
    const LENS: [u64; 3] = [25, 33, 22];
    const CHOSEN: [usize; 2] = [0, 2];

    #[test]
    fn a_file_left_out_takes_only_its_own_pieces_out_of_the_map() {
        let (lengths, infos) = files(&LENS);
        let look = |on_disk: [Option<u64>; 3], have: &[usize]| {
            let l = LeftOut {
                lengths: &lengths,
                files: &infos,
                chosen: Some(&CHOSEN),
                on_disk: &on_disk,
            };
            l.lost(&map(&lengths, have.iter().copied()))
        };
        let have = [0, 1, 2, 5, 6, 7];
        // All there; the file left out as long as the last piece of it that is here needs.
        assert_eq!(look([Some(25), Some(33), Some(22)], &have), Some(Lost::default()));
        assert_eq!(look([Some(25), Some(5), Some(22)], &have[..3]), Some(Lost::default()));
        // Gone: both pieces it shares, whole in the files that stay.
        let lost = look([Some(25), None, Some(22)], &have).unwrap();
        assert_eq!(lost.pieces, [2, 5]);
        assert_eq!(lost.vouched, Vouched::from([(2, vec![0]), (5, vec![2])]));
        // Cut short: only what is past its end. One longer than it can be is not the torrent's.
        let lost = look([Some(25), Some(5), Some(22)], &have).unwrap();
        assert_eq!(lost.pieces, [5]);
        assert_eq!(look([Some(25), Some(34), Some(22)], &have).unwrap().pieces, [2, 5]);
        // A piece of its own is of no use to anybody else.
        let lost = look([Some(25), None, Some(22)], &[0, 1, 2, 3, 6, 7]).unwrap();
        assert_eq!((lost.pieces, lost.vouched.len()), (vec![2, 3], 1));
        // A chosen file gone, or too short for what the map has of it: no map.
        assert_eq!(look([None, Some(33), Some(22)], &have), None);
        assert_eq!(look([Some(24), None, Some(22)], &have), None);
        assert!(look([Some(24), Some(33), Some(22)], &[0, 1, 5]).is_some(), "not needed yet");
    }

    #[test]
    fn a_check_of_every_file_settles_what_is_known_of_the_borders() {
        let (lengths, infos) = files(&LENS);
        let gone = [Some(25), None, Some(22)];
        let l = |on_disk| LeftOut {
            lengths: &lengths,
            files: &infos,
            chosen: Some(&CHOSEN),
            on_disk,
        };
        let have = map(&lengths, [0, 1, 6, 7]);
        let claimed = l(&gone).claims(&map(&lengths, 0..8));
        assert_eq!(claimed, Vouched::from([(2, vec![0]), (5, vec![2])]));
        let saved = SavedBorders { claimed: claimed.clone(), ..Default::default() };
        assert_eq!(l(&gone).vouched(&saved, &have, true), claimed);
        // The last file is not the one it was: a piece of its own is bad.
        let bad = map(&lengths, [0, 1, 6]);
        assert_eq!(l(&gone).vouched(&saved, &bad, true), Vouched::from([(2, vec![0])]));
        assert_eq!(l(&gone).vouched(&saved, &bad, false), claimed, "still to be downloaded");
        // A file that is short now has no part.
        let short = [Some(20), None, Some(22)];
        assert_eq!(l(&short).vouched(&saved, &have, false), Vouched::from([(5, vec![2])]));
        // Its bytes are all there, and it does not match: needed. Known to lack them before: not.
        let there = [Some(25), Some(33), Some(22)];
        assert!(l(&there).vouched(&saved, &have, true).is_empty());
        let saved = SavedBorders { lacking: claimed.clone(), ..Default::default() };
        assert_eq!(l(&there).vouched(&saved, &have, true), claimed);
        assert_eq!(l(&there).back(&saved, &have), [2, 5]);
        assert!(l(&gone).back(&saved, &have).is_empty());
        // Here again: nothing to know of them.
        assert!(l(&there).vouched(&saved, &map(&lengths, 0..8), true).is_empty());
        // Of another torrent.
        let odd = SavedBorders { lacking: Vouched::from([(90, vec![0]), (0, vec![7])]), ..saved };
        assert!(l(&gone).vouched(&odd, &map(&lengths, []), false).is_empty());
    }

    #[test]
    fn a_small_file_has_no_piece_to_be_known_by() {
        // a = 0..4 and b = 4..7 in piece 0 with the start of c = 7..30; b left out.
        let (lengths, infos) = files(&[4, 3, 23]);
        let l = LeftOut {
            lengths: &lengths,
            files: &infos,
            chosen: Some(&[0, 2]),
            on_disk: &[Some(4), None, Some(23)],
        };
        let claims = l.claims(&map(&lengths, 0..3));
        assert_eq!(claims, Vouched::from([(0, vec![0, 2])]));
        assert_eq!(l.only_checkable(claims), Vouched::from([(0, vec![2])]));
        assert_eq!(pieces(&l.claimed_borders(&map(&lengths, 0..3))), [0]);
    }

    #[test]
    fn nothing_is_left_out_of_a_whole_torrent() {
        let (lengths, infos) = files(&LENS);
        let l = LeftOut {
            lengths: &lengths,
            files: &infos,
            chosen: None,
            on_disk: &[Some(25), Some(33), Some(22)],
        };
        let all = map(&lengths, 0..8);
        assert!(l.claims(&all).is_empty() && l.claimed_borders(&all).not_any());
        assert_eq!(l.lost(&all), Some(Lost::default()));
    }
}
