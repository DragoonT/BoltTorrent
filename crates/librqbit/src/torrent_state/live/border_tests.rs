//! Issue #54: pieces that a chosen file shares with a file left out, in a session with saved piece
//! data. Every file is a temporary one.

use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

use librqbit_core::hash_id::Id20;
use peer_binary_protocol::Piece;

use super::TorrentStateLive;
use crate::{
    AddTorrent, AddTorrentOptions, ManagedTorrent, Session, SessionOptions,
    SessionPersistenceConfig,
};

const PIECE: usize = 16384;
/// a in the pieces 0-2, b in 2-5, c in 5-9; a and c are chosen.
const FILES: [(&str, usize); 3] = [("a.bin", 40_000), ("b.bin", 50_000), ("c.bin", 60_000)];
const CHOSEN: [usize; 2] = [0, 2];

struct Case {
    root: tempfile::TempDir,
    session: Arc<Session>,
    torrent: bytes::Bytes,
    data: Vec<u8>,
    id: Id20,
}

fn noise(len: usize) -> Vec<u8> {
    let mut x = 0x9E37_79B9_7F4A_7C15_u64;
    (0..len)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x.to_be_bytes()[3]
        })
        .collect()
}

impl Case {
    async fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let folder = root.path().join("data");
        std::fs::create_dir_all(&folder).unwrap();
        let data = noise(FILES.iter().map(|(_, len)| len).sum());
        let mut rest = &data[..];
        for (name, len) in FILES {
            std::fs::write(folder.join(name), &rest[..len]).unwrap();
            rest = &rest[len..];
        }
        let created = crate::create_torrent(
            &folder,
            crate::CreateTorrentOptions {
                piece_length: u32::try_from(PIECE).ok(),
                ..Default::default()
            },
            &crate::spawn_utils::BlockingSpawner::new(1),
        )
        .await
        .unwrap();
        let session = Session::new_with_opts(
            root.path().join("default"),
            SessionOptions {
                fastresume: true,
                disable_persistence_restore: true,
                persistence: Some(SessionPersistenceConfig::Json {
                    folder: Some(root.path().join("state")),
                }),
                listen: None,
                dht: None,
                disable_trackers: true,
                disable_local_service_discovery: true,
                ..Default::default()
            },
        )
        .await
        .unwrap();
        Self {
            torrent: created.as_bytes().unwrap(),
            id: created.as_info().info_hash,
            root,
            session,
            data,
        }
    }

    fn file(&self, name: &str) -> PathBuf {
        self.root.path().join("data").join(name)
    }

    fn state(&self, end: &str) -> PathBuf {
        self.root.path().join("state").join(format!("{:?}.{end}", self.id))
    }

    /// What `name` holds in the torrent.
    fn whole(&self, name: &str) -> &[u8] {
        let at = FILES.iter().position(|(n, _)| *n == name).unwrap();
        let start: usize = FILES[..at].iter().map(|(_, len)| len).sum();
        &self.data[start..start + FILES[at].1]
    }

    fn piece(&self, piece: usize) -> &[u8] {
        &self.data[piece * PIECE..self.data.len().min((piece + 1) * PIECE)]
    }

    async fn run(&self, verify_on_upload: bool) -> (Arc<ManagedTorrent>, Arc<TorrentStateLive>) {
        let folder: &Path = &self.root.path().join("data");
        let handle = self
            .session
            .add_torrent(
                AddTorrent::from_bytes(self.torrent.clone()),
                Some(AddTorrentOptions {
                    overwrite: true,
                    output_folder: Some(folder.to_str().unwrap().to_owned()),
                    only_files: Some(CHOSEN.to_vec()),
                    verify_on_upload,
                    ..Default::default()
                }),
            )
            .await
            .unwrap()
            .into_handle()
            .unwrap();
        let live = handle.live_wait_initializing(Duration::from_secs(20)).await.unwrap();
        (handle, live)
    }

    async fn stop(&self) {
        self.session.forget_keep_fastresume(self.id.into()).await.unwrap();
    }
}

fn have(live: &TorrentStateLive) -> Vec<usize> {
    let g = live.lock_read("test_have");
    g.get_chunks().unwrap().get_have_pieces().as_slice().iter_ones().collect()
}

/// The issue's case: a file left out is gone. The map loses the two pieces it lies in and nothing
/// is read; the torrent is finished; and that stays so over a restart and a check of every file.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_file_left_out_that_is_gone_costs_no_check_and_no_completeness() {
    let case = Case::new().await;
    let (handle, live) = case.run(false).await;
    assert_eq!(have(&live), (0..10).collect::<Vec<_>>());
    drop((handle, live));
    case.stop().await;

    std::fs::remove_file(case.file("b.bin")).unwrap();
    for round in 0..3 {
        let (handle, live) = case.run(true).await;
        let stats = handle.stats();
        assert_eq!(have(&live), [0, 1, 6, 7, 8, 9], "round {round}");
        // Every piece it has was taken from the map: not one was read.
        assert_eq!(handle.unverified_pieces(), 6);
        assert!(stats.finished);
        assert_eq!(stats.progress_bytes, stats.total_bytes);
        assert_eq!((stats.file_progress[0], stats.file_progress[2]), (40_000, 60_000));
        assert!(!live.is_finished_and_no_active_streams(), "somebody may have the two");
        assert!(case.state("border").exists());
        drop((handle, live));
        case.stop().await;
    }

    // Every file is read: c.bin and a.bin are the ones they were.
    let (handle, live) = case.run(false).await;
    drop((handle, live));
    case.session.forget_to_check(case.id).await.unwrap();
    assert!(!case.state("bitv").exists());
    let (handle, live) = case.run(false).await;
    assert_eq!(have(&live), [0, 1, 6, 7, 8, 9]);
    assert!(handle.stats().finished && handle.unverified_pieces() == 0);
    drop((handle, live));

    // Taken off the list for good, nothing of it stays.
    case.session.delete(case.id.into(), false).await.unwrap();
    assert!(!case.state("border").exists() && !case.state("bitv").exists());
    case.session.stop().await;
}

/// What "does not fit the files" still means: a chosen file cut short, grown or damaged.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_chosen_file_that_is_not_the_one_it_was_is_read_and_missed() {
    let case = Case::new().await;
    drop(case.run(false).await);
    case.stop().await;
    std::fs::remove_file(case.file("b.bin")).unwrap();
    let c = std::fs::OpenOptions::new().write(true).open(case.file("c.bin")).unwrap();
    c.set_len(59_999).unwrap();
    let (handle, live) = case.run(true).await;
    // Read, all of it. Its last piece is bad, so nothing is known of its first bytes; a.bin is the
    // file it was, and lacks nothing.
    assert_eq!(have(&live), [0, 1, 6, 7, 8]);
    assert_eq!(handle.unverified_pieces(), 0);
    let stats = handle.stats();
    assert!(!stats.finished);
    assert_eq!(stats.total_bytes - stats.progress_bytes, (PIECE + case.piece(9).len()) as u64);
    assert_eq!(stats.file_progress[0], 40_000);
    drop((handle, live));
    case.stop().await;

    // Damaged, its size right: a sample of its own pieces finds it as before.
    std::fs::write(case.file("c.bin"), vec![7; 60_000]).unwrap();
    case.session
        .store_fastresume(case.id, vec![0xff, 0xc0].into_boxed_slice())
        .await
        .unwrap();
    let (handle, live) = case.run(false).await;
    assert_eq!(have(&live), [0, 1]);
    assert!(!handle.stats().finished);
    drop((handle, live));
    case.session.stop().await;
}

/// A file left out that holds anything else takes only its pieces with it, found by the sample.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_file_left_out_with_other_bytes_is_no_reason_to_read_the_others() {
    let case = Case::new().await;
    drop(case.run(false).await);
    case.stop().await;
    std::fs::write(case.file("b.bin"), vec![9; 50_000]).unwrap();
    let (handle, live) = case.run(false).await;
    assert_eq!(have(&live), [0, 1, 6, 7, 8, 9]);
    // All of their bytes are there, so nobody can say in which file the damage is.
    let stats = handle.stats();
    assert!(!stats.finished);
    assert_eq!(stats.total_bytes - stats.progress_bytes, 2 * PIECE as u64);
    drop((handle, live));
    case.stop().await;

    // Longer than it can be: another file, and its pieces are not taken at all.
    std::fs::write(case.file("b.bin"), vec![9; 50_001]).unwrap();
    case.session
        .store_fastresume(case.id, vec![0xff, 0xc0].into_boxed_slice())
        .await
        .unwrap();
    let (handle, live) = case.run(true).await;
    assert_eq!(have(&live), [0, 1, 6, 7, 8, 9]);
    assert_eq!(handle.unverified_pieces(), 6, "nothing was read");
    assert!(handle.stats().finished);
    drop((handle, live));
    case.session.stop().await;
}

/// The piece comes from a peer: only the part of the file left out is written, whatever is sent,
/// unless the hash says that the chosen file is the one that is wrong.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_border_piece_that_comes_never_harms_a_chosen_file() {
    let case = Case::new().await;
    drop(case.run(false).await);
    case.stop().await;
    std::fs::remove_file(case.file("b.bin")).unwrap();
    let (handle, live) = case.run(false).await;
    let peer = "127.0.0.1:1".parse().unwrap();
    let piece = live.lengths.validate_piece_index(2).unwrap();
    let block = live.lengths.iter_chunk_infos(piece).next().unwrap();
    let come = |bytes: &[u8]| {
        live.write_block(peer, &Piece::from_data(2, 0, bytes), &block).unwrap();
        live.check_written_piece(piece).unwrap()
    };
    let read = |name: &str| std::fs::read(case.file(name)).unwrap();

    // Junk: a.bin stays as it is.
    assert!(!come(&vec![3; PIECE]));
    assert!(read("a.bin") == case.whole("a.bin"));
    // The right bytes for b.bin and junk for a.bin: whole all the same.
    let mut half = case.piece(2).to_vec();
    half[..100].fill(3);
    assert!(come(&half));
    assert!(read("a.bin") == case.whole("a.bin"));
    // a.bin turns out to be damaged there: what came mends it.
    let mut damaged = case.whole("a.bin").to_vec();
    damaged[39_000] ^= 0xff;
    std::fs::write(case.file("a.bin"), &damaged).unwrap();
    assert!(!come(&vec![3; PIECE]));
    assert!(read("a.bin") == damaged, "not with junk");
    assert!(come(case.piece(2)));
    assert!(read("a.bin") == case.whole("a.bin"));
    assert!(read("b.bin")[..9_152] == case.whole("b.bin")[..9_152]);
    drop((handle, live));
    case.session.stop().await;
}

/// The bytes of the file left out are back on the disk: they are read, and nothing is downloaded.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_part_that_is_back_is_read_again() {
    let case = Case::new().await;
    drop(case.run(false).await);
    case.stop().await;
    std::fs::remove_file(case.file("b.bin")).unwrap();
    drop(case.run(true).await);
    case.stop().await;
    std::fs::write(case.file("b.bin"), &case.whole("b.bin")[..20_000]).unwrap();
    let (handle, live) = case.run(true).await;
    assert_eq!(have(&live), [0, 1, 2, 6, 7, 8, 9]);
    assert!(handle.stats().finished);
    drop((handle, live));
    case.stop().await;
    std::fs::write(case.file("b.bin"), case.whole("b.bin")).unwrap();
    let (handle, live) = case.run(true).await;
    assert_eq!(have(&live), [0, 1, 2, 5, 6, 7, 8, 9]);
    assert!(live.is_finished_and_no_active_streams());
    assert!(!case.state("border").exists(), "nothing is left to know of them");
    drop((handle, live));
    case.session.stop().await;
}
