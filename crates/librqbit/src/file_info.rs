use std::path::PathBuf;

use librqbit_core::torrent_metainfo::FileDetailsAttrs;

#[derive(Debug, Clone)]
pub struct FileInfo {
    pub relative_filename: PathBuf,
    pub offset_in_torrent: u64,
    pub piece_range: std::ops::Range<u32>,
    pub attrs: FileDetailsAttrs,
    pub len: u64,
}

// Iterate file pieces in the following order: first, last, everything else from start to end.
fn iter_piece_priorities(range: std::ops::Range<usize>) -> impl Iterator<Item = usize> {
    // First and last of each file first, then the rest of pieces in that file.
    let r = range;
    use std::iter::once;

    let first = once(r.start);
    let last = once(r.start + r.len().overflowing_sub(1).0); // it's ok if it repeats, doesn't matter
    let mid = r.clone().skip(1).take(r.len().overflowing_sub(2).0);

    // The take(r.len()) is to not yield start/end pieces in case of 0 and 1 lengths.
    first.chain(last).chain(mid).take(r.len())
}

impl FileInfo {
    pub fn piece_range_usize(&self) -> std::ops::Range<usize> {
        self.piece_range.start as usize..self.piece_range.end as usize
    }

    pub fn iter_piece_priorities(&self) -> impl Iterator<Item = usize> {
        iter_piece_priorities(self.piece_range_usize())
    }

    /// The pieces at both ends of the file, as qBittorrent's "first and last pieces first"
    /// picks them: 1 % of the file's pieces at each end, at least one.
    pub fn edge_pieces(&self) -> impl Iterator<Item = usize> {
        edge_pieces(self.piece_range_usize())
    }
}

fn edge_pieces(range: std::ops::Range<usize>) -> impl Iterator<Item = usize> {
    let n = range.len();
    let k = n.div_ceil(100).max(1).min(n);
    let head = range.start..range.start + k;
    let tail = (range.end - k).max(head.end)..range.end;
    head.chain(tail)
}

/// How a download picks the pieces it needs (pieces a stream waits for always come first).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct PieceOrder {
    /// Strictly in the torrent's order: files by their index (high-priority files first),
    /// each file from its first piece to its last.
    pub sequential: bool,
    /// The first and last pieces of every wanted file before all the others.
    pub first_last: bool,
}

impl PieceOrder {
    pub(crate) fn to_bits(self) -> u8 {
        u8::from(self.sequential) | (u8::from(self.first_last) << 1)
    }

    pub(crate) fn from_bits(bits: u8) -> Self {
        Self {
            sequential: bits & 1 != 0,
            first_last: bits & 2 != 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::iter_piece_priorities;

    #[test]
    fn test_iter_piece_priorities() {
        let it = |r: std::ops::Range<usize>| -> Vec<usize> { iter_piece_priorities(r).collect() };
        assert_eq!(it(0..0), Vec::<usize>::new());

        assert_eq!(it(0..1), vec![0]);
        assert_eq!(it(0..2), vec![0, 1]);
        assert_eq!(it(0..3), vec![0, 2, 1]);
        assert_eq!(it(0..4), vec![0, 3, 1, 2]);
    }

    #[test]
    fn test_edge_pieces() {
        let it = |r: std::ops::Range<usize>| -> Vec<usize> { super::edge_pieces(r).collect() };
        assert_eq!(it(0..0), Vec::<usize>::new());
        assert_eq!(it(5..6), vec![5]);
        assert_eq!(it(0..2), vec![0, 1]);
        assert_eq!(it(0..10), vec![0, 9]);
        assert_eq!(it(0..250), vec![0, 1, 2, 247, 248, 249]);
    }
}
