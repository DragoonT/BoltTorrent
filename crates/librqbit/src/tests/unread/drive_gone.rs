//! BoltTorrent (issue #190): a drive that goes away, or a run that ends without its last save, costs nothing of
//! what is on the disk: it is read before anybody is asked for it.

use super::*;

/// The torrent with a free check slot, paused: its check is the usual one.
async fn added(place: &Place, r: &Release) -> (Arc<Session>, ManagedTorrentHandle, Arc<Disk>) {
    let (session, slot) = place.session().await;
    drop(slot);
    let (handle, disk) = place.add(&session, r).await;
    (session, handle, disk)
}

async fn stops_with_an_error(handle: &ManagedTorrentHandle) {
    let is_error = || matches!(handle.stats().state, TorrentStatsState::Error);
    wait_for("it stops with an error", SOON, is_error).await;
    assert!(handle.stats().error.unwrap().contains("the drive is gone"));
}

/// The drive goes when `reads` reads were made.
async fn check_without_the_drive(session: &Arc<Session>, handle: &ManagedTorrentHandle, disk: &Disk, reads: u32) {
    disk.hold_after.store(reads, Ordering::SeqCst);
    session.unpause(handle).await.unwrap();
    wait_for("the check reads", SOON, || disk.reads.load(Ordering::SeqCst) > reads).await;
    disk.gone.store(true, Ordering::SeqCst);
    disk.hold_after.store(0, Ordering::SeqCst);
}

/// Unplugged during a full check: what could not be read any more is not missing.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_full_check_the_drive_leaves_finds_nothing_missing() {
    let r = release().await;
    let place = Place::new();
    NAMES.iter().for_each(|name| place.put(&r, name, None));
    let (session, handle, disk) = added(&place, &r).await;
    check_without_the_drive(&session, &handle, &disk, 3).await;
    stops_with_an_error(&handle).await;
    session.stop().await;
    assert!(!place.has_saved("bitv") && !place.has_saved("part"));

    // Plugged in again, after a restart.
    let (session, handle, disk) = added(&place, &r).await;
    session.unpause(&handle).await.unwrap();
    wait_for("it is finished", SOON, || handle.stats().finished).await;
    assert!(disk.written.lock().is_empty());
    session.stop().await;
}

/// Unplugged during the sample at a start: the saved progress is right, and stays.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_sample_the_drive_leaves_keeps_the_saved_progress() {
    let r = release().await;
    let place = Place::new();
    NAMES.iter().for_each(|name| place.put(&r, name, None));
    let (session, handle, _) = added(&place, &r).await;
    session.unpause(&handle).await.unwrap();
    wait_for("it is finished", SOON, || handle.stats().finished).await;
    session.stop().await;
    let saved = place.saved().join(format!("{:?}.bitv", handle.info_hash()));
    assert_eq!(std::fs::read(&saved).unwrap(), [0xff, 0xf8]);

    let (session, handle, disk) = added(&place, &r).await;
    check_without_the_drive(&session, &handle, &disk, 1).await;
    stops_with_an_error(&handle).await;
    session.stop().await;
    assert_eq!(std::fs::read(&saved).unwrap(), [0xff, 0xf8]);
}

/// Unplugged during the check of the rest: the same.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_check_of_the_rest_the_drive_leaves_finds_nothing_missing() {
    let r = release().await;
    let place = Place::new();
    place.put(&r, "a.bin", None);
    let (session, handle, disk, slot) = place.open(&r).await;
    is_live(&handle).await;
    disk.reads.store(0, Ordering::SeqCst);
    disk.hold_after.store(1, Ordering::SeqCst);
    assert!(handle.check_rest());
    drop(slot);
    wait_for("the check reads", SOON, || disk.reads.load(Ordering::SeqCst) > 1).await;
    // Its name is still there for a moment.
    disk.gone_for_reads.store(true, Ordering::SeqCst);
    disk.hold_after.store(0, Ordering::SeqCst);
    tokio::time::sleep(Duration::from_millis(200)).await;
    disk.gone.store(true, Ordering::SeqCst);
    stops_with_an_error(&handle).await;
    assert!(disk.written.lock().is_empty());
    session.stop().await;
    let saved = std::fs::read(place.saved().join(format!("{:?}.part", handle.info_hash()))).unwrap();
    // Pieces 0 to 3 of a.bin, the rest of the file lies in one with b.bin, which is not there.
    assert_eq!(saved[10] & 0xF0, 0, "none of them is called missing");
}

/// A download of five pieces or more that ended without its last save: cut off, or with its drive pulled out.
/// The place as the next start finds it, and the pieces.
async fn cut_off(r: &Release, unplugged: bool) -> (Place, BTreeSet<usize>) {
    let place = Place::new();
    let (session, handle, disk) = added(&place, r).await;
    disk.flush_fails.store(unplugged, Ordering::SeqCst);
    session.unpause(&handle).await.unwrap();
    is_live(&handle).await;
    let mut seed = peer(&session, &handle).await;
    seed.offer_all(PIECES).await;
    feed(&mut seed, r, 5).await;
    wait_for("five are here", SOON, || handle.stats().progress_bytes >= 4 * P + 4).await;
    drop(seed);
    if unplugged {
        session.pause(&handle).await.unwrap();
    }
    let noted = || {
        let mark = std::fs::read_dir(place.saved()).unwrap().flatten();
        let mark = mark.map(|f| f.path()).find(|p| p.extension().is_some_and(|e| e == "behind"));
        mark.is_some_and(|m| !unplugged || std::fs::read(m).unwrap().iter().any(|b| *b != 0))
    };
    wait_for("it is marked", SOON, noted).await;
    let have = handle.have_pieces().unwrap().0;
    let got = (0..PIECES).filter(|p| have[p / 8] & (0x80 >> (p % 8)) != 0).collect();
    let found = place.after_a_crash();
    session.stop().await;
    (found, got)
}

/// The saved pieces are behind the files (issue #190): what is there is read, and nobody is asked for it.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_was_written_after_the_last_save_is_read_first() {
    let r = release().await;
    // The drive knows what nobody wrote to; or it does not, and the last run has noted what it had.
    for unplugged in [false, true] {
        let (place, got) = cut_off(&r, unplugged).await;
        assert!(got.len() >= 5);
        assert!(place.has_saved("bitv") && place.has_saved("behind"));
        let (session, slot) = place.session().await;
        let (handle, disk) = place.add(&session, &r).await;
        if !unplugged {
            *disk.holes.lock() = Some((0..PIECES).filter(|p| !got.contains(p)).collect());
        }
        start(&session, &handle).await;
        is_live(&handle).await;
        assert!(disk.read.lock().is_empty());
        let lacking = PIECES - got.len();
        let mut seed = peer(&session, &handle).await;
        seed.offer_all(PIECES).await;
        let asked = feed(&mut seed, &r, lacking).await;
        assert!(asked.is_disjoint(&got), "{asked:?} {got:?}");
        is_quiet(&mut seed).await;
        wait_for("it is saved as not read", SOON, || place.has_saved("part") && !place.has_saved("bitv")).await;

        disk.read.lock().clear();
        assert!(handle.check_rest());
        drop(slot);
        wait_for("it is finished", SOON, || handle.stats().finished).await;
        assert!(disk.read.lock().is_superset(&got));
        assert!(disk.written.lock().is_disjoint(&got));
        place.assert_whole(&r);
        session.stop().await;
        assert!(place.has_saved("bitv") && !place.has_saved("part") && !place.has_saved("behind"));
    }
}

/// An end as it should be leaves no mark, and the next start asks and reads nothing more than ever.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_clean_start_reads_nothing_more() {
    let r = release().await;
    let place = Place::new();
    let (session, handle, _) = added(&place, &r).await;
    session.unpause(&handle).await.unwrap();
    is_live(&handle).await;
    let mut seed = peer(&session, &handle).await;
    seed.offer_all(PIECES).await;
    feed(&mut seed, &r, 5).await;
    wait_for("some are here", SOON, || handle.stats().progress_bytes >= 4 * P + 4).await;
    session.pause(&handle).await.unwrap();
    let is_marked = || place.has_saved("behind");
    wait_for("a pause saves all", SOON, || !is_marked()).await;
    session.unpause(&handle).await.unwrap();
    drop(seed);
    session.stop().await;
    assert!(!is_marked());

    let (session, handle, disk, _slot) = place.open(&r).await;
    is_live(&handle).await;
    assert!(handle.stats().rest.unwrap().sample, "only what was saved is to be sampled");
    assert!(disk.read.lock().is_empty());
    assert_eq!(disk.asked_for_holes.load(Ordering::SeqCst), 0);
    session.stop().await;
}
