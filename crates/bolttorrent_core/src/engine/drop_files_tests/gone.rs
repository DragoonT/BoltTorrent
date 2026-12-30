//! Chosen files that are gone from the disk already (issue #191): they are noted as deleted with the others.

use super::*;

/// Pieces: 0 a b | 1 b | 2 b c | 3 c d | 4 d | 5 d e | 6 e.
const FIVE: &[(&str, usize)] = &[("a", 5000), ("b", 40000), ("c", 9000), ("d", 40000), ("e", 9000)];

fn remove(w: &World, rels: &[&str]) {
    rels.iter().for_each(|rel| fs::remove_file(w.home().join(rel)).unwrap());
}

/// The files that stay are whole, the torrent is as finished as it was, and what is said of it is true: after a
/// restart too.
async fn stands(w: &mut World, have: &[bool], stay: &[&str], finished: Option<u64>) {
    for again in [false, true] {
        if again {
            // The time it was finished at is saved with the next change of the list.
            w.sh().edit_seed(&w.hash, |_| Ok(())).await.unwrap();
            w.reopen().await;
        }
        assert_eq!(w.have().await, have, "again: {again}");
        assert_eq!(w.true_pieces(), have, "again: {again}");
        assert!(w.settle().await.stats().finished, "nothing big is downloaded for it, again: {again}");
        assert_eq!(w.seed().finished_unix, finished, "again: {again}");
        for rel in stay {
            assert!(fs::read(w.home().join(rel)).unwrap() == w.data(rel), "{rel}");
        }
        w.no_record();
    }
}

/// The report: some of the files are not there any more. The one that is goes, the other is noted, and the pieces it
/// shared leave the map.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn those_that_are_gone_are_noted_with_the_others() {
    let mut w = World::new(FIVE).await;
    let finished = w.seed().finished_unix;
    assert!(finished.is_some());
    remove(&w, &["b"]);
    let (b, d) = (w.index("b"), w.index("d"));
    let asked = w.engine().file_deletion(&w.hash, vec![b, d]).await.unwrap();
    assert_eq!((asked.files.len(), asked.on_disk), (2, 1));
    let ends = w.layout.kept_ends(d).stored();
    assert_eq!(asked.kept_bytes, ends, "nothing can be kept of b");
    let done = w.delete(&["b", "d"]).await.unwrap();
    assert_eq!(done, DeletedFiles { deleted: 1, were_gone: 1, kept: Vec::new() });
    assert!(w.side("d").exists() && !w.side("b").exists());
    stands(&mut w, &[false, false, false, true, false, true, true], &["a", "c", "e"], finished).await;
    let rows = w.engine().files(&w.hash).unwrap();
    for i in [b, d] {
        assert!(rows[i].deleted && !rows[i].included && rows[i].have_bytes == 0, "{i}");
    }
    let told: Vec<String> = w.engine().events().into_iter().map(|e| e.text).collect();
    for text in ["Files deleted from the disk: 1", "Files deleted from the disk before, noted now: 1"] {
        assert!(told.iter().any(|t| t == text), "{told:?}");
    }
    w.close().await;
}

/// None of them is there: nothing is deleted or made, with the Recycle Bin chosen on a drive without one too.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn when_none_is_there_they_are_only_noted() {
    let mut w = World::new(FIVE).await;
    let finished = w.seed().finished_unix;
    w.sh().store.lock().settings.adding.remove_mode = RemoveMode::RecycleBin;
    adding::TEST_BINS.lock().push((w.home(), None));
    let error = w.refused(&["b"]).await;
    assert!(error.contains("without a Recycle Bin"), "{error}");
    remove(&w, &["b", "d"]);
    let asked = w.engine().file_deletion(&w.hash, vec![w.index("b"), w.index("d")]).await.unwrap();
    assert_eq!((asked.on_disk, asked.freed_bytes, asked.kept_bytes, asked.to_bin), (0, 0, 0, false));
    let done = w.delete(&["b", "d"]).await.unwrap();
    assert_eq!(done, DeletedFiles { deleted: 0, were_gone: 2, kept: Vec::new() });
    assert_eq!(tree(&w.home()), ["a", "c", "e"]);
    adding::TEST_BINS.lock().retain(|(root, _)| *root != w.home());
    stands(&mut w, &[false, false, false, false, false, false, true], &["a", "c", "e"], finished).await;
    // Ticked again they are downloads as any other.
    w.engine().set_only_files(&w.hash, vec![0, 1, 2, 3, 4]).await.unwrap();
    assert!(!w.settle().await.stats().finished);
    assert!(w.seed().deleted_files.is_empty());
    w.close().await;
}

/// The question said that none of them is there, or only some, and one came back while it stood open: nothing is
/// deleted, and the next question tells of it.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn one_that_came_back_under_the_question_stays() {
    let mut w = World::new(FIVE).await;
    let (b, d) = (w.index("b"), w.index("d"));
    for (gone, back) in [(&["b", "d"][..], "d"), (&["b"], "b")] {
        remove(&w, gone);
        let told = w.engine().file_deletion(&w.hash, vec![b, d]).await.unwrap();
        assert_eq!(told.not_there.len(), gone.len());
        fs::write(w.home().join(back), w.data(back)).unwrap();
        let error = w.engine().delete_files_told(&w.hash, told).await.unwrap_err();
        assert!(format!("{error:#}").contains("changed meanwhile"), "{error:#}");
        for rel in ["b", "d"] {
            assert_eq!(w.home().join(rel).exists(), rel == back || !gone.contains(&rel), "{rel}");
            fs::write(w.home().join(rel), w.data(rel)).unwrap();
        }
        assert!(w.seed().deleted_files.is_empty());
        w.no_record();
    }
    remove(&w, &["b"]);
    let told = w.engine().file_deletion(&w.hash, vec![b, d]).await.unwrap();
    let done = w.engine().delete_files_told(&w.hash, told).await.unwrap();
    assert_eq!((done.deleted, done.were_gone), (1, 1));
    w.close().await;
}

/// One that goes and one that is gone in one piece with a file that stays: nothing is kept of the first for a piece
/// nobody has.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_piece_with_a_file_that_is_gone_needs_nothing_kept() {
    let mut w = World::new(&[("x", 100), ("y", 200), ("z", 50000)]).await;
    let finished = w.seed().finished_unix;
    remove(&w, &["y"]);
    let done = w.delete(&["x", "y"]).await.unwrap();
    assert_eq!((done.deleted, done.were_gone), (1, 1));
    assert_eq!(tree(&w.home()), ["z"]);
    stands(&mut w, &[false, true, true, true], &["z"], finished).await;
    w.close().await;
}

/// The drive or the folder is away: nothing in it is taken for gone.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_is_away_is_not_gone() {
    let mut w = World::new(FIVE).await;
    let (away, home) = (w.root().join("away"), w.home());
    // Its session is closed: Windows renames no folder with an open file in it.
    w.reopen().await;
    let ask = async |w: &World| {
        let files = vec![w.index("b"), w.index("d")];
        let asked = w.engine().file_deletion(&w.hash, files.clone()).await.unwrap_err();
        let done = w.engine().delete_files(&w.hash, files, false).await.unwrap_err();
        for error in [asked, done] {
            assert!(format!("{error:#}").contains("Is its drive connected?"), "{error:#}");
        }
        assert!(w.seed().deleted_files.is_empty());
        w.no_record();
    };
    fs::rename(&home, &away).unwrap();
    ask(&w).await;
    // What it was mounted on is there, empty.
    fs::create_dir(&home).unwrap();
    let drive = w.root().join("dl");
    w.sh().edit_seed(&w.hash, |s| {
        s.drive = Some(drive.clone().into());
        Ok(())
    })
    .await
    .unwrap();
    disk::MOUNTS.lock().push((drive.clone(), false));
    ask(&w).await;
    disk::MOUNTS.lock().retain(|(d, _)| *d != drive);
    fs::remove_dir(&home).unwrap();
    fs::rename(&away, &home).unwrap();
    w.close().await;
}

/// The power goes at each step: the next start finishes it, and the pieces it says it has are there.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_power_cut_with_one_that_is_gone() {
    for step in [At::SidesWritten, At::BeforeDelete, At::AfterDelete, At::PiecesSaved, At::ListSaved] {
        let mut w = World::new(FIVE).await;
        remove(&w, &["b"]);
        w.copy_at(step, |_| ());
        w.delete(&["b", "d"]).await.unwrap();
        w.power_cut().await;
        w.open().await;
        w.settle().await;
        // The time it was finished at may not have been on the disk yet.
        let finished = w.seed().finished_unix;
        assert!(finished.is_some(), "{step:?}");
        let went = !matches!(step, At::SidesWritten | At::BeforeDelete);
        assert_eq!(w.home().join("d").exists(), !went, "{step:?}");
        assert!(w.seed().deleted_files.contains_key(&1), "{step:?}");
        assert_eq!(w.seed().deleted_files.contains_key(&3), went, "{step:?}");
        stands(&mut w, &[false, false, false, true, !went, true, true], &["a", "c", "e"], finished).await;
        w.close().await;
    }
}

/// While it is paused its session has not looked at the files yet, and the saved map still names the piece of a lost
/// one: the next deletion does not take that for damage, and the file that stays is as whole as it was.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_paused_one_can_be_asked_again() {
    let mut w = World::new(&[("x", 100), ("y", 200), ("z", 50000)]).await;
    let finished = w.seed().finished_unix;
    w.engine().set_paused(&w.hash, true).await.unwrap();
    remove(&w, &["y"]);
    let ask = async |rel: &str| w.engine().delete_files(&w.hash, vec![w.index(rel)], false).await;
    assert_eq!(ask("y").await.unwrap().were_gone, 1);
    assert_eq!(ask("x").await.unwrap().deleted, 1);
    assert_eq!(tree(&w.home()), ["z"]);
    assert_eq!(w.seed().finished_unix, finished);
    w.engine().set_paused(&w.hash, false).await.unwrap();
    stands(&mut w, &[false, true, true, true], &["z"], finished).await;
    w.close().await;
}
