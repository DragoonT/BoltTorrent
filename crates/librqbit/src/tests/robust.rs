//! BoltTorrent: what happens to a transfer when something goes wrong in the middle of it: a pause
//! at a bad moment, a file that cannot be read, peers that stay silent, choke or lie.

use std::{
    net::{Ipv4Addr, SocketAddr},
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU32, Ordering},
    },
    time::{Duration, Instant},
};

use crate::{
    AddTorrent, AddTorrentOptions, CreateTorrentOptions, ListenerMode, ListenerOptions, Session,
    SessionOptions,
    storage::{
        BoxStorageFactory, StorageFactory, StorageFactoryExt, TorrentStorage,
        filesystem::FilesystemStorageFactory,
    },
    tests::test_util::create_new_file_with_random_content,
    torrent_state::{ManagedTorrentHandle, ManagedTorrentShared, TorrentMetadata},
};

const PIECE: usize = 16384;

async fn session(dir: &Path) -> Arc<Session> {
    session_with(dir, |_| {}).await
}

async fn session_with(dir: &Path, change: impl FnOnce(&mut SessionOptions)) -> Arc<Session> {
    let mut opts = SessionOptions {
        dht: None,
        disable_trackers: true,
        disable_local_service_discovery: true,
        listen: Some(ListenerOptions {
            mode: ListenerMode::TcpOnly,
            listen_addr: (Ipv4Addr::LOCALHOST, 0).into(),
            ipv4_only: true,
            ..Default::default()
        }),
        ipv4_only: true,
        ..Default::default()
    };
    change(&mut opts);
    Session::new_with_opts(dir.to_owned(), opts).await.unwrap()
}

/// A seeding session with one random file of `pieces` pieces of 16 KiB.
async fn seeder(dir: &Path, pieces: usize) -> (Arc<Session>, ManagedTorrentHandle, bytes::Bytes) {
    std::fs::create_dir_all(dir).unwrap();
    let file = dir.join("data.bin");
    create_new_file_with_random_content(&file, pieces * PIECE);
    let session = session(dir).await;
    let (torrent, handle) = session
        .create_and_serve_torrent(
            &file,
            CreateTorrentOptions {
                piece_length: Some(PIECE as u32),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    handle.wait_until_initialized().await.unwrap();
    (session, handle, torrent.as_bytes().unwrap())
}

/// Adds `torrent` with no peers and waits until it is live.
async fn leech(
    session: &Arc<Session>,
    torrent: &bytes::Bytes,
    out: &Path,
    storage: Option<BoxStorageFactory>,
) -> ManagedTorrentHandle {
    let handle = session
        .add_torrent(
            AddTorrent::from_bytes(torrent.clone()),
            Some(AddTorrentOptions {
                output_folder: Some(out.to_str().unwrap().to_owned()),
                overwrite: true,
                storage_factory: storage,
                ..Default::default()
            }),
        )
        .await
        .unwrap()
        .into_handle()
        .unwrap();
    handle.wait_until_initialized().await.unwrap();
    handle
}

fn add_peer(handle: &ManagedTorrentHandle, addr: SocketAddr) {
    handle.live().unwrap().add_peer_if_not_seen(addr).unwrap();
}

/// Waits until `what` holds.
async fn wait_for(name: &str, within: Duration, mut what: impl FnMut() -> bool) {
    let end = Instant::now() + within;
    while !what() {
        assert!(Instant::now() < end, "waited {within:?} for: {name}");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

/// Files on disk whose reads can be made to fail or to wait.
#[derive(Default)]
struct Faults {
    fail_reads: AtomicU32,
    failed: AtomicU32,
    hold_reads: AtomicBool,
    held: AtomicU32,
}

#[derive(Clone)]
struct FaultyFactory(Arc<Faults>);

impl StorageFactory for FaultyFactory {
    type Storage = Faulty;

    fn create(
        &self,
        shared: &ManagedTorrentShared,
        metadata: &TorrentMetadata,
    ) -> anyhow::Result<Faulty> {
        Ok(Faulty {
            faults: self.0.clone(),
            inner: Box::new(FilesystemStorageFactory::default().create(shared, metadata)?),
        })
    }

    fn clone_box(&self) -> BoxStorageFactory {
        self.clone().boxed()
    }
}

struct Faulty {
    faults: Arc<Faults>,
    inner: Box<dyn TorrentStorage>,
}

impl TorrentStorage for Faulty {
    fn init(
        &mut self,
        shared: &ManagedTorrentShared,
        metadata: &TorrentMetadata,
    ) -> anyhow::Result<()> {
        self.inner.init(shared, metadata)
    }

    fn pread_exact(&self, file_id: usize, offset: u64, buf: &mut [u8]) -> anyhow::Result<()> {
        if self.faults.hold_reads.load(Ordering::SeqCst) {
            self.faults.held.fetch_add(1, Ordering::SeqCst);
            while self.faults.hold_reads.load(Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(5));
            }
        }
        if self.faults.fail_reads.load(Ordering::SeqCst) > 0 {
            self.faults.fail_reads.fetch_sub(1, Ordering::SeqCst);
            self.faults.failed.fetch_add(1, Ordering::SeqCst);
            anyhow::bail!("another program uses the file");
        }
        self.inner.pread_exact(file_id, offset, buf)
    }

    fn pwrite_all(&self, file_id: usize, offset: u64, buf: &[u8]) -> anyhow::Result<()> {
        self.inner.pwrite_all(file_id, offset, buf)
    }

    fn remove_file(&self, file_id: usize, filename: &Path) -> anyhow::Result<()> {
        self.inner.remove_file(file_id, filename)
    }

    fn remove_directory_if_empty(&self, path: &Path) -> anyhow::Result<()> {
        self.inner.remove_directory_if_empty(path)
    }

    fn ensure_file_length(&self, file_id: usize, length: u64) -> anyhow::Result<()> {
        self.inner.ensure_file_length(file_id, length)
    }

    fn take(&self) -> anyhow::Result<Box<dyn TorrentStorage>> {
        Ok(Box::new(Faulty {
            faults: self.faults.clone(),
            inner: self.inner.take()?,
        }))
    }
}

/// A pause while a piece's hash is being checked: the piece is fetched again after the pause.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_pause_during_a_hash_check_loses_no_piece() {
    let dir = tempfile::tempdir().unwrap();
    let (seed, _seed_handle, torrent) = seeder(&dir.path().join("s"), 20).await;
    let faults = Arc::new(Faults::default());
    let leech_dir = dir.path().join("l");
    let s = session(&leech_dir).await;
    let handle = leech(
        &s,
        &torrent,
        &leech_dir,
        Some(FaultyFactory(faults.clone()).boxed()),
    )
    .await;

    faults.hold_reads.store(true, Ordering::SeqCst);
    add_peer(&handle, seed.listen_addr().unwrap());
    wait_for("a hash check", Duration::from_secs(20), || {
        faults.held.load(Ordering::SeqCst) > 0
    })
    .await;
    s.pause(&handle).await.unwrap();
    faults.hold_reads.store(false, Ordering::SeqCst);
    tokio::time::sleep(Duration::from_millis(200)).await;

    s.unpause(&handle).await.unwrap();
    add_peer(&handle, seed.listen_addr().unwrap());
    tokio::time::timeout(Duration::from_secs(30), handle.wait_until_completed())
        .await
        .expect("a piece was lost in the pause")
        .unwrap();
    assert_eq!(
        std::fs::read(leech_dir.join("data.bin")).unwrap(),
        std::fs::read(dir.path().join("s").join("data.bin")).unwrap()
    );
    s.stop().await;
    seed.stop().await;
}

/// A file another program holds for a moment when a piece is to be checked: the piece is
/// fetched again and the download ends.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_piece_that_cannot_be_read_back_is_fetched_again() {
    let dir = tempfile::tempdir().unwrap();
    let (seed, _seed_handle, torrent) = seeder(&dir.path().join("s"), 8).await;
    let faults = Arc::new(Faults::default());
    let leech_dir = dir.path().join("l");
    let s = session(&leech_dir).await;
    let handle = leech(
        &s,
        &torrent,
        &leech_dir,
        Some(FaultyFactory(faults.clone()).boxed()),
    )
    .await;
    faults.fail_reads.store(1, Ordering::SeqCst);
    add_peer(&handle, seed.listen_addr().unwrap());
    tokio::time::timeout(Duration::from_secs(60), handle.wait_until_completed())
        .await
        .expect("the piece that could not be read was never fetched again")
        .unwrap();
    assert_eq!(faults.failed.load(Ordering::SeqCst), 1);
    s.stop().await;
    seed.stop().await;
}
