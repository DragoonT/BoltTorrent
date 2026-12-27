//! A data folder carried to another place (issue #93): the list names our copies of the .torrent files by their whole path.

use std::path::Path;

use crate::common::*;
use bolttorrent_core::{Config, Engine, SeedState, Source};
use tokio::runtime::Handle;

async fn start(cfg: &Config) -> Engine {
    let engine = Engine::start(cfg.clone(), FakeProbe::new(&cfg.interface, true), Handle::current()).unwrap();
    wait_link(&engine).await;
    engine
}

fn copy_all(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap().flatten() {
        let (path, to) = (entry.path(), to.join(entry.file_name()));
        if path.is_dir() {
            copy_all(&path, &to);
        } else {
            std::fs::copy(&path, &to).unwrap();
        }
    }
}

/// One torrent of Air and one of Intake, whose files lie in the data folder, as a server without a "Downloads" keeps
/// them. `old_stays`: the folder is copied, its old .torrent files are damaged, and it goes after the copy's first start.
async fn moves(old_stays: bool) {
    init_logs();
    let tmp = tempfile::tempdir().unwrap();
    let tracker = FakeTracker::start().await;
    let air = make_single(tmp.path(), 1, &tracker).await;
    let tor = make_single(tmp.path(), 2, &tracker).await;
    let source = serve(&tor, &tracker).await;
    let cfg = test_config(tmp.path());
    let old = cfg.data_dir();
    let engine = start(&cfg).await;
    engine.add(&air.torrent_file, tmp.path()).await.unwrap();
    engine.add_request(intake(Source::File(tor.torrent_file.clone()), old.join("downloads"))).await.unwrap();
    let both_seed = |engine: &Engine| [&air.hash, &tor.hash].iter().all(|h| row(engine, h).state == SeedState::Seeding);
    wait_until("both seed", 40, || both_seed(&engine)).await;
    source.stop().await;
    fetch(&engine, &air, tmp.path().join("peer")).await;
    engine.shutdown().await;
    let had = |engine: &Engine| {
        [&air.hash, &tor.hash].map(|h| {
            let r = row(engine, h);
            (r.uploaded_bytes, r.downloaded_bytes, r.added_unix)
        })
    };
    let before = had(&engine);
    assert!(before[0].0 >= air.len && before[1].1 >= tor.len, "{before:?}");
    drop(engine);
    let text = std::fs::read_to_string(old.join("seeds.json")).unwrap();
    let whole = serde_json::to_string(old.join("torrents").to_str().unwrap()).unwrap();
    assert!(text.contains(whole.trim_matches('"')), "the list has whole paths, as every version writes them");

    let new = tmp.path().join("another place");
    if old_stays {
        copy_all(&old, &new);
        for file in std::fs::read_dir(old.join("torrents")).unwrap().flatten() {
            std::fs::write(file.path(), "stale").unwrap();
        }
    } else {
        std::fs::rename(&old, &new).unwrap();
    }
    let cfg = Config { data_dir: Some(new.clone()), ..cfg };
    // The second start reads what the first has written.
    for _ in 0..2 {
        let engine = start(&cfg).await;
        wait_until("both seed in the new place", 30, || both_seed(&engine)).await;
        assert_eq!(had(&engine), before);
        for hash in [&air.hash, &tor.hash] {
            assert!(engine.torrent_file(hash).unwrap().starts_with(&new));
        }
        assert_eq!(row(&engine, &tor.hash).folder, new.join("downloads"));
        engine.shutdown().await;
        if old.exists() {
            std::fs::remove_dir_all(&old).unwrap();
        }
    }
    let text = std::fs::read_to_string(new.join("seeds.json")).unwrap();
    assert!(!text.contains(whole.trim_matches('"')), "nothing leads to the old place any more");
    assert!(!old.exists(), "and it is not made again");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_moved_data_folder_goes_on_where_it_is() {
    moves(false).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_copied_data_folder_reads_its_own_files() {
    moves(true).await;
}
