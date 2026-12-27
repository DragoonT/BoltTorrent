//! BoltTorrent (issue #100): the length of the files a check left as they were (`stop_if_incomplete`). They
//! get it when the torrent goes on, once, and nobody who asks for its numbers waits for the drive.
#![allow(clippy::cast_possible_truncation)]

use std::{path::Path, sync::{Arc, atomic::Ordering}, time::Duration};

use super::{
    disk_queue::{Stuck, StuckFactory},
    robust::{session_with, wait_for},
};
use crate::{
    AddTorrent, AddTorrentOptions, CreateTorrentOptions, Session,
    storage::StorageFactoryExt,
    tests::test_util::create_new_file_with_random_content,
    torrent_state::{ManagedTorrentHandle, ManagedTorrentState},
};

const PIECE: u64 = 16384;

/// "a.bin" and "b.bin" of four pieces each in `dir`, cut to so many pieces after the torrent was made of them.
async fn two_files(session: &Arc<Session>, dir: &Path, there: [u64; 2], only_files: Option<Vec<usize>>, disk: &Arc<Stuck>) -> ManagedTorrentHandle {
    std::fs::create_dir_all(dir).unwrap();
    for name in ["a.bin", "b.bin"] {
        create_new_file_with_random_content(&dir.join(name), 4 * PIECE as usize);
    }
    let options = CreateTorrentOptions { piece_length: Some(PIECE as u32), ..Default::default() };
    let made = crate::create_torrent(dir, options, &crate::spawn_utils::BlockingSpawner::new(1)).await.unwrap();
    for (name, pieces) in ["a.bin", "b.bin"].iter().zip(there) {
        cut(&dir.join(name), pieces * PIECE);
    }
    let options = AddTorrentOptions {
        output_folder: Some(dir.to_str().unwrap().to_owned()),
        overwrite: true,
        only_files,
        stop_if_incomplete: true,
        storage_factory: Some(StuckFactory(disk.clone()).boxed()),
        ..Default::default()
    };
    let bytes = made.as_bytes().unwrap();
    let added = session.add_torrent(AddTorrent::from_bytes(bytes), Some(options)).await.unwrap();
    let handle = added.into_handle().unwrap();
    handle.wait_until_initialized().await.unwrap();
    handle
}

fn cut(path: &Path, length: u64) {
    std::fs::OpenOptions::new().write(true).open(path).unwrap().set_len(length).unwrap();
}

fn length(path: &Path) -> u64 {
    std::fs::metadata(path).unwrap().len()
}

fn is_paused(handle: &ManagedTorrentHandle) -> bool {
    handle.with_state(|s| matches!(s, ManagedTorrentState::Paused(_)))
}

/// The drive sleeps when the torrent goes on: its numbers are there all the same, and the files get their
/// length when the drive is awake.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_sleeping_drive_holds_up_no_numbers() {
    let dir = tempfile::tempdir().unwrap();
    let session = session_with(dir.path(), |_| {}).await;
    let (files, disk) = (dir.path().join("set"), Arc::new(Stuck::default()));
    let handle = two_files(&session, &files, [4, 2], None, &disk).await;
    wait_for("it stands", Duration::from_secs(10), || is_paused(&handle)).await;
    assert_eq!(length(&files.join("b.bin")), 2 * PIECE, "as the check found it");

    disk.sizes.store(true, Ordering::SeqCst);
    let resume = tokio::spawn({
        let (session, handle) = (session.clone(), handle.clone());
        async move { session.unpause(&handle).await }
    });
    wait_for("the drive is asked", Duration::from_secs(10), || disk.waiting() > 0).await;
    let asked = handle.clone();
    let stats = tokio::task::spawn_blocking(move || asked.stats());
    let stats = tokio::time::timeout(Duration::from_secs(3), stats).await;
    assert_eq!(disk.waiting(), 1, "it sleeps still");
    disk.let_go();
    assert_eq!(stats.expect("the numbers wait for the drive").unwrap().progress_bytes, 6 * PIECE);
    resume.await.unwrap().unwrap();
    wait_for("its length", Duration::from_secs(10), || length(&files.join("b.bin")) == 4 * PIECE).await;
    session.stop().await;
}

/// Issue #115: stopped and never started, its check leaves every file as it is: a longer one, a shorter one and one
/// that is ours. Started, they get their length, but not while it has to ask about the longer one.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_check_of_a_stopped_torrent_changes_no_file() {
    let dir = tempfile::tempdir().unwrap();
    let session = session_with(dir.path(), |_| {}).await;
    for asks in [false, true] {
        let files = dir.path().join(format!("asks {asks}"));
        std::fs::create_dir_all(&files).unwrap();
        let (a, b) = (files.join("a.bin"), files.join("b.bin"));
        for path in [&a, &b] {
            create_new_file_with_random_content(path, 4 * PIECE as usize);
        }
        let options = CreateTorrentOptions { piece_length: Some(PIECE as u32), ..Default::default() };
        let made = crate::create_torrent(&files, options, &crate::spawn_utils::BlockingSpawner::new(1)).await.unwrap();
        std::fs::write(&a, vec![7; 6 * PIECE as usize]).unwrap();
        cut(&b, PIECE);
        let options = AddTorrentOptions {
            output_folder: Some(files.to_str().unwrap().to_owned()),
            overwrite: true,
            paused: true,
            ask_about_other_files: asks,
            ..Default::default()
        };
        let added = session.add_torrent(AddTorrent::from_bytes(made.as_bytes().unwrap()), Some(options)).await.unwrap();
        let handle = added.into_handle().unwrap();
        wait_for("checked", Duration::from_secs(10), || is_paused(&handle)).await;
        assert_eq!((length(&a), length(&b)), (6 * PIECE, PIECE), "a check is a question");
        session.unpause(&handle).await.unwrap();
        if asks {
            tokio::time::sleep(Duration::from_millis(300)).await;
            assert!(is_paused(&handle) && handle.is_paused());
            assert_eq!(handle.other_files().unwrap().files, [0]);
            assert_eq!((length(&a), length(&b)), (6 * PIECE, PIECE));
            handle.write_over_other_files();
            session.unpause(&handle).await.unwrap();
        }
        wait_for("both have it", Duration::from_secs(10), || (length(&a), length(&b)) == (4 * PIECE, 4 * PIECE)).await;
    }
    session.stop().await;
}

/// Paused while the drive sleeps, it gets the length after the next resume.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_a_pause_cut_short_is_done_later() {
    let dir = tempfile::tempdir().unwrap();
    let session = session_with(dir.path(), |_| {}).await;
    let (files, disk) = (dir.path().join("set"), Arc::new(Stuck::default()));
    let handle = two_files(&session, &files, [2, 2], None, &disk).await;
    wait_for("it stands", Duration::from_secs(10), || is_paused(&handle)).await;
    disk.sizes.store(true, Ordering::SeqCst);
    session.unpause(&handle).await.unwrap();
    wait_for("the drive is asked", Duration::from_secs(10), || disk.waiting() > 0).await;
    session.pause(&handle).await.unwrap();
    disk.let_go();
    wait_for("nobody asks it", Duration::from_secs(10), || disk.waiting() == 0).await;
    tokio::time::sleep(Duration::from_millis(200)).await;
    let done = || ["a.bin", "b.bin"].iter().filter(|n| length(&files.join(n)) == 4 * PIECE).count();
    assert!(done() < 2, "the pause came first");
    session.unpause(&handle).await.unwrap();
    wait_for("both have it", Duration::from_secs(10), || done() == 2).await;
    session.stop().await;
}

/// It was complete when it came, more files were chosen, and another program cut one short while it was
/// paused. A resume does not fill that one with zeros: its pieces count as here, and peers would get them.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_later_resume_makes_no_file_longer() {
    let dir = tempfile::tempdir().unwrap();
    let session = session_with(dir.path(), |_| {}).await;
    let disk = Arc::new(Stuck::default());
    // Complete, or not and told to go on: what its check left undone is done by then.
    for (name, there, chosen) in [("complete", [4, 0], Some(vec![0])), ("not", [4, 2], None)] {
        let files = dir.path().join(name);
        let handle = two_files(&session, &files, there, chosen.clone(), &disk).await;
        if chosen.is_some() {
            session.update_only_files(&handle, &[0, 1].into()).await.unwrap();
        } else {
            wait_for("it stands", Duration::from_secs(10), || is_paused(&handle)).await;
            session.unpause(&handle).await.unwrap();
        }
        wait_for("its length", Duration::from_secs(10), || length(&files.join("b.bin")) == 4 * PIECE).await;
        tokio::time::sleep(Duration::from_millis(100)).await;
        session.pause(&handle).await.unwrap();
        cut(&files.join("a.bin"), PIECE);
        session.unpause(&handle).await.unwrap();
        tokio::time::sleep(Duration::from_millis(500)).await;
        assert_eq!(length(&files.join("a.bin")), PIECE, "{name}");
        session.delete(handle.id().into(), false).await.unwrap();
    }
    session.stop().await;
}
