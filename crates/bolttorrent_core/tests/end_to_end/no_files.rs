//! Issue #104: a torrent added paused with no file chosen, and issue #178: one whose files were all left out later.
//! It stands until some are chosen, whatever is asked of it, and is never taken for a finished one.

use crate::{
    common::*,
    disk_files::{Multi, make_multi, serve_multi, started},
};
use bolttorrent_core::{AddRequest, Config, Engine, FilePriority, Kind, PauseReason, SeedState, Source, store::Store};

const NO_FILES: &str = "No files are chosen in this torrent yet";

async fn season(root: &std::path::Path, tracker: &FakeTracker) -> Multi {
    let files = [("e1.mkv", 150_000), ("e2.mkv", 90_000), ("e3.mkv", 70_000)];
    make_multi(root, "Season", &files, 32 * 1024, tracker).await
}

fn with_none(t: &Multi, root: &std::path::Path) -> AddRequest {
    AddRequest {
        only_files: Some(Vec::new()),
        start_paused: true,
        ..intake(Source::File(t.torrent.clone()), root.join("intake"))
    }
}

/// It stands as one nobody has begun, and the disk has nothing of it.
fn assert_stands(engine: &Engine, hash: &str, cfg: &Config, root: &std::path::Path) {
    let r = row(engine, hash);
    assert_eq!((r.state.clone(), r.pause_reason), (SeedState::Paused, Some(PauseReason::Manual)), "{:?}", r.error);
    assert!(r.no_files && !r.finished && !r.forced && r.finished_unix.is_none());
    assert_eq!((r.selected_bytes, r.progress_bytes, &r.error), (0, 0, &None));
    assert!(engine.files(hash).unwrap().iter().all(|f| !f.included && f.have_bytes == 0));
    assert!(!root.join("intake").exists(), "no folder is made for it");
    let store = Store::load(cfg.data_dir().join("seeds.json")).unwrap();
    assert_eq!(store.find(hash).unwrap().only_files, Some(Vec::new()), "nothing, not everything");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn it_is_added_only_paused() {
    let tmp = tempfile::tempdir().unwrap();
    let tracker = FakeTracker::start().await;
    let t = season(tmp.path(), &tracker).await;
    let cfg = test_config(tmp.path());
    let engine = started(&cfg).await;

    let runs = AddRequest { start_paused: false, ..with_none(&t, tmp.path()) };
    let refused = engine.add_request(runs).await.unwrap_err();
    assert!(refused.to_string().contains("at least one file"), "{refused:#}");
    assert!(engine.snapshot().torrents.is_empty());

    let hash = engine.add_request(with_none(&t, tmp.path())).await.unwrap();
    assert_stands(&engine, &hash, &cfg, tmp.path());
    engine.shutdown().await;
}

/// Whoever asks, it does not start: alone it says why, among others it is passed over.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn nothing_starts_it() {
    let tmp = tempfile::tempdir().unwrap();
    let tracker = FakeTracker::start().await;
    let t = season(tmp.path(), &tracker).await;
    let other = make_single(tmp.path(), 4, &tracker).await;
    let cfg = test_config(tmp.path());
    let engine = started(&cfg).await;
    let hash = engine.add_request(with_none(&t, tmp.path())).await.unwrap();
    let elsewhere = tmp.path().join("other");
    let other = AddRequest { start_paused: true, ..intake(Source::File(other.torrent_file.clone()), elsewhere) };
    let other = engine.add_request(other).await.unwrap();
    let stands = || assert_stands(&engine, &hash, &cfg, tmp.path());

    for refused in [
        engine.set_paused(&hash, false).await.unwrap_err(),
        engine.set_forced(&hash, true).await.unwrap_err(),
        engine.recheck(&hash).await.unwrap_err(),
    ] {
        assert!(refused.to_string().contains(NO_FILES), "{refused:#}");
        stands();
    }
    let one = engine.resume(vec![hash.clone()]).await.unwrap();
    assert!(one.done.is_empty() && one.failed[0].1.contains(NO_FILES), "{one:?}");

    let both = engine.resume(vec![hash.clone(), other.clone()]).await.unwrap();
    assert_eq!((both.done, both.failed), (vec![other.clone()], vec![]));
    stands();
    engine.pause_all(None, true).await.unwrap();
    let all = engine.pause_all(None, false).await.unwrap();
    assert_eq!((all.done, all.failed, all.own_pause), (vec![other], vec![], vec![]));
    stands();
    engine.pause_session(None, true).await.unwrap();
    engine.pause_session(None, false).await.unwrap();
    stands();
    // The queue has looked at the list a few times.
    tokio::time::sleep(std::time::Duration::from_millis(2500)).await;
    stands();
    engine.shutdown().await;

    let engine = started(&cfg).await;
    tokio::time::sleep(std::time::Duration::from_millis(1500)).await;
    assert_stands(&engine, &hash, &cfg, tmp.path());
    engine.shutdown().await;
}

/// With a file chosen it is a paused download as any other, after a restart too, and downloads that file.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn chosen_files_make_it_a_download() {
    chosen_and_started(false).await;
}

/// The same where the parts of files left out have a folder of their own (issue #55): all of them are left out.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn chosen_files_come_out_of_the_folder_for_parts() {
    chosen_and_started(true).await;
}

async fn chosen_and_started(parts: bool) {
    let tmp = tempfile::tempdir().unwrap();
    let tracker = FakeTracker::start().await;
    let t = season(tmp.path(), &tracker).await;
    let _seeder = serve_multi(&t, &tracker).await;
    let cfg = test_config(tmp.path());
    let engine = started(&cfg).await;
    if parts {
        engine.set_parts_in(bolttorrent_core::PartsIn::Folder(tmp.path().join("Parts"))).await.unwrap();
    }
    let hash = engine.add_request(with_none(&t, tmp.path())).await.unwrap();
    engine.shutdown().await;
    let engine = started(&cfg).await;

    engine.set_only_files(&hash, Vec::new()).await.unwrap();
    assert!(row(&engine, &hash).no_files, "it had none");
    let second = engine.files(&hash).unwrap().iter().find(|f| f.path.ends_with(&["e2.mkv".into()])).unwrap().index;
    engine.set_file_priority(&hash, vec![second], FilePriority::High).await.unwrap();
    let r = row(&engine, &hash);
    assert!(!r.no_files && !r.finished && r.state == SeedState::Paused);
    assert_eq!(r.selected_bytes, 90_000);
    tokio::time::sleep(std::time::Duration::from_millis(1500)).await;
    assert_eq!(row(&engine, &hash).state, SeedState::Paused, "it waits to be started");
    // Left out and chosen once more, it waits as before.
    engine.set_file_priority(&hash, vec![second], FilePriority::Skip).await.unwrap();
    assert_stands(&engine, &hash, &cfg, tmp.path());
    engine.set_file_priority(&hash, vec![second], FilePriority::Normal).await.unwrap();
    assert_eq!(row(&engine, &hash).state, SeedState::Paused);

    engine.set_paused(&hash, false).await.unwrap();
    wait_until("the chosen file is here", 30, || row(&engine, &hash).finished).await;
    let r = row(&engine, &hash);
    assert_eq!((r.kind, r.progress_bytes), (Kind::Intake, 90_000));
    let got = std::fs::read(r.folder.join("e2.mkv")).unwrap();
    assert_eq!(got, std::fs::read(t.parent.join("Season/e2.mkv")).unwrap());
    engine.shutdown().await;
}

/// Issue #178: all files of a running download are left out. Its place in the queue goes to the next one, a restart
/// finds it so, and with files chosen again it goes on by itself, from what it had.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_running_one_without_files_stands_and_goes_on_with_them() {
    let tmp = tempfile::tempdir().unwrap();
    let tracker = FakeTracker::start().await;
    let t = season(tmp.path(), &tracker).await;
    let next = make_single(tmp.path(), 4, &tracker).await;
    let cfg = test_config(tmp.path());
    let engine = started(&cfg).await;
    engine.set_max_active(1).await.unwrap();
    let whole = AddRequest { only_files: Some(vec![0]), start_paused: false, ..with_none(&t, tmp.path()) };
    let hash = engine.add_request(whole).await.unwrap();
    let elsewhere = tmp.path().join("other");
    let next = engine.add_request(intake(Source::File(next.torrent_file.clone()), elsewhere)).await.unwrap();
    let seeder = serve_multi(&t, &tracker).await;
    engine.reannounce(&hash).unwrap();
    wait_until("the first file is here", 60, || row(&engine, &hash).finished).await;
    let first = row(&engine, &hash).finished_unix;
    seeder.stop().await;
    // More of it, which nobody has now: it downloads again.
    engine.set_only_files(&hash, vec![0, 1]).await.unwrap();
    engine.move_in_queue(&hash, 0).await.unwrap();
    wait_until("it has the place", 30, || {
        row(&engine, &hash).state == SeedState::Downloading && row(&engine, &next).state == SeedState::Queued
    })
    .await;
    let folder = row(&engine, &hash).folder.clone();
    let there = || std::fs::read(folder.join("e1.mkv")).unwrap();
    let data = there();

    engine.set_only_files(&hash, Vec::new()).await.unwrap();
    let stands = |engine: &Engine| {
        let r = row(engine, &hash);
        assert_eq!((r.state.clone(), r.pause_reason), (SeedState::Paused, Some(PauseReason::Manual)));
        assert!(r.no_files && !r.finished && r.finished_unix.is_none() && r.error.is_none());
        assert_eq!((r.selected_bytes, r.progress_bytes), (0, 0));
        assert_eq!(engine.files(&hash).unwrap()[0].have_bytes, 150_000, "it is known what lies there");
        assert!(there() == data);
    };
    stands(&engine);
    wait_until("the next has its place", 30, || row(&engine, &next).state == SeedState::Downloading).await;
    let done = || engine.events().iter().filter(|e| e.text.contains("Download complete")).count();
    let (before, refused) = (done(), engine.set_paused(&hash, false).await.unwrap_err());
    assert!(refused.to_string().contains(NO_FILES), "{refused:#}");
    tokio::time::sleep(std::time::Duration::from_millis(2500)).await;
    stands(&engine);
    assert_eq!(done(), before);
    engine.remove(&next, false).await.unwrap();
    engine.shutdown().await;

    let engine = started(&cfg).await;
    tokio::time::sleep(std::time::Duration::from_millis(1500)).await;
    stands(&engine);
    let _seeder = serve_multi(&t, &tracker).await;
    engine.set_only_files(&hash, vec![0, 1]).await.unwrap();
    wait_until("it goes on by itself", 60, || row(&engine, &hash).finished).await;
    let r = row(&engine, &hash);
    assert!(r.finished_unix >= first && r.progress_bytes == 240_000);
    // The first file is not fetched a second time.
    assert!(r.downloaded_bytes < 150_000 + 90_000 + 3 * 32 * 1024, "{}", r.downloaded_bytes);
    engine.shutdown().await;
}
