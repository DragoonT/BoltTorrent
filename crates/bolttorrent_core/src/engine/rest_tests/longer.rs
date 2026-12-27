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
            // Nothing is downloaded before the longer files are read: they may be somebody else's (issue #115).
            b.take_place();
            b.attach(&seed, vec![peer]).await;
            for _ in 0..20 {
                b.tick().await;
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
            assert!(b.handle(&seed).live().is_none() && !seed.folder.join("b/b.bin").exists());
            assert_eq!(read(&seed.folder, "c.bin").len(), damaged.len());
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

/// Files that share pieces, as in most torrents: a.bin ends in the piece small.txt lies in, and big.bin begins
/// there.
fn unaligned(salt: u64) -> Files {
    vec![
        ("a.bin", noise(salt + 1, 3 * PIECE + 5000)),
        ("big.bin", noise(salt + 2, 4 * PIECE)),
        ("small.txt", noise(salt + 3, 700)),
    ]
}

fn with_tail(data: &[u8]) -> Vec<u8> {
    [data, &[7; 2 * PIECE]].concat()
}

fn starts_right(now: &[u8], data: &[u8]) -> bool {
    now.len() == data.len() + 2 * PIECE && now[..data.len()] == *data && now[data.len()..].iter().all(|b| *b == 7)
}

/// A whole file whose neighbour is gone: only the piece they share is missing, and what stands after the
/// file's end stays, with a place in the line of checks at once or later. So it is with a small file that has no piece of its own, of which nobody can say
/// anything. The download then writes the shared piece and leaves the rest of them alone.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_neighbour_that_is_gone_costs_no_bytes() {
    for (salt, waits) in [(580, false), (590, true)] {
        let dir = tempfile::tempdir().unwrap();
        let mut b = Bench::new(dir.path(), 1).await;
        let made = unaligned(salt);
        let seed = listed_real(&b.engine, &b.root, "Set", &made, 1).await;
        let peer = b.seeder(&seed, &made).await;
        put_file(&b.engine, &seed, "a.bin", &with_tail(&made[0].1));
        put_file(&b.engine, &seed, "small.txt", &with_tail(&made[2].1));
        if waits {
            b.take_place();
        }
        b.attach(&seed, Vec::new()).await;
        b.tick().await;
        b.free_place();
        b.until("it runs", || b.handle(&seed).live().is_some()).await;
        b.until("all is read", || b.missing(&seed).is_none()).await;
        b.tick().await;
        for i in [0, 2] {
            let (rel, data) = &made[i];
            assert!(starts_right(&read(&seed.folder, rel), data), "{rel}, waits: {waits}");
        }
        b.meet(&seed, peer).await;
        b.until("it is finished", || b.row(&seed).finished).await;
        assert!(read(&seed.folder, "big.bin") == made[1].1);
        for i in [0, 2] {
            let (rel, data) = &made[i];
            assert!(starts_right(&read(&seed.folder, rel), data), "{rel}, finished, waits: {waits}");
        }
        b.stop().await;
    }
}

/// The neighbour is not chosen, and gone: a finished download starts and is checked.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_neighbour_that_is_left_out_costs_no_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let b = Bench::new(dir.path(), 1).await;
    let made = unaligned(600);
    let seed = listed_real(&b.engine, &b.root, "Set", &made, 1).await;
    {
        let mut store = b.sh().store.lock();
        let record = store.find_mut(&seed.info_hash).unwrap();
        (record.finished_unix, record.only_files) = (Some(5), Some(vec![0]));
    }
    put_file(&b.engine, &seed, "a.bin", &with_tail(&made[0].1));
    for way in ["a start", "Check files", "a resume"] {
        match way {
            "a start" => b.attach(&seed, Vec::new()).await,
            "Check files" => b.engine.recheck(&seed.info_hash).await.unwrap(),
            _ => {
                b.engine.set_paused(&seed.info_hash, true).await.unwrap();
                b.engine.set_paused(&seed.info_hash, false).await.unwrap();
            }
        }
        b.until(way, || b.handle(&seed).live().is_some()).await;
        for _ in 0..20 {
            b.tick().await;
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        assert!(starts_right(&read(&seed.folder, "a.bin"), &made[0].1), "{way}");
    }
    b.stop().await;
}

/// Another file altogether under the name: it lacks pieces that are its alone. When the user lets the download go
/// on (issue #115), it is downloaded over and gets its length, whether its neighbours are there or not.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn another_file_under_the_name_gets_its_length() {
    let dir = tempfile::tempdir().unwrap();
    let mut b = Bench::new(dir.path(), 1).await;
    let made = unaligned(610);
    let seed = listed_real(&b.engine, &b.root, "Set", &made, 1).await;
    let peer = b.seeder(&seed, &made).await;
    put_file(&b.engine, &seed, "a.bin", &noise(999, 6 * PIECE));
    put_file(&b.engine, &seed, "small.txt", &made[2].1);
    b.attach(&seed, vec![peer]).await;
    b.until("it asks", || b.sh().seed(&seed.info_hash).unwrap().found_part.is_some()).await;
    assert_eq!(read(&seed.folder, "a.bin").len(), 6 * PIECE);
    // The word is enough: it goes on as it stands in its session.
    b.engine.download_rest(&seed.info_hash).await.unwrap();
    b.until("it is finished", || b.row(&seed).finished).await;
    b.assert_whole(&seed, &made);
    b.stop().await;
}

/// An empty file that is gone is made when a finished download goes on after its check found something
/// missing; one the user has written something into stays as it is.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_empty_file_is_made_and_never_emptied() {
    for (salt, mine) in [(620, None), (630, Some("mine"))] {
        let dir = tempfile::tempdir().unwrap();
        let mut b = Bench::new(dir.path(), 1).await;
        let mut made = files(salt);
        made.push(("empty.txt", Vec::new()));
        let seed = listed_real(&b.engine, &b.root, "Set", &made, 1).await;
        let peer = b.seeder(&seed, &made).await;
        b.sh().store.lock().find_mut(&seed.info_hash).unwrap().finished_unix = Some(5);
        put_all(&b, &seed, &made);
        let mut damaged = made[2].1.clone();
        damaged[PIECE + 7] ^= 0xFF;
        put_file(&b.engine, &seed, "c.bin", &damaged);
        let empty = seed.folder.join("empty.txt");
        match mine {
            Some(text) => std::fs::write(&empty, text).unwrap(),
            None => std::fs::remove_file(&empty).unwrap(),
        }
        b.attach(&seed, vec![peer]).await;
        b.until("it is repaired", || read(&seed.folder, "c.bin") == made[2].1).await;
        b.until("the empty file", || empty.exists()).await;
        assert_eq!(std::fs::read_to_string(&empty).unwrap(), mine.unwrap_or_default());
        b.stop().await;
    }
}
