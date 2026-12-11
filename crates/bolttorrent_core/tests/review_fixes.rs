//! End-to-end checks of fixes from the review of the qBittorrent-parity work: a failed move to
//! a download's own folder, adding with "skip hash check" while a folder for incomplete
//! downloads is set, duplicates across Air and Intake. Everything runs on loopback, like
//! `controls.rs`.
#![cfg(windows)]

mod common;

use std::time::Duration;

use common::*;
use bolttorrent_core::{Config, Engine, SeedState, Source};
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

fn move_errors(engine: &Engine, hash: &str) -> usize {
    engine
        .events()
        .iter()
        .filter(|e| e.info_hash.as_deref() == Some(hash) && e.text.contains("Could not move"))
        .count()
}

/// A finished download whose move to its own folder fails keeps seeding where it is, is
/// reported once, and is not taken out of the session to be moved again every tick.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_failed_move_to_the_final_folder_is_not_retried_every_tick() {
    init_logs();
    let tmp = tempfile::tempdir().unwrap();
    let tracker = FakeTracker::start().await;
    let torrent = make_single(tmp.path(), 21, &tracker).await;
    let source = serve(&torrent, &tracker).await;
    let cfg = test_config(tmp.path());
    let engine = start(&cfg).await;
    let incomplete = tmp.path().join("incomplete");
    engine
        .set_disk_options(false, Some(incomplete.clone()), false)
        .await
        .unwrap();
    // A file where its folder would be made: the move cannot succeed.
    let blocker = tmp.path().join("blocker");
    std::fs::write(&blocker, b"x").unwrap();
    let hash = engine
        .add_request(intake(
            Source::File(torrent.torrent_file.clone()),
            blocker.join("done"),
        ))
        .await
        .unwrap();
    wait_until("finished", 30, || row(&engine, &hash).finished).await;
    wait_until("the move failed once", 20, || move_errors(&engine, &hash) == 1).await;
    wait_until("seeding where it is", 20, || {
        row(&engine, &hash).state == SeedState::Seeding
    })
    .await;
    // Several ticks later: still seeding, never taken out to be moved again.
    for _ in 0..30 {
        tokio::time::sleep(Duration::from_millis(200)).await;
        let r = row(&engine, &hash);
        assert_eq!(r.state, SeedState::Seeding, "not moved again");
        assert_eq!(r.folder, incomplete);
    }
    assert_eq!(move_errors(&engine, &hash), 1, "reported once");
    assert!(incomplete.join("payload-21.bin").exists());
    engine.shutdown().await;
    source.stop().await;
}
