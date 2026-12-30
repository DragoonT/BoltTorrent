//! Which pieces of the new torrent are known from the old one, by the two .torrent files and what the old one
//! had. Nothing on the disk is asked here.

use std::collections::{BTreeMap, HashMap};

use bytes::Bytes;
use librqbit::{NameRules, TorrentLayout, torrent_from_bytes};

/// What of a .torrent says where its bytes lie and what they are.
pub(super) struct Side {
    pub layout: TorrentLayout,
    /// The SHA-1 of each piece one after the other; empty in a torrent of v2 alone.
    v1: Vec<u8>,
    /// By file index: the root of a file's hashes (v2 and hybrid torrents).
    roots: HashMap<usize, [u8; 32]>,
}

impl Side {
    pub fn of(bytes: &Bytes, rules: NameRules) -> anyhow::Result<Self> {
        let layout = TorrentLayout::of(bytes.clone(), rules)?;
        let meta = torrent_from_bytes(bytes).map_err(|e| anyhow::anyhow!("Invalid .torrent file ({e})"))?;
        let info = meta.info.data.validate_with(rules).map_err(|e| anyhow::anyhow!("Corrupt .torrent file: {e}"))?;
        let v1 = match info.has_v1_hashes() {
            true => (0..layout.pieces).filter_map(|p| info.info().get_hash(p)).flatten().copied().collect(),
            false => Vec::new(),
        };
        let roots = info.v2().into_iter().flat_map(|v2| v2.files.iter().map(|f| (f.file_index, f.root))).collect();
        Ok(Self { layout, v1, roots })
    }

    pub fn root(&self, index: usize) -> Option<&[u8; 32]> {
        self.roots.get(&index)
    }

    fn hash(&self, piece: u32) -> Option<&[u8]> {
        let at = piece as usize * 20;
        self.v1.get(at..at + 20)
    }

    fn range(&self, piece: u32) -> (u64, u64) {
        let start = u64::from(piece) * u64::from(self.layout.piece_length);
        (start, (start + u64::from(self.layout.piece_length)).min(self.layout.total_length))
    }

    /// What piece `piece` is made of, in its order; empty files left out.
    fn segments(&self, piece: u32) -> Vec<Segment> {
        let (start, end) = self.range(piece);
        let files = &self.layout.files;
        let first = files.partition_point(|f| f.offset_in_torrent + f.len <= start);
        files
            .iter()
            .enumerate()
            .skip(first)
            .take_while(|(_, f)| f.offset_in_torrent < end)
            .filter(|(_, f)| f.len > 0)
            .map(|(index, f)| {
                let from = start.max(f.offset_in_torrent);
                Segment {
                    file: (!f.attrs.padding).then_some(index),
                    from: from - f.offset_in_torrent,
                    len: end.min(f.offset_in_torrent + f.len) - from,
                }
            })
            .collect()
    }

    /// How much of file `index` is in this piece.
    pub fn bytes_in(&self, piece: u32, index: usize) -> u64 {
        self.segments(piece).iter().filter(|s| s.file == Some(index)).map(|s| s.len).sum()
    }

    /// The pieces with a byte of `from..to` of file `index`.
    fn covering(&self, index: usize, from: u64, to: u64) -> std::ops::Range<u32> {
        let at = self.layout.files[index].offset_in_torrent;
        let piece = |byte: u64| u32::try_from(byte / u64::from(self.layout.piece_length)).unwrap_or(u32::MAX);
        piece(at + from)..piece(at + to - 1) + 1
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Segment {
    /// None: padding.
    file: Option<usize>,
    from: u64,
    len: u64,
}

/// What the old torrent had, as a restart would believe it.
#[derive(Default, Clone)]
pub(super) struct Had {
    /// The saved bitfield; empty: nothing is known.
    pub have: Vec<u8>,
    /// A piece that is not in it is not there. Otherwise it was not read yet.
    pub lacks: bool,
    /// Marked complete by hand (issue #29): nobody has read it.
    pub by_hand: bool,
}

pub(super) fn has(map: &[u8], piece: u32) -> bool {
    map.get(piece as usize / 8).is_some_and(|b| b & (0x80 >> (piece % 8)) != 0)
}

fn set(map: &mut [u8], piece: u32) {
    map[piece as usize / 8] |= 0x80 >> (piece % 8);
}

pub(super) fn clear(map: &mut [u8], piece: u32) {
    map[piece as usize / 8] &= !(0x80 >> (piece % 8));
}

/// The pieces of the new torrent.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Known {
    pub have: Box<[u8]>,
    /// Neither here nor known to be missing: what the disk has of them is read before anybody is asked for them.
    pub to_read: Box<[u8]>,
    /// Some of `have` were not proven by a hash, only by the name and the size of their file.
    pub on_trust: bool,
}

/// The file `index` of the old torrent is file `new` of this map's key.
pub(super) type Pairs = BTreeMap<usize, usize>;

/// Files of the new torrent whose bytes at the very places the old one had them have another hash: another file under
/// the same name with the same size.
pub(super) fn differing(new: &Side, old: &Side, pairs: &Pairs) -> Vec<usize> {
    let differs = |(&index, &was): (&usize, &usize)| match (new.root(index), old.root(was)) {
        (Some(a), Some(b)) => a != b,
        _ => new.layout.pieces_of_file(index).any(|piece| {
            let segments = new.segments(piece);
            segments.iter().all(|s| s.file.is_none_or(|f| f == index))
                && same_piece(new, old, pairs, piece, &segments).is_some_and(|(_, same)| !same)
        }),
    };
    pairs.iter().filter(|p| differs(*p)).map(|(index, _)| *index).collect()
}

/// The piece of the old torrent made of the same bytes of the same files, and whether its hash is the same.
fn same_piece(new: &Side, old: &Side, pairs: &Pairs, piece: u32, segments: &[Segment]) -> Option<(u32, bool)> {
    let hash = new.hash(piece)?;
    let length = u64::from(new.layout.piece_length);
    if new.layout.piece_length != old.layout.piece_length {
        return None;
    }
    let mut before = 0;
    let first = segments.iter().find(|s| {
        before += if s.file.is_none() { s.len } else { 0 };
        s.file.is_some()
    })?;
    let was = *pairs.get(&first.file?)?;
    let start = (old.layout.files.get(was)?.offset_in_torrent + first.from).checked_sub(before)?;
    if start % length != 0 {
        return None;
    }
    let there = u32::try_from(start / length).ok()?;
    let mut now = Vec::with_capacity(segments.len());
    for s in segments {
        let file = match s.file {
            Some(file) => Some(*pairs.get(&file)?),
            None => None,
        };
        now.push(Segment { file, ..*s });
    }
    // How far into a pad file a piece begins is of no matter: it is all zeros.
    let bare = |list: Vec<Segment>| -> Vec<Segment> {
        list.into_iter().map(|s| if s.file.is_none() { Segment { from: 0, ..s } } else { s }).collect()
    };
    (bare(old.segments(there)) == bare(now)).then(|| (there, old.hash(there) == Some(hash)))
}

/// The pieces of `new` that `had` tells of. `trust`: a file of the same name and size whose every piece was right is
/// taken for the same one where the hashes cannot be compared. `is_there`: the bytes `from..to` of a file of `new` are
/// on the disk, in a file that is as long as it was.
pub(super) fn known(
    new: &Side,
    old: &Side,
    pairs: &Pairs,
    had: &Had,
    trust: bool,
    is_there: impl Fn(usize, u64, u64) -> bool,
) -> Known {
    let pieces = new.layout.pieces;
    let none = || vec![0u8; (pieces as usize).div_ceil(8)].into_boxed_slice();
    let mut out = Known { have: none(), to_read: none(), on_trust: false };
    let mut whole: HashMap<usize, bool> = HashMap::new();
    for piece in 0..pieces {
        let segments = new.segments(piece);
        let files = || segments.iter().filter_map(|s| Some((s.file?, s)));
        let compared = same_piece(new, old, pairs, piece, &segments);
        let mut state = State::Unknown;
        if let Some((was, true)) = compared {
            state = had.of(was..was + 1);
        }
        // With another hash some file in it is not the same, whatever its name and size say (a corrected .nfo).
        let is_other = matches!(compared, Some((_, false)));
        if state == State::Unknown && !is_other {
            // Each file by itself: all of them have to be known.
            state = files().map(|(index, s)| {
                let Some(&was) = pairs.get(&index) else { return State::Unknown };
                let is_same = new.root(index).is_some_and(|root| old.root(was) == Some(root));
                if is_same {
                    let by_root = had.of(old.covering(was, s.from, s.from + s.len));
                    if by_root != State::Unknown {
                        return by_root;
                    }
                }
                let mut all_had = || {
                    let mut all = old.layout.pieces_of_file(was);
                    *whole.entry(was).or_insert_with(|| all.all(|p| has(&had.have, p)))
                };
                if trust && all_had() { State::Trusted } else { State::Unknown }
            })
            .max()
            .unwrap_or(State::Unknown);
        }
        // By hand, and pieces may be taken so: hashed before their first upload.
        if state == State::ByHand {
            state = if trust { State::Trusted } else { State::Unknown };
        }
        let is_here = || files().all(|(index, s)| is_there(index, s.from, s.from + s.len));
        match state {
            State::Here | State::Trusted if is_here() => {
                out.on_trust |= state == State::Trusted;
                set(&mut out.have, piece);
            }
            State::Missing => {}
            _ => set(&mut out.to_read, piece),
        }
    }
    out
}

/// What is known of some bytes. The worst of several is the greatest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum State {
    /// Read and right.
    Here,
    ByHand,
    Trusted,
    Unknown,
    Missing,
}

impl Had {
    /// Of bytes proven to be the same as those of these pieces of the old torrent.
    fn of(&self, mut pieces: std::ops::Range<u32>) -> State {
        match pieces.all(|p| has(&self.have, p)) {
            true if self.by_hand => State::ByHand,
            true => State::Here,
            false if self.lacks && !self.by_hand => State::Missing,
            false => State::Unknown,
        }
    }
}

#[cfg(test)]
#[path = "pieces_tests.rs"]
mod tests;
