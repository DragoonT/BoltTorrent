//! See `recheck.rs`: what a check the user asks for makes of the pieces chosen files share with a
//! file left out that is gone (issue #54). a | b b b | c of `PACK`, b left out.

use std::fs;

use super::{
    super::drop_files::tests::{PACK, World},
    *,
};

/// c's bytes in the piece it shares with b.
const SHARED: usize = 3 * 16384 - 45_000;

/// Everything was downloaded, then b was left out and went, and the download is complete.
async fn without_b() -> World {
    let mut w = World::new(PACK).await;
    w.engine().set_only_files(&w.hash, vec![0, 2]).await.unwrap();
    w.close().await;
    fs::remove_file(w.home().join("b.bin")).unwrap();
    w.open().await;
    assert_eq!(w.have().await, [false, false, false, true]);
    assert!(w.settle().await.stats().finished);
    w
}

async fn is_finished_after_a_check(w: &World) -> bool {
    w.engine().recheck(&w.hash).await.unwrap();
    w.settle().await.stats().finished
}

/// A small file of zeros (the power went) lies wholly in a piece that cannot be put together, and the
/// part of a larger one does: neither is called whole by a check of every file. Nor is it at the next
/// start, where nothing is read.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_check_calls_no_damaged_file_whole() {
    for (name, damaged) in [("a.bin", 0..5000), ("c.bin", 0..SHARED)] {
        let mut w = without_b().await;
        let mut data = w.data(name).to_vec();
        data[damaged].fill(0);
        fs::write(w.home().join(name), &data).unwrap();
        assert!(!is_finished_after_a_check(&w).await, "{name}");
        w.reopen().await;
        assert!(!w.settle().await.stats().finished, "{name}");
        assert!(fs::read(w.home().join(name)).unwrap() == data);
        w.close().await;
    }
}

/// The pieces c and a share with b were never here. Marked complete by hand the download is so, until
/// the user has every file read: nothing said by hand is left after that.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_check_replaces_what_was_marked_by_hand() {
    let mut w = World::new(PACK).await;
    fs::remove_file(w.home().join("b.bin")).unwrap();
    let mut c = w.data("c.bin").to_vec();
    c[..SHARED].fill(0);
    fs::write(w.home().join("c.bin"), &c).unwrap();
    w.sh().edit_seed(&w.hash, |s| {
        s.only_files = Some(vec![0, 2]);
        s.finished_unix = None;
        Ok(())
    })
    .await
    .unwrap();
    w.sh().forget_pieces(Kind::Intake, &w.hash).await.unwrap();
    w.reopen().await;
    assert!(!w.settle().await.stats().finished);
    let marked = w.engine().mark_complete(vec![w.hash.clone()], true).await.unwrap();
    assert!(marked.failed.is_empty(), "{:?}", marked.failed);
    assert!(w.settle().await.stats().finished);
    w.reopen().await;
    assert!(w.settle().await.stats().finished, "the user's word holds over a restart");

    assert!(!is_finished_after_a_check(&w).await);
    assert!(!w.seed().marked_complete);
    w.reopen().await;
    assert!(!w.settle().await.stats().finished);
    w.close().await;
}

/// Issue #62: all that is missing may be on the disk, and nobody is asked for it before that is known. Such
/// a download takes no place from one that downloads, and nobody is told that it stands still.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_download_that_looks_on_the_disk_first_takes_no_place() {
    let mut w = World::new(PACK).await;
    w.sh().edit_seed(&w.hash, |s| {
        s.only_files = Some(vec![0, 2]);
        s.finished_unix = None;
        Ok(())
    })
    .await
    .unwrap();
    w.sh().store.lock().settings.max_active_downloads = 0;
    w.close().await;
    // As 2.7 leaves it when it was marked complete: c's own piece, none that is shared with b.
    let id = Id20::from_str(&w.hash).unwrap();
    let map = w.root().join("state/session-intake").join(format!("{id:?}.bitv"));
    fs::write(&map, [0b0001_0000]).unwrap();
    let _ = fs::remove_file(map.with_extension("border"));
    w.open().await;
    let session = w.sh().session(Kind::Intake).unwrap();
    session.hold_quiet_reads(true);
    let handle = w.settle().await;
    w.tick().await;
    assert!(handle.waits_for_its_own_reads());
    assert_eq!((w.seed().paused, handle.is_paused(), handle.stats().finished), (false, false, false));
    session.hold_quiet_reads(false);
    w.have_in_time(&[true, false, true, true]).await;
    assert!(handle.stats().finished && !handle.waits_for_its_own_reads());
    drop((handle, session));
    w.close().await;
}

/// A small file that lies in one piece with a file left out has no piece of its own. Marked complete it is
/// whole all the same, whether the other one is there or not.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_file_without_a_piece_of_its_own_is_marked_complete() {
    for has_b in [false, true] {
        let mut w = World::new(PACK).await;
        w.sh().edit_seed(&w.hash, |s| {
            s.only_files = Some(vec![0]);
            s.finished_unix = None;
            Ok(())
        })
        .await
        .unwrap();
        w.close().await;
        let id = Id20::from_str(&w.hash).unwrap();
        let map = w.root().join("state/session-intake").join(format!("{id:?}.bitv"));
        fs::write(&map, [0]).unwrap();
        let _ = fs::remove_file(map.with_extension("border"));
        if !has_b {
            fs::remove_file(w.home().join("b.bin")).unwrap();
        }
        w.open().await;
        w.sh().session(Kind::Intake).unwrap().hold_quiet_reads(true);
        assert!(!w.settle().await.stats().finished);
        let marked = w.engine().mark_complete(vec![w.hash.clone()], true).await.unwrap();
        assert!(marked.failed.is_empty(), "{:?}", marked.failed);
        assert!(w.settle().await.stats().finished);
        assert_eq!(w.have().await, [false; 4]);
        w.sh().session(Kind::Intake).unwrap().hold_quiet_reads(false);
        w.have_in_time(&[has_b, false, false, false]).await;
        w.reopen().await;
        assert!(w.settle().await.stats().finished);
        w.close().await;
    }
}

fn told(w: &World, kind: EventKind) -> usize {
    w.engine().events().iter().filter(|e| e.kind == kind).count()
}

/// A tick with the check on completion in it, as the engine makes them.
async fn full_tick(w: &World) {
    w.tick().await;
    let _guard = w.sh().op_lock.lock().await;
    w.sh().run_placing().await;
}

/// Every file was downloaded and the last piece came now; the check on completion is on.
async fn just_downloaded() -> World {
    let w = World::new(PACK).await;
    let mut store = w.sh().store.lock();
    store.settings.adding.recheck_on_completion = true;
    let seed = store.find_mut(&w.hash).unwrap();
    (seed.finished_unix, seed.downloaded_total, seed.came_since_check) = (None, 54_000, true);
    drop(store);
    w
}

/// Issue #138: "Download complete", and with it the program, the notification and the e-mail, comes
/// after a good check, once. A check for another reason says nothing again.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn complete_is_said_after_the_check_on_completion() {
    let mut w = just_downloaded().await;
    full_tick(&w).await;
    let seed = w.seed();
    assert!(seed.finished_unix.is_some() && seed.check_due && !seed.came_since_check, "its check began");
    assert_eq!(told(&w, EventKind::DownloadDone), 0, "not before it is over");
    w.settle().await;
    full_tick(&w).await;
    assert!(!w.sh().check_first.lock().contains(&w.hash), "not begun a second time");
    assert_eq!((told(&w, EventKind::CheckDone), told(&w, EventKind::DownloadDone)), (2, 1));
    assert!(!w.seed().check_due && !w.seed().done_due);

    w.engine().recheck(&w.hash).await.unwrap();
    w.settle().await;
    w.reopen().await;
    full_tick(&w).await;
    assert_eq!(told(&w, EventKind::DownloadDone), 1);
    w.close().await;
}

/// With every seeding place taken the check is made all the same, or "Download complete" would wait for a place. After
/// it the torrent waits for one like any other.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_check_on_completion_needs_no_seeding_place() {
    let mut w = just_downloaded().await;
    w.sh().store.lock().settings.max_active_seeds = Some(0);
    full_tick(&w).await;
    assert_eq!((w.seed().check_due, w.seed().pause_reason), (true, None));
    w.settle().await;
    full_tick(&w).await;
    assert_eq!(told(&w, EventKind::DownloadDone), 1);
    w.tick().await;
    assert_eq!((w.seed().check_due, w.seed().pause_reason), (false, Some(PauseReason::Queue)));
    w.close().await;
}

/// The program stops in the middle of that check, or before it began: it is said after the next start,
/// once the files are read.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_check_on_completion_goes_on_after_a_restart() {
    for begun in [true, false] {
        let mut w = just_downloaded().await;
        if begun {
            full_tick(&w).await;
        } else {
            w.tick().await;
            w.sh().save().await.unwrap();
        }
        assert_eq!((w.seed().check_due, w.seed().came_since_check), (true, !begun));
        assert_eq!(told(&w, EventKind::DownloadDone), 0);
        w.close().await;
        w.open().await;
        assert!(w.seed().check_due && w.seed().done_due, "begun: {begun}");
        w.settle().await;
        if !begun {
            assert_eq!(told(&w, EventKind::DownloadDone), 0, "nothing was read yet");
            full_tick(&w).await;
            w.settle().await;
        }
        assert_eq!(told(&w, EventKind::DownloadDone), 1, "begun: {begun}");
        w.close().await;
    }
}

/// The check finds damage: nothing is said, and the download goes on. It is said when it is really whole.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_bad_check_on_completion_says_nothing() {
    let mut w = just_downloaded().await;
    let whole = w.data("b.bin").to_vec();
    let mut bad = whole.clone();
    bad[20_000] ^= 0xff;
    w.tick().await;
    fs::write(w.home().join("b.bin"), &bad).unwrap();
    full_tick(&w).await;
    assert!(!w.settle().await.stats().finished);
    let seed = w.seed();
    assert!(seed.finished_unix.is_none() && !seed.check_due && !seed.done_due);
    assert!(!seed.paused, "it downloads on");
    assert_eq!(told(&w, EventKind::DownloadDone), 0);

    // What it lacked is there again. By a peer it would be `came_since_check` and one more check.
    let on_disk = [w.home().join("b.bin"), w.home().join("b.bin.!qB")];
    w.close().await;
    fs::write(on_disk.iter().find(|p| p.is_file()).unwrap(), &whole).unwrap();
    w.open().await;
    w.engine().recheck(&w.hash).await.unwrap();
    assert!(w.settle().await.stats().finished);
    assert_eq!(told(&w, EventKind::DownloadDone), 1);
    w.close().await;
}

/// With a folder for finished downloads both have to be over, whichever comes last, and it is said once.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn complete_waits_for_the_check_and_the_move() {
    for move_first in [false, true] {
        let mut w = just_downloaded().await;
        let done = w.root().join("done");
        w.sh().store.lock().settings.move_completed_to = Some(done.clone());
        w.tick().await;
        if move_first {
            w.sh().run_pending_moves().await;
            assert_eq!(w.folder(), done.join("Pack"));
            assert_eq!(told(&w, EventKind::DownloadDone), 0, "its check is still to come");
        }
        full_tick(&w).await;
        w.settle().await;
        for _ in 0..3 {
            w.sh().run_pending_moves().await;
            w.settle().await;
        }
        assert_eq!(w.folder(), done.join("Pack"));
        assert_eq!(told(&w, EventKind::DownloadDone), 1, "move first: {move_first}");
        assert!(w.sh().pending_moves.lock().is_empty() && !w.seed().check_due && !w.seed().done_due);
        w.close().await;
    }
}
