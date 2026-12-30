//! Pieces of 16 KiB, the files one after the other in the order of their names.

use std::path::Path;

use librqbit::{CreateTorrentOptions, TorrentFormat, create_torrent, spawn_utils::BlockingSpawner};

use super::*;

const P: usize = 16384;

async fn side(files: &[(&str, u8, usize)], format: TorrentFormat, piece: usize) -> Side {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("T");
    std::fs::create_dir(&root).unwrap();
    for (name, fill, len) in files {
        let bytes: Vec<u8> = (0..*len).map(|i| fill.wrapping_mul(31) ^ (i / 7 + i % 251) as u8).collect();
        std::fs::write(root.join(name), bytes).unwrap();
    }
    let opts = CreateTorrentOptions { piece_length: Some(piece as u32), format, ..Default::default() };
    let made = create_torrent(Path::new(&root), opts, &BlockingSpawner::new(1)).await.unwrap();
    Side::of(&made.as_bytes().unwrap(), NameRules::Utf8).unwrap()
}

/// The pieces of a map, `len` in all.
fn ones(map: &[u8], len: u32) -> Vec<u32> {
    (0..len).filter(|p| has(map, *p)).collect()
}

fn had(old: &Side, lacks: &[u32]) -> Had {
    let mut have = vec![0; (old.layout.pieces as usize).div_ceil(8)];
    (0..old.layout.pieces).filter(|p| !lacks.contains(p)).for_each(|p| set(&mut have, p));
    Had { have, lacks: true, by_hand: false }
}

/// Which pieces are here, which are to be read, and whether anything was taken on trust.
fn told(new: &Side, old: &Side, pairs: &Pairs, had: &Had, trust: bool) -> (Vec<u32>, Vec<u32>, bool) {
    let known = known(new, old, pairs, had, trust, |_, _, _| true);
    let n = new.layout.pieces;
    (ones(&known.have, n), ones(&known.to_read, n), known.on_trust)
}

/// a: 0-2 and a bit of 3, b: the rest of 3 to 5 and a bit; then c.
const A: (&str, u8, usize) = ("a", 1, 3 * P + 100);
const B: (&str, u8, usize) = ("b", 2, 2 * P + 300);
const C: (&str, u8, usize) = ("c", 3, 2 * P);

#[tokio::test]
async fn a_file_at_the_end_leaves_all_but_the_border() {
    let (old, new) = (side(&[A, B], TorrentFormat::V1, P).await, side(&[A, B, C], TorrentFormat::V1, P).await);
    let pairs = Pairs::from([(0, 0), (1, 1)]);
    assert_eq!(told(&new, &old, &pairs, &had(&old, &[]), false), (vec![0, 1, 2, 3, 4], vec![5, 6, 7], false));
    // What the old one lacked is missing here too, and not read; with pieces not read yet nobody knows.
    assert_eq!(told(&new, &old, &pairs, &had(&old, &[1, 3]), false).0, [0, 2, 4]);
    assert_eq!(told(&new, &old, &pairs, &had(&old, &[1, 3]), false).1, [5, 6, 7]);
    let unread = Had { lacks: false, ..had(&old, &[1, 3]) };
    assert_eq!(told(&new, &old, &pairs, &unread, false).1, [1, 3, 5, 6, 7]);
    // Marked complete by hand it proves nothing.
    let by_hand = Had { by_hand: true, ..had(&old, &[]) };
    assert_eq!(told(&new, &old, &pairs, &by_hand, false), (vec![], (0..8).collect(), false));
    assert_eq!(told(&new, &old, &pairs, &by_hand, true), (vec![0, 1, 2, 3, 4], vec![5, 6, 7], true));
}

#[tokio::test]
async fn the_last_piece_counts_when_nothing_comes_after_it() {
    let one = side(&[A, B], TorrentFormat::V1, P).await;
    let pairs = Pairs::from([(0, 0), (1, 1)]);
    assert_eq!(told(&one, &one, &pairs, &had(&one, &[]), false), ((0..6).collect(), vec![], false));
    // Only where the bytes are: a file that is not what it was says nothing.
    let known = known(&one, &one, &pairs, &had(&one, &[]), false, |index, _, _| index == 0);
    assert_eq!((ones(&known.have, 6), ones(&known.to_read, 6)), (vec![0, 1, 2], vec![3, 4, 5]));
}

#[tokio::test]
async fn borders_that_moved_are_read_or_taken_on_trust() {
    let (old, new) = (side(&[A, C], TorrentFormat::V1, P).await, side(&[A, B, C], TorrentFormat::V1, P).await);
    let pairs = Pairs::from([(0, 0), (2, 1)]);
    assert_eq!(told(&new, &old, &pairs, &had(&old, &[]), false).0, [0, 1, 2]);
    // c is in the pieces 5-7; the one b is in too is not known.
    assert_eq!(told(&new, &old, &pairs, &had(&old, &[]), true), (vec![0, 1, 2, 6, 7], vec![3, 4, 5], true));
    // Not one of whose pieces the old torrent lacked any.
    assert_eq!(told(&new, &old, &pairs, &had(&old, &[4]), true).0, [0, 1, 2]);
    // Moved by whole pieces, the hashes can be compared all the same.
    let (old, new) = (side(&[A, C], TorrentFormat::V1, P).await, side(&[("0", 9, P), A, C], TorrentFormat::V1, P).await);
    let pairs = Pairs::from([(1, 0), (2, 1)]);
    assert_eq!(told(&new, &old, &pairs, &had(&old, &[]), false), ((1..7).collect(), vec![0], false));
}

/// A small file changed and kept its size: no piece is its own, and the hash of the one it shares says it.
#[tokio::test]
async fn a_piece_with_another_hash_is_never_trusted() {
    let (nfo, corrected) = (("a.nfo", 5, 900), ("a.nfo", 6, 900));
    let old = side(&[A, nfo, B], TorrentFormat::V1, P).await;
    let new = side(&[A, corrected, B], TorrentFormat::V1, P).await;
    let pairs = Pairs::from([(0, 0), (1, 1), (2, 2)]);
    assert_eq!(differing(&new, &old, &pairs), [0; 0], "no file can be told by itself");
    for trust in [false, true] {
        assert_eq!(told(&new, &old, &pairs, &had(&old, &[]), trust), (vec![0, 1, 2, 4, 5], vec![3], false));
    }
}

/// The same name and size, other bytes: found by the hashes, and never trusted for its size.
#[tokio::test]
async fn another_file_under_the_same_name() {
    let other = ("a", 7, A.2);
    let (old, new) = (side(&[A, B], TorrentFormat::V1, P).await, side(&[other, B], TorrentFormat::V1, P).await);
    let pairs = Pairs::from([(0, 0), (1, 1)]);
    assert_eq!(differing(&new, &old, &pairs), [0]);
    // `Look::take` counts it among the changed ones then.
    let pairs = Pairs::from([(1, 1)]);
    assert_eq!(told(&new, &old, &pairs, &had(&old, &[]), true).0, [4, 5]);
}

#[tokio::test]
async fn a_root_knows_a_file_wherever_it_is_and_with_any_piece_size() {
    for format in [TorrentFormat::V2, TorrentFormat::Hybrid] {
        let (old, new) = (side(&[A, C], format, P).await, side(&[B, C, ("z", 1, A.2)], format, 2 * P).await);
        let named = |side: &Side, name: &str| {
            side.layout.files.iter().position(|f| f.relative_filename == Path::new(name)).unwrap()
        };
        let pairs = Pairs::from([(named(&new, "z"), named(&old, "a")), (named(&new, "c"), named(&old, "c"))]);
        let (have, read, on_trust) = told(&new, &old, &pairs, &had(&old, &[]), false);
        // b is in the pieces 0 and 1, c in 2, z in 3 and 4.
        assert_eq!((have, read, on_trust), (vec![2, 3, 4], vec![0, 1], false), "{format:?}");
        // Piece 1 of a was missing: the first of z is.
        assert_eq!(told(&new, &old, &pairs, &had(&old, &[1]), false), (vec![2, 4], vec![0, 1], false), "{format:?}");
    }
}
