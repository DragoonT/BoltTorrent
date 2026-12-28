//! Issue #181: what the disk is busy with, as the window hears it of a running engine.

use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use bolttorrent_core::{Engine, JobCounts, JobKind, JobState, Source};
use librqbit::{CreateTorrentOptions, create_torrent, spawn_utils::BlockingSpawner};

use crate::common::*;

/// Files that are there already are checked, one torrent after another; each job is there while it lasts
/// and none after it, nor after a removal with the files or the end of the engine.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn jobs_come_and_go_with_the_work() {
    init_logs();
    let dir = tempfile::tempdir().unwrap();
    let cfg = test_config(dir.path());
    let probe = FakeProbe::new(&cfg.interface, false);
    let engine = Engine::start(cfg, probe, tokio::runtime::Handle::current()).unwrap();
    wait_until("the downloads' session is up", 60, || engine.snapshot().intake_link.is_up()).await;
    let mut made = Vec::new();
    for i in 0..2 {
        let folder = dir.path().join(format!("dl{i}"));
        std::fs::create_dir_all(&folder).unwrap();
        let file = folder.join(format!("film{i}.bin"));
        std::fs::write(&file, noise(i + 900, 80_000_000)).unwrap();
        let options = CreateTorrentOptions { piece_length: Some(1 << 20), ..Default::default() };
        let torrent = create_torrent(&file, options, &BlockingSpawner::new(2)).await.unwrap();
        let path = dir.path().join(format!("{i}.torrent"));
        std::fs::write(&path, torrent.as_bytes().unwrap()).unwrap();
        made.push((path, folder));
    }
    // Looks all the time: a check may be over in a moment.
    let over = Arc::new(AtomicBool::new(false));
    let looks = {
        let (engine, over) = (engine.clone(), over.clone());
        std::thread::spawn(move || {
            let mut seen = Vec::new();
            while !over.load(Ordering::SeqCst) {
                seen.extend(engine.disk_jobs());
                std::thread::sleep(Duration::from_millis(1));
            }
            seen
        })
    };
    let mut hashes = Vec::new();
    for (torrent, folder) in made {
        hashes.push(engine.add_request(intake(Source::File(torrent), folder)).await.unwrap());
    }
    wait_until("both are whole", 120, || hashes.iter().all(|h| row(&engine, h).finished)).await;
    over.store(true, Ordering::SeqCst);
    let seen = looks.join().unwrap();
    for (i, hash) in hashes.iter().enumerate() {
        let of: Vec<_> = seen.iter().filter(|j| j.info_hash.as_ref() == Some(hash)).collect();
        assert!(of.iter().any(|j| j.state == JobState::Running), "{i}: {of:?}");
        assert!(of.iter().all(|j| j.kind == JobKind::Checking && j.id == of[0].id && j.listed));
        assert!(of.iter().all(|j| j.name.as_deref() == Some(&*format!("film{i}.bin"))));
    }
    let none = |engine: &Engine| {
        engine.disk_jobs().is_empty() && engine.disk_job_counts() == JobCounts::default()
    };
    wait_until("nothing goes on", 30, || none(&engine)).await;
    engine.remove(&hashes[0], true).await.unwrap();
    assert!(none(&engine));
    engine.recheck(&hashes[1]).await.unwrap();
    tokio::time::timeout(Duration::from_secs(60), engine.shutdown()).await.unwrap();
    assert!(none(&engine), "{:?}", engine.disk_jobs());
}
