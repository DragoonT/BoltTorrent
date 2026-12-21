//! End-to-end tests of a download whose files are in two folders for a while: files chosen
//! later download in the folder for incomplete downloads (issue #2), and finished files go to
//! the download's own folder one by one (issue #1). Everything runs on loopback, like
//! `pieces.rs`.
#![cfg(any(windows, target_os = "macos"))]

mod common;

use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

use bolttorrent_core::{AddRequest, Config, Engine, SeedState, Source};
use common::*;
use librqbit::{
    AddTorrent, AddTorrentOptions, CreateTorrentOptions, Session, create_torrent,
    spawn_utils::BlockingSpawner,
};
use tokio::runtime::Handle;

async fn start(cfg: &Config) -> Engine {
    let engine = Engine::start(
        cfg.clone(),
        FakeProbe::new(&cfg.interface, true),
        Handle::current(),
    )
    .unwrap();
    wait_link(&engine).await;
    wait_until("Intake is up", 15, || engine.snapshot().intake_link.is_up()).await;
    engine
}

const PIECE: usize = 256 * 1024;

/// `Shows` with `a.bin` (two whole pieces: it shares none), `b.bin` and `c.bin`, which share
/// a piece.
async fn make_shows(root: &Path, tracker_url: &str) -> Release {
    let parent = root.join("shows-src");
    let dir = parent.join("Shows");
    std::fs::create_dir_all(&dir).unwrap();
    let mut files = Vec::new();
    for (i, (name, len)) in [("a.bin", 2 * PIECE), ("b.bin", 400_000), ("c.bin", 1_500_000)]
        .into_iter()
        .enumerate()
    {
        let data = noise(i as u64 + 21, len);
        std::fs::write(dir.join(name), &data).unwrap();
        files.push((PathBuf::from(name), data));
    }
    let created = create_torrent(
        &dir,
        CreateTorrentOptions {
            name: None,
            trackers: vec![tracker_url.to_owned()],
            piece_length: Some(PIECE as u32),
            ..Default::default()
        },
        &BlockingSpawner::new(2),
    )
    .await
    .unwrap();
    Release {
        parent,
        info_hash: created.as_info().info_hash.as_string(),
        torrent: created.as_bytes().unwrap().to_vec(),
        files,
    }
}

/// Seeds `release` from its own folder on 127.0.0.1 and tells the tracker about it.
async fn serve_shows(release: &Release, tracker: &FakeTracker) -> Arc<Session> {
    let session = Session::new_with_opts(release.parent.clone(), local_peer_options())
        .await
        .unwrap();
    let handle = session
        .add_torrent(
            AddTorrent::from_bytes(release.torrent.clone()),
            Some(AddTorrentOptions {
                overwrite: true,
                ..Default::default()
            }),
        )
        .await
        .unwrap()
        .into_handle()
        .unwrap();
    tokio::time::timeout(Duration::from_secs(10), handle.wait_until_completed())
        .await
        .unwrap()
        .unwrap();
    tracker.set_peer(&release.info_hash, session.listen_addr().unwrap().port());
    session
}

fn data(release: &Release, name: &str) -> Vec<u8> {
    release
        .files
        .iter()
        .find(|(p, _)| p == Path::new(name))
        .unwrap()
        .1
        .clone()
}

/// Neither name of `name` in `dir`.
fn absent(dir: &Path, name: &str) -> bool {
    !dir.join(name).exists() && !dir.join(format!("{name}.!qB")).exists()
}

/// Issue #2: files chosen later in a finished download in its own folder download in the folder
/// for incomplete downloads, survive a restart there and come into the download's folder when
/// it is finished. The file it had never leaves its place. A piece the new file shares with one
/// nobody chose is written into both folders.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn files_chosen_later_download_apart_and_come_home() {
    init_logs();
    let tmp = tempfile::tempdir().unwrap();
    let tracker = FakeTracker::start().await;
    let release = make_shows(tmp.path(), &tracker.url()).await;
    let torrent = tmp.path().join("Shows.torrent");
    std::fs::write(&torrent, &release.torrent).unwrap();
    let source = serve_shows(&release, &tracker).await;
    let cfg = test_config(tmp.path());
    let engine = start(&cfg).await;
    let preview = engine
        .preview(Source::File(torrent.clone()), None)
        .await
        .unwrap();
    let at = |name: &str| {
        let file = preview.files.iter().find(|f| f.path.last().map(String::as_str) == Some(name));
        file.unwrap().index
    };
    let (a, b) = (at("a.bin"), at("b.bin"));
    let hash = engine
        .add_request(AddRequest {
            only_files: Some(vec![a]),
            ..intake(Source::File(torrent), tmp.path().join("dl"))
        })
        .await
        .unwrap();
    wait_until("a.bin downloaded", 30, || row(&engine, &hash).finished).await;
    let home = tmp.path().join("dl").join("Shows");
    assert_eq!(std::fs::read(home.join("a.bin")).unwrap(), data(&release, "a.bin"));
    assert!(absent(&home, "b.bin"), "a.bin shares no piece with it");

    let incomplete = tmp.path().join("incomplete");
    engine
        .set_disk_options(false, Some(incomplete.clone()), true)
        .await
        .unwrap();
    engine
        .set_torrent_limits(&hash, None, Some(64), None)
        .await
        .unwrap();
    engine.set_only_files(&hash, vec![a, b]).await.unwrap();
    let apart = incomplete.join("Shows");
    wait_until("b.bin downloads apart", 20, || {
        row(&engine, &hash).progress_bytes > 2 * PIECE as u64 && apart.join("b.bin.!qB").exists()
    })
    .await;
    assert_eq!(row(&engine, &hash).apart_folder.as_deref(), Some(apart.as_path()));
    assert!(absent(&home, "b.bin") && absent(&apart, "a.bin"));

    // Stopped while it downloads there: found there again.
    engine.shutdown().await;
    assert!(apart.join("b.bin.!qB").exists());
    let engine = start(&cfg).await;
    engine
        .set_torrent_limits(&hash, None, None, None)
        .await
        .unwrap();
    wait_until("finished, and every file in its folder", 40, || {
        let r = row(&engine, &hash);
        r.finished && r.apart_folder.is_none() && home.join("b.bin").exists()
    })
    .await;
    assert_eq!(std::fs::read(home.join("b.bin")).unwrap(), data(&release, "b.bin"));
    assert_eq!(std::fs::read(home.join("a.bin")).unwrap(), data(&release, "a.bin"));
    assert!(!apart.exists(), "nothing is left in the folder for incomplete downloads");
    assert!(incomplete.exists());
    assert!(!absent(&home, "c.bin"), "the file nobody chose got the shared piece at home");

    engine.shutdown().await;
    let engine = start(&cfg).await;
    wait_until("seeding from its folder", 20, || {
        row(&engine, &hash).state == SeedState::Seeding
    })
    .await;
    engine.shutdown().await;
    source.stop().await;
}
