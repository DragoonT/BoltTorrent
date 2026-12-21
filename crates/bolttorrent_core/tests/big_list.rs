//! A list of hundreds of small downloads, as a big list loads at a start (issues #11, #12).
#![cfg(any(windows, target_os = "macos"))]

mod common;

use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use bolttorrent_core::{Config, Engine, IntakeLink, Kind, SeedState, store::Seed, store::Store};
use common::*;
use librqbit::{CreateTorrentOptions, create_torrent, spawn_utils::BlockingSpawner};
use tokio::runtime::Handle;

/// One small multi-file download: `<downloads>/<name>/a.bin`, `sub/b.bin`, `c.txt`.
struct Made {
    hash: String,
    name: String,
    /// Its folder (`Seed::folder`): the torrent's own folder inside the downloads.
    folder: PathBuf,
    torrent: Vec<u8>,
}

/// `n` downloads made in `downloads`, of `files` files each (3: `a.bin`, `sub/b.bin`, `c.txt`;
/// more: twenty to a folder); the files of those `on_disk` says stay there, the others are
/// deleted again (downloads that have nothing yet).
async fn make_many(
    downloads: &Path,
    n: usize,
    files: usize,
    on_disk: impl Fn(usize) -> bool,
) -> Vec<Made> {
    let spawner = BlockingSpawner::new(4);
    let mut made = Vec::with_capacity(n);
    for i in 0..n {
        let name = format!("Pack.{i:04}");
        let folder = downloads.join(&name);
        let list: Vec<(String, usize)> = if files == 3 {
            vec![("a.bin".into(), 3_000), ("sub/b.bin".into(), 5_000), ("c.txt".into(), 200)]
        } else {
            (0..files)
                .map(|j| (format!("d{:02}/f{j:04}.bin", j / 20), 100 + j % 7))
                .collect()
        };
        for (j, (rel, len)) in list.into_iter().enumerate() {
            let path = folder.join(rel);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, noise((i * files + j) as u64 + 7, len)).unwrap();
        }
        let created = create_torrent(
            &folder,
            CreateTorrentOptions {
                name: None,
                trackers: Vec::new(),
                piece_length: Some(16 * 1024),
                ..Default::default()
            },
            &spawner,
        )
        .await
        .unwrap();
        if !on_disk(i) {
            std::fs::remove_dir_all(&folder).unwrap();
        }
        made.push(Made {
            hash: created.as_info().info_hash.as_string(),
            name,
            folder,
            torrent: created.as_bytes().unwrap().to_vec(),
        });
    }
    made
}

/// Puts the downloads into the list of `cfg` as the program left it: the ones with their files
/// finished (seeding), the others downloads with nothing yet, in this order in the queue.
fn write_list(cfg: &Config, made: &[Made], finished: impl Fn(usize) -> bool) {
    let data = cfg.data_dir();
    std::fs::create_dir_all(data.join("torrents")).unwrap();
    let mut store = Store::load(data.join("seeds.json")).unwrap();
    for (i, m) in made.iter().enumerate() {
        let file = data.join("torrents").join(format!("{}.torrent", m.hash));
        std::fs::write(&file, &m.torrent).unwrap();
        store.seeds.push(Seed {
            info_hash: m.hash.clone(),
            name: m.name.clone(),
            total_bytes: 8_200,
            folder: m.folder.clone(),
            torrent_file: file,
            added_unix: 1_000 + i as u64,
            kind: Kind::Intake,
            queue_pos: i as u32,
            finished_unix: finished(i).then_some(2_000),
            ..Default::default()
        });
    }
    store.settings.max_active_downloads = 3;
    store.save().unwrap();
}

fn start(cfg: &Config) -> Engine {
    Engine::start(
        cfg.clone(),
        FakeProbe::new(&cfg.interface, true),
        Handle::current(),
    )
    .unwrap()
}

/// Rows of the list still waiting for their session.
fn unloaded(engine: &Engine) -> usize {
    let snap = engine.snapshot();
    snap.torrents
        .iter()
        .filter(|r| {
            r.kind == Kind::Intake
                && matches!(r.state, SeedState::WaitingNetwork | SeedState::LoadWaiting)
        })
        .count()
}

/// How long a start of a list of 400 takes to come alive: the session up, a command answered,
/// the first seed, the whole list loaded. Printed for the record; the asserts are loose.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_long_list_comes_alive_before_it_is_loaded() {
    init_logs();
    let tmp = tempfile::tempdir().unwrap();
    let downloads = tmp.path().join("downloads");
    const N: usize = 400;
    let made = make_many(&downloads, N, 3, |i| i % 5 != 0).await;
    let cfg = test_config(tmp.path());
    write_list(&cfg, &made, |i| i % 5 != 0);

    let began = Instant::now();
    let engine = start(&cfg);
    let probe = made[N - 1].hash.clone();
    let command = {
        let engine = engine.clone();
        tokio::spawn(async move {
            // As soon as Intake starts: a command on the last torrent of the list.
            while matches!(engine.snapshot().intake_link, IntakeLink::Starting { .. })
                && engine.snapshot().startup.is_none()
                && began.elapsed() < Duration::from_secs(60)
            {
                tokio::time::sleep(Duration::from_millis(1)).await;
            }
            engine.set_super_seeding(&probe, false).await.unwrap();
            began.elapsed()
        })
    };
    let mut up = None;
    let mut first_seed = None;
    let mut loaded = None;
    let end = began + Duration::from_secs(120);
    while Instant::now() < end && (loaded.is_none() || first_seed.is_none()) {
        let snap = engine.snapshot();
        if up.is_none() && snap.intake_link.is_up() {
            up = Some(began.elapsed());
        }
        if first_seed.is_none() && snap.torrents.iter().any(|r| r.state == SeedState::Seeding) {
            first_seed = Some(began.elapsed());
        }
        if loaded.is_none() && up.is_some() && unloaded(&engine) == 0 {
            loaded = Some(began.elapsed());
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    let command = command.await.unwrap();
    eprintln!(
        "list of {N}: session up {up:?}, a command answered {command:?}, first seed {first_seed:?}, all loaded {loaded:?}"
    );
    assert!(loaded.is_some() && first_seed.is_some());
    engine.shutdown().await;
}

/// How long it takes to load a few downloads of many files each, all finished, while Air seeds
/// a release of its own: the looks at the disk for each file (issue #11, part D).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn downloads_of_many_files_load_with_few_looks_at_the_disk() {
    init_logs();
    let tmp = tempfile::tempdir().unwrap();
    let downloads = tmp.path().join("downloads");
    const N: usize = 24;
    const FILES: usize = 400;
    let made = make_many(&downloads, N, FILES, |_| true).await;
    let cfg = test_config(tmp.path());
    write_list(&cfg, &made, |_| true);
    let tracker = FakeTracker::start().await;
    let release = make_release(tmp.path(), &tracker.url()).await;
    {
        let data = cfg.data_dir();
        let file = data.join("torrents").join(format!("{}.torrent", release.info_hash));
        std::fs::write(&file, &release.torrent).unwrap();
        let mut store = Store::load(data.join("seeds.json")).unwrap();
        store.seeds.push(Seed {
            info_hash: release.info_hash.clone(),
            name: "Release.2026".into(),
            folder: release.parent.join("Release.2026"),
            torrent_file: file,
            kind: Kind::Air,
            ..Default::default()
        });
        store.save().unwrap();
    }

    let began = Instant::now();
    let engine = start(&cfg);
    wait_until("the list is loaded", 120, || {
        engine.snapshot().intake_link.is_up() && unloaded(&engine) == 0
    })
    .await;
    let loaded = began.elapsed();
    eprintln!("{N} downloads of {FILES} files: all loaded in {loaded:?}");
    for m in &made {
        assert_ne!(row(&engine, &m.hash).state, SeedState::Error, "{}", m.name);
    }
    engine.shutdown().await;
}
