//! Issue #176: the room for whole files is taken in portions, on a drive that is slow (`SLOW_DRIVES`).

use super::{drop_files::tests::World, *};
use crate::disk::{SLOW_DRIVES, SlowDrive};

const PORTION: u64 = 20_000;
/// Taken in 45 portions.
const FILES: &[(&str, usize)] = &[("a.bin", 300_000), ("b.bin", 300_000), ("c.bin", 300_000)];

/// A download of nothing here yet, its room taken as slowly as `takes` says for each portion.
async fn on_a_slow_drive(takes: Duration) -> World {
    let mut w = World::listed(FILES, Default::default()).await;
    w.engine().set_disk_options(true, None, false, false).await.unwrap();
    slow(&w, takes);
    w.open().await;
    w
}

fn slow(w: &World, takes: Duration) {
    let mut drives = SLOW_DRIVES.lock();
    drives.retain(|d| d.under != w.root());
    drives.push(SlowDrive { under: w.root().to_owned(), portion: PORTION, takes });
}

fn row(w: &World) -> Option<TorrentRow> {
    w.sh().publish();
    w.engine().snapshot().torrents.iter().find(|r| r.info_hash == w.hash).cloned()
}

fn lengths(w: &World) -> Vec<u64> {
    let at = |name: &str| std::fs::metadata(w.home().join(name)).map_or(0, |m| m.len());
    FILES.iter().map(|(name, _)| at(name)).collect()
}

/// Ticks until the row says that room is taken, and says how far it is.
async fn reserving(w: &World) -> f32 {
    for _ in 0..600 {
        w.tick().await;
        if let Some(SeedState::Reserving { fraction }) = row(w).map(|r| r.state) {
            return fraction;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("never: {:?}", row(w).map(|r| r.state));
}

fn again(w: &World, start_paused: bool) -> AddRequest {
    AddRequest {
        source: Source::File(w.root().join("Pack.torrent")),
        kind: Kind::Intake,
        folder: w.root().join("dl"),
        only_files: None,
        start_paused,
        ratio_limit: None,
        opts: Default::default(),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_row_says_that_room_is_taken_and_how_far_it_is() {
    let w = on_a_slow_drive(Duration::from_millis(80)).await;
    let first = reserving(&w).await;
    assert!(first > 0.0 && first < 1.0, "{first}");
    let shown = row(&w).unwrap();
    assert!(shown.check.is_none(), "its check is over: {:?}", shown.check);
    assert!(w.engine().files(&w.hash).unwrap().iter().all(|f| f.check.is_none() && f.have_bytes == 0));
    tokio::time::sleep(Duration::from_millis(400)).await;
    assert!(reserving(&w).await > first);
    slow(&w, Duration::ZERO);
    w.settle().await;
    assert_eq!(row(&w).unwrap().state, SeedState::Downloading);
    assert_eq!(lengths(&w), [300_000; 3]);
}

/// Less than a second of it is not worth a state of its own.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_short_one_does_not_flicker() {
    let w = on_a_slow_drive(Duration::from_millis(2)).await;
    for _ in 0..200 {
        w.tick().await;
        let state = row(&w).unwrap().state;
        assert!(!matches!(state, SeedState::Reserving { .. }));
        if state == SeedState::Downloading {
            break;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    w.settle().await;
    assert_eq!(lengths(&w), [300_000; 3]);
}

/// A pause ends it after a portion, and what is taken stays: it goes on from there.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_pause_ends_it_and_it_goes_on_from_there() {
    let w = on_a_slow_drive(Duration::from_millis(200)).await;
    reserving(&w).await;
    let began = Instant::now();
    w.engine().pause_one(&w.hash, true).await.unwrap();
    let handle = w.settle().await;
    assert!(began.elapsed() < Duration::from_secs(5), "{:?}", began.elapsed());
    assert!(matches!(handle.stats().state, TorrentStatsState::Paused));
    assert_eq!(row(&w).unwrap().state, SeedState::Paused);
    let there = lengths(&w);
    assert!(there[0] > 0 && there.iter().sum::<u64>() < 900_000, "{there:?}");
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(lengths(&w), there, "nothing goes on behind it");

    w.engine().pause_one(&w.hash, false).await.unwrap();
    let on = reserving(&w).await;
    assert!(on > 0.0 && lengths(&w)[0] >= there[0]);
    // Stopped once more, now while it runs.
    let began = Instant::now();
    w.engine().pause_one(&w.hash, true).await.unwrap();
    assert!(began.elapsed() < Duration::from_secs(5), "{:?}", began.elapsed());
    slow(&w, Duration::ZERO);
    w.engine().pause_one(&w.hash, false).await.unwrap();
    for _ in 0..400 {
        w.tick().await;
        if lengths(&w) == [300_000; 3] {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("{:?}", lengths(&w));
}

/// What was downloaded before stays whole through a stopped one, and is shown meanwhile.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_stopped_one_loses_no_data() {
    let mut w = World::listed(FILES, Default::default()).await;
    std::fs::create_dir_all(w.home()).unwrap();
    std::fs::write(w.home().join("a.bin"), &w.data("a.bin")[..100_000]).unwrap();
    std::fs::write(w.home().join("b.bin"), w.data("b.bin")).unwrap();
    w.engine().set_disk_options(true, None, false, false).await.unwrap();
    slow(&w, Duration::from_millis(200));
    w.open().await;
    reserving(&w).await;
    w.engine().pause_one(&w.hash, true).await.unwrap();
    tokio::time::sleep(Duration::from_millis(600)).await;
    let there = lengths(&w);
    assert!(there[0] > 100_000 && there[0] < 300_000 && there[2] == 0, "{there:?}");
    let a = std::fs::read(w.home().join("a.bin")).unwrap();
    assert!(a[..100_000] == w.data("a.bin")[..100_000] && a[100_000..].iter().all(|b| *b == 0));
    assert!(std::fs::read(w.home().join("b.bin")).unwrap() == w.data("b.bin"));
    slow(&w, Duration::ZERO);
    w.engine().pause_one(&w.hash, false).await.unwrap();
    let had = w.settle().await.stats().progress_bytes;
    // Six whole pieces of a, and the seventeen that lie in b alone.
    assert_eq!(had, 23 * 16_384);

    // Its pieces are known now, and one file has no room again.
    w.close().await;
    std::fs::File::options().write(true).open(w.home().join("c.bin")).unwrap().set_len(0).unwrap();
    slow(&w, Duration::from_millis(200));
    w.open().await;
    reserving(&w).await;
    let files = w.engine().files(&w.hash).unwrap();
    let have: Vec<u64> = files.iter().map(|f| f.have_bytes).collect();
    assert!(have[0] > 80_000 && have[1] > 270_000 && have[2] == 0, "{have:?}");
    slow(&w, Duration::ZERO);
    assert_eq!(w.settle().await.stats().progress_bytes, had);
}

/// Play (issue #174) while room is taken: a file that is whole plays, and of another it says what goes on.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn play_says_that_room_is_taken() {
    let mut w = World::listed(FILES, Default::default()).await;
    w.engine().set_disk_options(true, None, false, false).await.unwrap();
    std::fs::create_dir_all(w.home()).unwrap();
    for name in ["a.bin", "b.bin"] {
        std::fs::write(w.home().join(name), w.data(name)).unwrap();
    }
    w.open().await;
    w.settle().await;
    w.close().await;
    std::fs::File::options().write(true).open(w.home().join("c.bin")).unwrap().set_len(0).unwrap();
    slow(&w, Duration::from_millis(200));
    w.open().await;
    reserving(&w).await;
    assert_eq!(w.engine().ready_to_play(&w.hash, vec![0]).await.unwrap(), [0]);
    let refused = w.engine().ready_to_play(&w.hash, vec![2]).await.unwrap_err();
    assert!(refused.to_string().contains("is being reserved"), "{refused:#}");
}

/// As reported: removed in the middle of it, with the files, and added again at once.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn removed_in_the_middle_it_can_be_added_again() {
    let w = on_a_slow_drive(Duration::from_millis(300)).await;
    reserving(&w).await;
    let began = Instant::now();
    let add = async {
        // The removal has begun: the torrent is off the list, and it holds the lock.
        while w.sh().seed(&w.hash).is_ok() {
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
        w.engine().add_request(again(&w, true)).await
    };
    let (removed, added) = tokio::join!(w.engine().remove(&w.hash, true), add);
    removed.unwrap();
    assert_eq!(added.unwrap(), w.hash);
    assert!(began.elapsed() < Duration::from_secs(9), "{:?}", began.elapsed());
    assert!(w.sh().deleting.lock().is_empty());
    assert_eq!(lengths(&w), [0; 3], "the files went");
}

/// On Linux the room lies behind the end of a file, where nobody sees it: removed in the middle of it, without
/// its files, a download that was only just added gives it back too.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn removed_in_the_middle_it_leaves_no_room_behind() {
    let w = on_a_slow_drive(Duration::from_millis(150)).await;
    reserving(&w).await;
    w.engine().remove(&w.hash, false).await.unwrap();
    let given = crate::disk::ROOM_BACK.lock().iter().filter(|p| p.starts_with(w.root())).count();
    assert!(given > 0);
}

/// The guard stands for a deletion that still runs, one that begins behind the lock too.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn files_still_being_deleted_are_waited_for_and_then_refused() {
    let w = World::listed(FILES, Default::default()).await;
    let seed = w.seed();
    let meta = w.sh().metainfo(&w.hash).unwrap();
    w.engine().remove(&w.hash, false).await.unwrap();
    let guard = w.sh().op_lock.lock().await;
    let add = w.engine().add_request(again(&w, true));
    let ends = async {
        // It is past its first look and waits for the lock.
        tokio::time::sleep(Duration::from_millis(300)).await;
        w.sh().reserve_deletion(&seed, &meta);
        drop(guard);
        tokio::time::sleep(Duration::from_millis(600)).await;
        assert!(w.sh().seed(&w.hash).is_err(), "not over files that are being deleted");
        w.sh().deleting.lock().clear();
    };
    let (added, ()) = tokio::join!(add, ends);
    added.unwrap();

    w.engine().remove(&w.hash, false).await.unwrap();
    w.sh().reserve_deletion(&seed, &meta);
    let refused = w.engine().add_request(again(&w, true)).await.unwrap_err();
    assert!(refused.to_string().contains("still being deleted"), "{refused:#}");
}

/// Ticks until the files have their whole length.
async fn whole(w: &World) {
    for _ in 0..1000 {
        w.tick().await;
        if lengths(w) == [300_000; 3] {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("{:?}", lengths(w));
}

/// Runs with a.bin alone chosen and nothing of it here, or all of it (`a_is_here`), then the drive is slow.
async fn with_a_chosen(a_is_here: bool) -> World {
    let mut w = World::listed(FILES, Default::default()).await;
    w.engine().set_disk_options(true, None, false, false).await.unwrap();
    w.engine().set_only_files(&w.hash, vec![0]).await.unwrap();
    if a_is_here {
        // With the piece it shares with b.
        std::fs::create_dir_all(w.home()).unwrap();
        std::fs::write(w.home().join("a.bin"), w.data("a.bin")).unwrap();
        std::fs::write(w.home().join("b.bin"), &w.data("b.bin")[..20_000]).unwrap();
    }
    w.open().await;
    w.settle().await;
    slow(&w, Duration::from_millis(150));
    w
}

/// Files chosen while the torrent runs: whoever chose them does not wait for their room. While another file is
/// to be downloaded that is what the torrent does; when only they are left it says that room is taken.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn files_chosen_later_get_their_room_behind() {
    for a_is_here in [false, true] {
        let w = with_a_chosen(a_is_here).await;
        assert_eq!(w.settle().await.stats().finished, a_is_here);
        let began = Instant::now();
        w.engine().set_only_files(&w.hash, vec![0, 1, 2]).await.unwrap();
        assert!(began.elapsed() < Duration::from_secs(1), "{:?}", began.elapsed());
        if a_is_here {
            assert!(reserving(&w).await < 1.0);
        } else {
            for _ in 0..25 {
                w.tick().await;
                assert_eq!(row(&w).unwrap().state, SeedState::Downloading, "{:?}", lengths(&w));
                tokio::time::sleep(Duration::from_millis(80)).await;
            }
            let there = lengths(&w);
            assert!(there[1] > 0 && there[2] < 300_000, "room is being taken: {there:?}");
        }
        slow(&w, Duration::ZERO);
        whole(&w).await;
        assert_eq!(row(&w).unwrap().state, SeedState::Downloading);
    }
}

/// A file that is unchosen gets no more room, in the middle of it or before its turn, and gets it when it is
/// chosen again. What it has by then is a file like any other that was unchosen: it can be deleted.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_unchosen_file_gets_no_more_room() {
    let w = with_a_chosen(false).await;
    w.engine().set_only_files(&w.hash, vec![0, 1, 2]).await.unwrap();
    while lengths(&w)[1] == 0 {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    w.engine().set_only_files(&w.hash, vec![0]).await.unwrap();
    // The portion under way ends.
    tokio::time::sleep(Duration::from_millis(400)).await;
    let there = lengths(&w);
    assert!(there[1] < 300_000 && there[2] == 0, "{there:?}");
    tokio::time::sleep(Duration::from_millis(700)).await;
    assert_eq!(lengths(&w), there);
    slow(&w, Duration::ZERO);
    w.engine().set_only_files(&w.hash, vec![0, 2]).await.unwrap();
    for _ in 0..500 {
        if lengths(&w)[2] == 300_000 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(lengths(&w), [300_000, there[1], 300_000]);
    w.delete(&["b.bin"]).await.unwrap();
    assert_eq!(lengths(&w), [300_000, 0, 300_000]);
    w.engine().set_only_files(&w.hash, vec![0, 1, 2]).await.unwrap();
    whole(&w).await;
}

/// The same while the torrent has not begun.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_file_unchosen_before_the_start_gets_no_more_room() {
    let w = on_a_slow_drive(Duration::from_millis(150)).await;
    reserving(&w).await;
    assert!(lengths(&w)[0] > 0);
    w.engine().set_only_files(&w.hash, vec![2]).await.unwrap();
    while lengths(&w)[2] == 0 {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let there = lengths(&w);
    assert!(there[0] < 300_000 && there[1] == 0, "{there:?}");
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(lengths(&w)[..2], there[..2]);
    // Chosen again before the others are done: it is not forgotten.
    w.engine().set_only_files(&w.hash, vec![0, 1, 2]).await.unwrap();
    slow(&w, Duration::ZERO);
    whole(&w).await;
}

/// Room is taken for minutes on a slow drive. Meanwhile it holds neither a place among the reads of the disk,
/// which all torrents share, nor one of the checks at once.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn others_are_not_held_up_by_it() {
    let mut w = World::listed(FILES, Default::default()).await;
    w.engine().set_disk_options(true, None, false, false).await.unwrap();
    w.sh().store.lock().settings.behaviour.max_checking = 1;
    w.put_all();
    w.open().await;
    w.settle().await;
    w.close().await;
    std::fs::File::options().write(true).open(w.home().join("c.bin")).unwrap().set_len(0).unwrap();
    slow(&w, Duration::from_millis(400));
    w.open().await;
    w.sh().store.lock().settings.behaviour.max_checking = 1;
    reserving(&w).await;

    let session = w.sh().session(Kind::Intake).unwrap();
    let jobs = || session.io_stats().started_jobs;
    let before = jobs();
    tokio::time::sleep(Duration::from_millis(1300)).await;
    assert!(jobs() >= before + 2, "a place for each portion: {before}, {}", jobs());

    // Another one, with a file to read, on another drive.
    let other = super::drop_files::tests::a_torrent(w.root(), "Other", 200_000).await;
    let added = w.engine().add_request(AddRequest { folder: other.1, source: Source::File(other.0), ..again(&w, false) });
    let hash = added.await.unwrap();
    for _ in 0..100 {
        w.tick().await;
        let snap = w.engine().snapshot();
        let state = |h: &str| snap.torrents.iter().find(|r| r.info_hash == h).unwrap().state.clone();
        if state(&hash) == SeedState::Seeding {
            assert!(matches!(state(&w.hash), SeedState::Reserving { .. }), "meanwhile: {:?}", state(&w.hash));
            return;
        }
        w.sh().publish();
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("it waits: {:?}", w.engine().snapshot().torrents.iter().map(|r| (r.name.clone(), r.state.clone())).collect::<Vec<_>>());
}
