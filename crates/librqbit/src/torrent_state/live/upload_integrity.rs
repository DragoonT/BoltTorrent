//! Issue #21. Exercise the same queued request and callback as the peer writer, without a socket.

use std::{path::Path, time::Duration};

use anyhow::{Context, ensure};
use librqbit_core::{constants::CHUNK_SIZE, lengths::ChunkInfo};
use parking_lot::Mutex;
use peer_binary_protocol::Request;

use super::{PeerConnectionHandler, PieceTracker, WriterRequest, v2_hashes::tests::serving};
use crate::{
    ManagedTorrentShared, TorrentFormat, TorrentMetadata,
    bitv::BitV,
    chunk_tracker::{ChunkTracker, compute_selected_pieces},
    file_ops::FileOps,
    storage::{TorrentStorage, readonly::ReadOnlyStorage},
};

/// Test-only model of a first upload. Let the existing piece checker drive the reads and
/// retain just the requested block. A second disk read after a successful check could return
/// different bytes. No caller receives the staged bytes on a mismatch or a late I/O error.
fn verified_block(
    meta: &TorrentMetadata,
    files: &dyn TorrentStorage,
    chunk: &ChunkInfo,
) -> anyhow::Result<Vec<u8>> {
    let piece = chunk.piece_index;
    let lengths = meta.lengths();
    ensure!(
        lengths.validate_piece_index(piece.get()).is_some()
            && lengths.chunk_info_from_received_data(piece, chunk.offset, chunk.size)
                == Some(*chunk),
        "invalid upload request"
    );
    ensure!(
        !cfg!(feature = "_disable_disk_write_net_benchmark"),
        "hash check disabled"
    );
    let capture = Capture {
        files,
        meta,
        start: lengths.chunk_absolute_offset(chunk),
        // The checker synthesizes padding without going through storage.
        block: Mutex::new(vec![0; chunk.size as usize]),
    };
    let ops = FileOps::new(&meta.info, &capture, &meta.file_infos);
    ensure!(ops.check_piece(piece)?, "piece {piece} hash mismatch");
    Ok(capture.block.into_inner())
}

struct Capture<'a> {
    files: &'a dyn TorrentStorage,
    meta: &'a TorrentMetadata,
    start: u64,
    block: Mutex<Vec<u8>>,
}

impl TorrentStorage for Capture<'_> {
    fn pread_exact(&self, id: usize, offset: u64, buf: &mut [u8]) -> anyhow::Result<()> {
        self.files.pread_exact(id, offset, buf)?;
        let file = self.meta.file_infos.get(id).context("invalid file index")?;
        let pos = file.offset_in_torrent + offset;
        let mut block = self.block.lock();
        let first = pos.max(self.start);
        let end = (pos + buf.len() as u64).min(self.start + block.len() as u64);
        if first < end {
            let src = usize::try_from(first - pos)?;
            let dst = usize::try_from(first - self.start)?;
            let n = usize::try_from(end - first)?;
            block[dst..dst + n].copy_from_slice(&buf[src..src + n]);
        }
        Ok(())
    }

    fn init(&mut self, _: &ManagedTorrentShared, _: &TorrentMetadata) -> anyhow::Result<()> {
        unreachable!()
    }
    fn pwrite_all(&self, _: usize, _: u64, _: &[u8]) -> anyhow::Result<()> {
        unreachable!()
    }
    fn remove_file(&self, _: usize, _: &Path) -> anyhow::Result<()> {
        unreachable!()
    }
    fn remove_directory_if_empty(&self, _: &Path) -> anyhow::Result<()> {
        unreachable!()
    }
    fn ensure_file_length(&self, _: usize, _: u64) -> anyhow::Result<()> {
        unreachable!()
    }
    fn take(&self) -> anyhow::Result<Box<dyn TorrentStorage>> {
        unreachable!()
    }
}

// Two real files in a temporary directory. In v1 the second block spans both files and
// the final piece is 18 bytes. BEP 52 layouts instead pad the first file to a piece.
async fn fixture(dir: &Path, format: TorrentFormat) -> TorrentMetadata {
    std::fs::write(dir.join("a.bin"), vec![1; CHUNK_SIZE as usize + 7]).unwrap();
    std::fs::write(dir.join("b.bin"), vec![2; CHUNK_SIZE as usize + 11]).unwrap();
    let created = crate::create_torrent(
        dir,
        crate::CreateTorrentOptions {
            piece_length: Some(2 * CHUNK_SIZE),
            format,
            ..Default::default()
        },
        &crate::spawn_utils::BlockingSpawner::new(1),
    )
    .await
    .unwrap();
    let torrent = created.as_info();
    let mut info = torrent.info.data.clone().validate().unwrap();
    info.attach_piece_layers(torrent.piece_layers.as_ref())
        .unwrap();
    TorrentMetadata::new(info, created.as_bytes().unwrap(), Default::default()).unwrap()
}

fn open_files(meta: &TorrentMetadata, dir: &Path) -> ReadOnlyStorage {
    ReadOnlyStorage::at(
        meta.file_infos
            .iter()
            .map(|f| (!f.attrs.padding).then(|| dir.join(&f.relative_filename)))
            .collect(),
    )
}

fn block(meta: &TorrentMetadata, piece: u32, index: usize) -> ChunkInfo {
    let lengths = meta.lengths();
    lengths
        .iter_chunk_infos(lengths.validate_piece_index(piece).unwrap())
        .nth(index)
        .unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn first_upload_returns_only_the_requested_verified_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let meta = fixture(dir.path(), TorrentFormat::V1).await;
    let files = open_files(&meta, dir.path());
    let shared = verified_block(&meta, &files, &block(&meta, 0, 1)).unwrap();
    assert_eq!(shared.len(), CHUNK_SIZE as usize);
    assert_eq!(&shared[..7], &[1; 7]);
    assert!(shared[7..].iter().all(|&b| b == 2));
    let tail = block(&meta, 1, 0);
    assert_eq!(verified_block(&meta, &files, &tail).unwrap(), [2; 18]);
    let oversized = ChunkInfo {
        size: CHUNK_SIZE,
        ..tail
    };
    assert!(verified_block(&meta, &files, &oversized).is_err());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn damage_in_another_block_or_file_withholds_the_first_block() {
    let dir = tempfile::tempdir().unwrap();
    let meta = fixture(dir.path(), TorrentFormat::V1).await;
    let request = block(&meta, 0, 0);
    let read = || verified_block(&meta, &open_files(&meta, dir.path()), &request);
    assert_eq!(read().unwrap(), vec![1; CHUNK_SIZE as usize]);
    // The requested bytes in a.bin never change. The last part of the piece is in b.bin.
    let path = dir.path().join("b.bin");
    let mut bad = std::fs::read(&path).unwrap();
    bad[0] ^= 1;
    std::fs::write(&path, bad).unwrap();
    let mismatch = read().unwrap_err();
    assert!(mismatch.to_string().contains("piece 0 hash mismatch"));
    std::fs::write(&path, [2; 8]).unwrap();
    let error = read().unwrap_err();
    assert!(format!("{error:#}").contains("b.bin"));
}

// Issues #29 and #34 share the distinction between selection and availability. Merely
// skipping b.bin must not pretend its bytes are gone, even for its unshared last piece.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn skipping_a_file_keeps_its_have_bits_until_explicit_revocation() {
    let dir = tempfile::tempdir().unwrap();
    let meta = fixture(dir.path(), TorrentFormat::V1).await;
    let infos = &meta.file_infos;
    let lengths = *meta.lengths();
    let all = compute_selected_pieces(&lengths, |_| true, infos);
    let mut chunks = ChunkTracker::new(all.clone().into_dyn(), all, lengths, infos).unwrap();
    let shared = block(&meta, 0, 1);
    let exclusive = block(&meta, 1, 0);

    chunks.update_only_files(infos, &[0].into()).unwrap();
    let selected = chunks.get_selected_pieces().clone();
    assert_eq!(selected.as_bytes(), &[0b1000_0000]);
    chunks.mark_piece_broken_if_not_have(exclusive.piece_index);
    assert!(chunks.is_chunk_ready_to_upload(&exclusive));
    assert_eq!(chunks.get_have_pieces().as_bytes(), &[0b1100_0000]);

    // Rebuild from a hypothetical post-removal bitfield, entirely in memory. The neighbour
    // is complete only if the shared bytes of b.bin are still readable.
    let retained = ChunkTracker::new(selected.clone().into_dyn(), selected, lengths, infos).unwrap();
    assert!(retained.is_chunk_ready_to_upload(&shared));
    assert!(!retained.is_chunk_ready_to_upload(&exclusive));
    assert!(retained.is_file_finished(&infos[0]));
    assert!(!retained.is_file_finished(&infos[1]));
    assert_eq!(retained.per_file_have_bytes()[1], u64::from(CHUNK_SIZE) - 7);
    let missing = ReadOnlyStorage::at(vec![Some(dir.path().join("a.bin")), None]);
    assert!(verified_block(&meta, &missing, &shared).is_err());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn bep52_checks_real_bytes_and_supplies_virtual_padding() {
    for format in [TorrentFormat::V2, TorrentFormat::Hybrid] {
        let dir = tempfile::tempdir().unwrap();
        let meta = fixture(dir.path(), format).await;
        let request = block(&meta, 0, 1);
        let read = || verified_block(&meta, &open_files(&meta, dir.path()), &request);
        let data = read().unwrap();
        assert_eq!(data.len(), CHUNK_SIZE as usize);
        assert_eq!(&data[..7], &[1; 7]);
        assert!(data[7..].iter().all(|&b| b == 0));
        let path = dir.path().join("a.bin");
        let mut bad = std::fs::read(&path).unwrap();
        bad[0] ^= 1;
        std::fs::write(path, bad).unwrap();
        assert!(read().is_err(), "{format:?}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn queued_upload_loses_permission_when_its_have_bit_is_cleared() {
    let (_src, session, state, handler, mut rx) = serving(TorrentFormat::V1).await;
    let handler = &handler;
    let request = Request {
        index: 1,
        begin: 0,
        length: CHUNK_SIZE,
    };
    handler.on_download_request(request).unwrap();
    let Some(WriterRequest::ReadChunkRequest(chunk, epoch)) =
        tokio::time::timeout(Duration::from_secs(5), rx.recv())
            .await
            .unwrap()
    else {
        panic!("expected a block queued for upload")
    };
    assert!(handler.upload_still_wanted(epoch, &chunk));
    let mut buf = vec![0; CHUNK_SIZE as usize];
    handler.read_chunk(&chunk, &mut buf).unwrap();
    assert!(buf.iter().all(|&b| b == 3));

    // Simulate revocation after scheduling. Leave the file readable and the peer unchoked.
    {
        let mut locked = state.lock_write("test_revoke_piece");
        let mut chunks = locked.pieces.take().unwrap().into_chunks();
        chunks
            .get_have_pieces_mut()
            .as_slice_mut()
            .set(chunk.piece_index.get_usize(), false);
        locked.pieces = Some(PieceTracker::new(chunks));
    }
    buf.fill(0x55);
    assert!(handler.read_chunk(&chunk, &mut buf).is_err());
    assert!(buf.iter().all(|&b| b == 0x55), "no bytes copied on refusal");
    session.stop().await;
}
