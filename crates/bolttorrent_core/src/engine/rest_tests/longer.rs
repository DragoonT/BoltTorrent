//! Files that are whole and longer than the torrent says (issue #100). The bytes after the end go only when
//! the person says so (`cut_extra`), whatever brings the torrent into its session; a file the download has
//! something to write to gets its length.

use super::*;
use crate::adding::AddOptions;
use librqbit::storage::readonly::ReadOnlyStorageFactory;

const MAP: [u8; 2] = [0xFF, 0xC0];

/// `made` with something after the end of a.bin and c.bin.
fn grown(made: &Files) -> Files {
    let mut there = made.clone();
    there[0].1.extend([7; 77]);
    there[2].1.extend([9; 4 * PIECE + 321]);
    there
}

fn put_all(b: &Bench, seed: &Seed, files: &Files) {
    for (rel, data) in files {
        put_file(&b.engine, seed, rel, data);
    }
}

fn assert_there(folder: &Path, files: &Files, way: &str) {
    for (rel, data) in files {
        let now = std::fs::read(folder.join(rel)).unwrap();
        assert_eq!(now.len(), data.len(), "{way}: the length of {rel}");
        assert!(now == *data, "{way}: {rel}");
    }
}

async fn seeds(b: &Bench, seed: &Seed) {
    b.until("it seeds", || b.row(seed).state == SeedState::Seeding).await;
    b.tick().await;
}

fn plant_map(b: &Bench, seed: &Seed) {
    let id = Id20::from_str(&seed.info_hash).unwrap();
    let saved = b.root.join("state/session-intake").join(format!("{id:?}.bitv"));
    std::fs::create_dir_all(saved.parent().unwrap()).unwrap();
    std::fs::write(saved, MAP).unwrap();
}

/// Out of the list, its files and its .torrent stay.
fn unlist(b: &Bench, seed: &Seed) {
    b.sh().store.lock().seeds.retain(|s| s.info_hash != seed.info_hash);
    b.sh().metadata.lock().remove(&seed.info_hash);
}

/// A start of the program with a finished torrent, by its saved map and without one, then "Check files",
/// a pause and a resume.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_start_and_a_check_leave_the_extra_bytes() {
    for (salt, has_map) in [(500, true), (510, false)] {
        let dir = tempfile::tempdir().unwrap();
        let b = Bench::new(dir.path(), 1).await;
        let made = files(salt);
        let there = grown(&made);
        let seed = listed_real(&b.engine, &b.root, "Set", &made, 1).await;
        put_all(&b, &seed, &there);
        b.sh().store.lock().find_mut(&seed.info_hash).unwrap().finished_unix = Some(5);
        if has_map {
            plant_map(&b, &seed);
        }
        b.attach(&seed, Vec::new()).await;
        seeds(&b, &seed).await;
        assert_there(&seed.folder, &there, "a start");
        b.engine.recheck(&seed.info_hash).await.unwrap();
        seeds(&b, &seed).await;
        assert_there(&seed.folder, &there, "Check files");
        b.engine.set_paused(&seed.info_hash, true).await.unwrap();
        b.engine.set_paused(&seed.info_hash, false).await.unwrap();
        seeds(&b, &seed).await;
        assert_there(&seed.folder, &there, "a resume");
        b.stop().await;
    }
}

/// Added over files that are there, by hand and from qBittorrent, whose map says it has all.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_add_over_the_files_leaves_the_extra_bytes() {
    for (salt, from_qb) in [(520, false), (530, true)] {
        let dir = tempfile::tempdir().unwrap();
        let b = Bench::new(dir.path(), 1).await;
        let made = files(salt);
        let there = grown(&made);
        let seed = listed_real(&b.engine, &b.root, "Set", &made, 1).await;
        put_all(&b, &seed, &there);
        unlist(&b, &seed);
        let request = if from_qb {
            let backup = b.root.join("BT_backup");
            std::fs::create_dir_all(&backup).unwrap();
            std::fs::copy(&seed.torrent_file, backup.join(format!("{}.torrent", seed.info_hash))).unwrap();
            let save = b.root.join("in").display().to_string().replace('\\', "/");
            let mut resume = b"d10:added_timei1700000000e14:completed_timei1700100000e6:pausedi0e6:pieces10:".to_vec();
            resume.extend([1; 10]);
            resume.extend(format!("12:qBt-savePath{0}:{save}9:save_path{0}:{save}e", save.len()).bytes());
            std::fs::write(backup.join(format!("{}.fastresume", seed.info_hash)), resume).unwrap();
            let request = crate::qb_import::read(&backup, &seed.info_hash).unwrap().request;
            AddRequest { source: Source::File(seed.torrent_file.clone()), ..request }
        } else {
            AddRequest {
                source: Source::File(seed.torrent_file.clone()),
                kind: Kind::Intake,
                folder: b.root.join("in"),
                only_files: None,
                start_paused: false,
                ratio_limit: None,
                opts: AddOptions::default(),
            }
        };
        assert_eq!(b.engine.add_request(request).await.unwrap(), seed.info_hash);
        assert_eq!(b.sh().seed(&seed.info_hash).unwrap().folder, seed.folder);
        seeds(&b, &seed).await;
        assert_there(&seed.folder, &there, if from_qb { "qBittorrent" } else { "an add" });
        b.stop().await;
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_existing_folder_keeps_the_extra_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let b = Bench::new(dir.path(), 1).await;
    let made = files(540);
    let there = grown(&made);
    let seed = listed_real(&b.engine, &b.root, "Set", &made, 1).await;
    let copy = b.root.join("My copy");
    for (rel, data) in &there {
        std::fs::create_dir_all(copy.join(rel).parent().unwrap()).unwrap();
        std::fs::write(copy.join(rel), data).unwrap();
    }
    let found = b.engine.use_folder(&seed.info_hash, copy.clone()).await.unwrap();
    assert!(found.is_complete(), "{found:?}");
    seeds(&b, &seed).await;
    assert_there(&copy, &there, "Use existing folder");
    b.stop().await;
}

/// Air never changes a file, whatever its length: its session has the storage that cannot (`sessions.rs`).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn air_leaves_a_longer_file() {
    let dir = tempfile::tempdir().unwrap();
    let mut b = Bench::new(dir.path(), 1).await;
    let options = SessionOptions {
        disable_persistence_restore: true,
        listen: None,
        seed_only: true,
        default_storage_factory: Some(ReadOnlyStorageFactory::default().boxed()),
        ..Default::default()
    };
    b.sessions.air = Some(Session::new_with_opts(dir.path().join("session"), options).await.unwrap());
    b.sh().view.lock().sessions = b.sessions.clone();
    let made = files(550);
    let there = grown(&made);
    let seed = listed_real(&b.engine, &b.root, "Set", &made, 1).await;
    b.sh().store.lock().find_mut(&seed.info_hash).unwrap().kind = Kind::Air;
    let air = b.sessions.get(Kind::Air).unwrap();
    let attach = async || {
        let _guard = b.sh().op_lock.lock().await;
        let seed = b.sh().seed(&seed.info_hash).unwrap();
        b.sh().attach(air, &seed, Vec::new(), false).await;
    };
    // They grow while it seeds, and a check and a start follow.
    put_all(&b, &seed, &made);
    attach().await;
    seeds(&b, &seed).await;
    put_all(&b, &seed, &there);
    let _ = b.engine.recheck(&seed.info_hash).await;
    for _ in 0..50 {
        b.tick().await;
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_there(&seed.folder, &there, "Air's check");
    attach().await;
    for _ in 0..50 {
        b.tick().await;
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_there(&seed.folder, &there, "Air's start");
    b.stop().await;
}

/// A download that lacks something: a longer file that is whole stays as it is, also when its check comes
/// last and when it is chosen later; one that is damaged is written to and gets its length.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn only_a_file_that_is_written_to_gets_its_length() {
    for (salt, waits) in [(560, false), (570, true)] {
        let dir = tempfile::tempdir().unwrap();
        let mut b = Bench::new(dir.path(), 1).await;
        let made = files(salt);
        let there = grown(&made);
        let seed = listed_real(&b.engine, &b.root, "Set", &made, 1).await;
        let peer = b.seeder(&seed, &made).await;
        put_file(&b.engine, &seed, "a.bin", &there[0].1);
        let mut damaged = there[2].1.clone();
        damaged[PIECE + 7] ^= 0xFF;
        put_file(&b.engine, &seed, "c.bin", &damaged);
        if waits {
            // b/b.bin comes first, the others are read after it.
            b.take_place();
            b.attach(&seed, vec![peer]).await;
            b.until("what is missing is here", || b.missing(&seed) == Some(0)).await;
            b.free_place();
        } else {
            b.sh().store.lock().find_mut(&seed.info_hash).unwrap().only_files = Some(vec![1, 2]);
            b.attach(&seed, vec![peer]).await;
            b.until("the chosen ones are here", || b.row(&seed).finished).await;
            b.engine.set_only_files(&seed.info_hash, vec![0, 1, 2]).await.unwrap();
        }
        seeds(&b, &seed).await;
        let folder = &seed.folder;
        assert_eq!(read(folder, "a.bin").len(), there[0].1.len(), "whole, waits: {waits}");
        assert!(read(folder, "a.bin") == there[0].1);
        for (rel, data) in &made[1..] {
            assert!(read(folder, rel) == *data, "{rel}, waits: {waits}");
        }
        b.stop().await;
    }
}
