//! See `disk_jobs.rs`.

use super::*;
use crate::{
    disk::{SLOW_DRIVES, SlowDrive},
    engine::{
        check_queue::tests::{listed_real, noise, put_file, session_with_slots, stop, tick},
        drop_files::tests::World,
    },
};
use std::fs;

const FILES: &[(&str, usize)] = &[("a.bin", 300_000), ("b.bin", 300_000)];

fn told(engine: &Engine) -> Vec<(JobKind, JobState)> {
    engine.disk_jobs().iter().map(|j| (j.kind, j.state)).collect()
}

/// The only job there is. Whatever is counted without the list is what the list has.
fn only(engine: &Engine) -> DiskJob {
    let mut jobs = engine.disk_jobs();
    assert_eq!(jobs.len(), 1, "{jobs:#?}");
    assert_eq!(engine.disk_job_counts(), JobCounts::of(jobs.iter().map(|j| j.state)));
    jobs.remove(0)
}

fn nothing(engine: &Engine) {
    assert_eq!(engine.disk_jobs(), []);
    assert_eq!(engine.disk_job_counts(), JobCounts::default());
}

fn slow(w: &World, takes: Duration) {
    let mut drives = SLOW_DRIVES.lock();
    drives.retain(|d| d.under != w.root());
    drives.push(SlowDrive { under: w.root().to_owned(), portion: 20_000, takes });
}

async fn reserving() -> (World, DiskJob) {
    let mut w = World::listed(FILES, Default::default()).await;
    w.engine().set_disk_options(true, None, false, false).await.unwrap();
    slow(&w, Duration::from_millis(100));
    w.open().await;
    for _ in 0..600 {
        w.tick().await;
        let job = w.engine().disk_jobs().into_iter().find(|j| j.kind == JobKind::Reserving && j.done > 0);
        if let Some(job) = job {
            return (w, job);
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("{:?}", w.engine().disk_jobs());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn room_that_is_taken_is_told_with_its_file() {
    let (w, first) = reserving().await;
    assert_eq!((first.state, first.total, first.unit), (JobState::Running, 600_000, JobUnit::Bytes));
    assert_eq!((first.name.as_deref(), first.listed), (Some("Pack"), true));
    assert_eq!((first.folder.as_deref(), first.file.as_deref()), (Some(&*w.home()), Some(Path::new("a.bin"))));
    assert!(!first.at_once && first.moved > first.since, "{first:?}");
    tokio::time::sleep(Duration::from_millis(300)).await;
    let then = only(w.engine());
    assert_eq!((&then.id, then.since), (&first.id, first.since));
    assert!(then.done > first.done && then.moved > first.moved);

    // Removed in the middle of it: its files go, and then nothing is left.
    let gone = w.engine().remove(&w.hash, true);
    gone.await.unwrap();
    nothing(w.engine());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn room_is_no_job_once_it_is_paused_or_taken() {
    let (w, _) = reserving().await;
    w.engine().pause_one(&w.hash, true).await.unwrap();
    w.settle().await;
    nothing(w.engine());
    slow(&w, Duration::ZERO);
    w.engine().pause_one(&w.hash, false).await.unwrap();
    while !w.home().join("b.bin").metadata().is_ok_and(|m| m.len() == 300_000) {
        w.tick().await;
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    w.settle().await;
    for _ in 0..200 {
        if w.engine().disk_jobs().is_empty() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    nothing(w.engine());
}

/// The only thread that may wait for the disk is taken: a move begins and goes no further.
fn with_the_disk_held<F: Future<Output = ()>>(then: impl FnOnce(tokio::sync::oneshot::Sender<()>, World) -> F) {
    let rt = tokio::runtime::Builder::new_current_thread().max_blocking_threads(1).enable_all().build().unwrap();
    rt.block_on(async {
        let w = World::listed(FILES, Default::default()).await;
        w.put_all();
        let (release, wait) = tokio::sync::oneshot::channel();
        drop(tokio::task::spawn_blocking(move || wait.blocking_recv()));
        then(release, w).await;
    });
}

#[test]
fn a_move_is_told_from_where_and_where_to() {
    with_the_disk_held(|release, w| async move {
        let to = w.root().join("out");
        let moved = w.engine().move_storage(&w.hash, to.clone());
        while w.sh().moving.lock().is_empty() {
            tokio::task::yield_now().await;
        }
        let job = only(w.engine());
        assert_eq!((job.kind, job.state), (JobKind::Moving, JobState::Running));
        assert_eq!((job.folder, job.to), (Some(w.home()), Some(to.join("Pack"))));
        assert!(job.since.is_some() && job.moved.is_none() && job.total == 0);
        let share = w.sh().move_shares.lock()[&w.hash].clone();
        share.file(Path::new("b.bin"));
        share.set(300_000, 600_000);
        let then = only(w.engine());
        assert_eq!((then.done, then.total, then.file), (300_000, 600_000, Some("b.bin".into())));
        assert!(then.moved.is_some() && then.id == job.id && then.since == job.since);

        // It fails: another file came to its place meanwhile.
        fs::create_dir_all(to.join("Pack")).unwrap();
        fs::write(to.join("Pack").join("b.bin"), b"mine").unwrap();
        release.send(()).unwrap();
        moved.await.unwrap_err();
        nothing(w.engine());
        w.engine().move_storage(&w.hash, w.root().join("other")).await.unwrap();
        nothing(w.engine());
    });
}

/// Removed downloads: the files of one after another go, by the names the list had. A drive that keeps a
/// file ends the job as well.
#[tokio::test]
async fn files_of_removed_downloads_have_their_line_and_names() {
    let dir = tempfile::tempdir().unwrap();
    let engine = offline(dir.path());
    let sh = &engine.shared;
    let mut hashes = Vec::new();
    for (i, name) in ["one", "two", "three"].into_iter().enumerate() {
        let files = [("x.bin", noise(i as u64 + 40, 9000)), ("y.bin", noise(i as u64 + 50, 9000))];
        let seed = listed_real(&engine, dir.path(), name, &files, i as u32).await;
        put_file(&engine, &seed, "x.bin", &files[0].1);
        put_file(&engine, &seed, "y.bin", &files[1].1);
        hashes.push(seed.info_hash);
    }
    sh.store.lock().find_mut(&hashes[1]).unwrap().display_name = Some("Mine".into());
    let (_, deletions) = sh.take_off(hashes.clone(), true, false).await.unwrap();
    let order: Vec<String> = deletions.iter().map(|d| d.seed.info_hash.clone()).collect();
    let jobs = engine.disk_jobs();
    let ids: Vec<String> = jobs.iter().map(|j| j.id.clone()).collect();
    assert_eq!(ids, order.iter().map(|h| format!("delete-{h}")).collect::<Vec<_>>());
    let states: Vec<JobState> = jobs.iter().map(|j| j.state).collect();
    assert_eq!(states, [1, 2, 3].map(|place| JobState::Queued { place }));
    assert!(jobs.iter().any(|j| j.name.as_deref() == Some("Mine")) && jobs.iter().all(|j| !j.listed));

    // The first begins, and has done one of its two files.
    let pace = sh.deleting.lock()[&order[0]].pace.clone();
    pace.begin();
    pace.set(1, 2);
    let jobs = engine.disk_jobs();
    assert_eq!((&jobs[0].id, jobs[0].state), (&ids[0], JobState::Running));
    assert_eq!((jobs[0].unit, jobs[0].done, jobs[0].total), (JobUnit::Files, 1, 2));
    assert_eq!(jobs[1].state, JobState::Queued { place: 1 });

    // In the way of the second one's file stands a folder, which no deletion of a file takes.
    let seed = &deletions[1].seed;
    let x = seed.folder.join("x.bin");
    let x = if x.exists() { x } else { seed.folder.join("x.bin.!qB") };
    fs::remove_file(&x).unwrap();
    fs::create_dir_all(x.join("sub")).unwrap();
    for (i, deletion) in deletions.into_iter().enumerate() {
        assert_eq!(sh.delete_content(Some(deletion)).await.is_err(), i == 1);
        assert_eq!(engine.disk_jobs().len(), 2 - i);
    }
    nothing(&engine);
}

#[test]
fn a_deletion_tells_of_each_file_before_it_goes() {
    let dir = tempfile::tempdir().unwrap();
    let paths: Vec<PathBuf> = (0..3).map(|i| dir.path().join(format!("{i}"))).collect();
    for path in &paths {
        fs::write(path, b"x").unwrap();
    }
    let pace = Pace::default();
    let kept = pace.delete(&paths, crate::adding::RemoveMode::Delete, false);
    let at = pace.at();
    assert!(kept.is_empty() && paths.iter().all(|p| !p.exists()));
    assert_eq!((at.done, at.total, at.file.as_ref()), (3, 3, paths.last()));
    assert!(at.at_once && at.moved.is_some(), "one file is one call of the system");
}

/// The line of checks: chosen files first, then what was asked for, then the smallest. A place moves up,
/// and a check that begins keeps its id.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_line_of_checks_has_its_places() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let engine = offline(root);
    let sh = &engine.shared;
    let session = session_with_slots(root, "session-intake", 0).await;
    let sessions = Sessions { air: None, intake: Some(session.clone()) };
    sh.view.lock().sessions = sessions.clone();
    {
        let mut store = sh.store.lock();
        store.settings.behaviour.max_checking = 1;
        store.settings.max_active_downloads = 10;
    }
    let mut seeds = Vec::new();
    for (i, (name, size)) in [("large", 90_000), ("small", 20_000), ("middle", 50_000), ("asked", 99_000)].into_iter().enumerate() {
        let data = noise(i as u64 + 60, size);
        let seed = listed_real(&engine, root, name, &[("x.bin", data.clone())], i as u32).await;
        put_file(&engine, &seed, "x.bin", &data);
        let _guard = sh.op_lock.lock().await;
        sh.attach(&session, &seed, Vec::new(), false).await;
        seeds.push(seed);
    }
    sh.check_first.lock().insert(seeds[3].info_hash.clone());
    let names = |engine: &Engine| -> Vec<(String, JobState)> {
        engine.disk_jobs().into_iter().map(|j| (j.name.unwrap(), j.state)).collect()
    };
    let line = |names: &[&str]| -> Vec<(String, JobState)> {
        names.iter().enumerate().map(|(i, n)| ((*n).to_owned(), place(i))).collect()
    };
    assert_eq!(names(&engine), line(&["asked", "small", "middle", "large"]));
    let ids: Vec<String> = engine.disk_jobs().into_iter().map(|j| j.id).collect();
    // Nobody changes anything: the same list, however often it is asked for.
    for _ in 0..5 {
        assert_eq!(engine.disk_jobs().into_iter().map(|j| j.id).collect::<Vec<_>>(), ids);
    }

    tick(&engine, &sessions).await;
    // It has its place and waits for the session's, which has none here: still the next one.
    assert_eq!(names(&engine), line(&["asked", "small", "middle", "large"]));
    let hash = seeds[2].info_hash.clone();
    drop(engine.start_file_check(&hash, vec![0], false).await);
    let jobs = engine.disk_jobs();
    let chosen = jobs.iter().find(|j| j.kind == JobKind::CheckingFiles).unwrap();
    assert_eq!((chosen.state, chosen.files), (JobState::Queued { place: 2 }, Some(1)));
    assert!(chosen.since.is_some());
    assert!(engine.stop_file_check(&hash));
    while sh.file_checks.is_on(&hash) {
        tokio::time::sleep(Duration::from_millis(5)).await;
    }

    engine.remove(&seeds[1].info_hash, false).await.unwrap();
    assert_eq!(names(&engine), line(&["asked", "middle", "large"]));
    engine.pause_one(&hash, true).await.unwrap();
    assert_eq!(names(&engine), line(&["asked", "large"]), "a paused one has no turn");
    sh.shutdown.cancel();
    assert_eq!(engine.disk_jobs(), [], "nothing waits in a program that ends");
    stop(&sessions).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_check_that_reads_says_where_it_is() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let engine = offline(root);
    let sh = &engine.shared;
    let session = session_with_slots(root, "session-intake", 1).await;
    let sessions = Sessions { air: None, intake: Some(session.clone()) };
    sh.view.lock().sessions = sessions.clone();
    let data = noise(77, 60_000_000);
    let seed = listed_real(&engine, root, "Big", &[("x.bin", data.clone())], 0).await;
    put_file(&engine, &seed, "x.bin", &data);
    {
        let _guard = sh.op_lock.lock().await;
        sh.attach(&session, &seed, Vec::new(), false).await;
    }
    let id = only(&engine).id;
    tick(&engine, &sessions).await;
    let mut seen = Vec::new();
    let end = Instant::now() + Duration::from_secs(60);
    loop {
        match engine.disk_jobs().pop() {
            Some(job) if job.state == JobState::Running && job.done > 0 => seen.push(job),
            None => break,
            _ => {}
        }
        assert!(Instant::now() < end, "{:?}", engine.disk_jobs());
        tokio::time::sleep(Duration::from_micros(200)).await;
    }
    let (first, last) = (seen.first().unwrap(), seen.last().unwrap());
    assert_eq!((&first.id, first.total, &first.file), (&id, 60_000_000, &Some("x.bin".into())));
    assert!(first.done < last.done && first.since == last.since && last.moved >= first.moved);
    nothing(&engine);
    stop(&sessions).await;
}

#[tokio::test]
async fn a_folder_pointed_at_by_hand_is_a_check_of_its_own() {
    let w = World::listed(FILES, Default::default()).await;
    let (sh, found) = (w.sh(), w.root().join("found"));
    let bytes = Bytes::from(fs::read(w.root().join("Pack.torrent")).unwrap());
    let check = librqbit::ReadOnlyCheck::new(bytes, librqbit::NameRules::Utf8, |_, _| None).unwrap();
    // As `use_folder` holds it.
    sh.moving.lock().insert(w.hash.clone(), found.clone());
    sh.verifying.lock().insert(w.hash.clone(), Arc::new(relocate::Verifying { check, files: Vec::new() }));
    let job = only(w.engine());
    assert_eq!((job.kind, job.state, job.folder), (JobKind::CheckingFolder, JobState::Running, Some(found)));
    sh.verifying.lock().remove(&w.hash);
    nothing(w.engine());
    sh.moving.lock().clear();
}

/// Finished downloads go to their folder one after another; one that cannot is tried again by itself.
#[tokio::test]
async fn moves_wait_in_their_line_and_say_when_they_are_tried_again() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let engine = offline(root);
    let sh = &engine.shared;
    let mut hashes = Vec::new();
    for (i, name) in ["one", "two"].into_iter().enumerate() {
        let data = noise(i as u64 + 80, 9000);
        let seed = listed_real(&engine, root, name, &[("x.bin", data.clone())], i as u32).await;
        put_file(&engine, &seed, "x.bin", &data);
        let mut store = sh.store.lock();
        let s = store.find_mut(&seed.info_hash).unwrap();
        (s.finished_unix, s.move_due) = (Some(2), true);
        store.settings.move_completed_to = Some(root.join("done"));
        drop(store);
        sh.pending_moves.lock().push_back(PendingMove {
            hash: seed.info_hash.clone(),
            from: seed.folder.clone(),
            finished_unix: 2,
            done_event: true,
        });
        sh.waits_to_move(&seed.info_hash);
        hashes.push(seed.info_hash);
    }
    let jobs = engine.disk_jobs();
    let ids: Vec<&str> = jobs.iter().map(|j| &*j.id).collect();
    assert_eq!(ids, [format!("move-{}", hashes[0]), format!("move-{}", hashes[1])]);
    assert_eq!([jobs[0].state, jobs[1].state], [place(0), place(1)]);
    assert!(jobs.iter().all(|j| j.since.is_some() && j.to.as_ref().unwrap().starts_with(root.join("done"))));

    // The first one's place is taken.
    let to = jobs[0].to.clone().unwrap();
    fs::create_dir_all(&to).unwrap();
    fs::write(to.join("x.bin"), b"mine").unwrap();
    sh.run_pending_moves().await;
    let job = only(&engine);
    assert_eq!(job.id, format!("move-{}", hashes[0]));
    let JobState::Waiting(WaitsFor::NextTry(Some(at))) = job.state else { panic!("{job:?}") };
    assert!(at > Instant::now() && !job.state.needs_user());
    engine.remove(&hashes[0], false).await.unwrap();
    nothing(&engine);
}

/// What waits for the user or a drive, and goes when that is settled.
#[tokio::test]
async fn what_was_cut_off_says_what_it_waits_for() {
    let w = World::listed(FILES, Default::default()).await;
    let sh = w.sh();
    let held = |error: anyhow::Error| {
        sh.moving.lock().insert(w.hash.clone(), w.home());
        sh.hold_move(&w.hash, error);
        only(w.engine())
    };
    let job = held(moves::journal::DriveAway::new("E: is not connected".into()).into());
    assert_eq!((job.kind, job.state), (JobKind::Moving, JobState::Waiting(WaitsFor::Drive)));
    assert!(job.note.as_ref().is_some_and(|n| n.contains("interrupted")), "{:?}", job.note);
    let job = held(anyhow!("File changed"));
    assert_eq!(job.state, JobState::Waiting(WaitsFor::User));
    assert_eq!(w.engine().disk_job_counts(), JobCounts { waiting: 1, needs_user: 1, ..Default::default() });
    // How the user settles one is in `moves/recovery_tests.rs`.
    sh.held_moves.lock().clear();
    sh.moving.lock().clear();
    sh.seed_errors.lock().clear();
    nothing(w.engine());

    sh.drops.lock().insert(w.hash.clone(), drop_files::DropState::Left);
    assert_eq!(told(w.engine()), [(JobKind::DeletingFiles, JobState::Waiting(WaitsFor::Drive))]);
    sh.drops.lock().clear();
    sh.left_names.lock().insert(w.hash.clone());
    assert_eq!(told(w.engine()), [(JobKind::Renaming, JobState::Waiting(WaitsFor::NextTry(None)))]);
    sh.left_names.lock().clear();
    nothing(w.engine());
}

/// After a power cut the moves are taken back one after another.
#[tokio::test]
async fn moves_taken_back_have_a_line() {
    let w = World::listed(FILES, Default::default()).await;
    let sh = w.sh();
    let paces: Vec<Arc<Pace>> = (0..2).map(|_| Arc::default()).collect();
    for (hash, pace) in [w.hash.clone(), "f".repeat(40)].into_iter().zip(&paces) {
        pace.goes(Path::new("new"), Path::new("old"));
        pace.recovers();
        sh.moving.lock().insert(hash.clone(), "new".into());
        sh.move_shares.lock().insert(hash, pace.clone());
    }
    assert_eq!(told(w.engine()), [(JobKind::MovingBack, place(0)), (JobKind::MovingBack, place(1))]);
    paces[0].begin();
    paces[0].set(1, 9);
    let jobs = w.engine().disk_jobs();
    assert_eq!((jobs[0].state, jobs[0].to.as_deref()), (JobState::Running, Some(Path::new("old"))));
    assert_eq!(jobs[1].state, place(0));
    sh.move_shares.lock().clear();
    sh.moving.lock().clear();
    nothing(w.engine());
}

/// Work that nothing else tells of is there for as long as it is held, however it ends.
#[tokio::test]
async fn work_goes_with_whoever_did_it() {
    let w = World::listed(FILES, Default::default()).await;
    let sh = w.sh();
    let kinds = [
        (What::MoveFiles, JobKind::Moving),
        (What::DeleteFiles, JobKind::DeletingFiles),
        (What::DeleteLink, JobKind::Deleting),
        (What::Rename, JobKind::Renaming),
        (What::MoveParts, JobKind::MovingParts),
    ];
    for (what, kind) in kinds {
        let working = sh.works.begin(what, &w.hash, None, Some(3));
        let job = only(w.engine());
        assert_eq!((job.kind, job.state, job.files), (kind, JobState::Running, Some(3)));
        drop(working);
        nothing(w.engine());
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_torrent_being_made_is_a_job() {
    let dir = tempfile::tempdir().unwrap();
    let engine = offline(dir.path());
    let (path, output) = (dir.path().join("big.bin"), dir.path().join("big.torrent"));
    fs::write(&path, noise(5, 120_000_000)).unwrap();
    for cancelled in [false, true] {
        let req = CreateRequest { path: path.clone(), output: output.clone(), ..Default::default() };
        let of = engine.clone();
        let made = tokio::spawn(async move { of.create_torrent(req).await });
        let mut seen = None;
        while !made.is_finished() {
            if let Some(job) = engine.disk_jobs().pop().filter(|j| j.done > 0) {
                seen = Some(job);
                if cancelled {
                    engine.cancel_create();
                }
            }
            tokio::time::sleep(Duration::from_micros(200)).await;
        }
        assert_eq!(made.await.unwrap().is_err(), cancelled);
        let job = seen.unwrap();
        assert_eq!((job.kind, job.state, job.total), (JobKind::Creating, JobState::Running, 120_000_000));
        assert_eq!((job.name.as_deref(), &job.folder, &job.to), (Some("big.bin"), &Some(path.clone()), &Some(output.clone())));
        assert!(job.info_hash.is_none() && job.moved.is_some());
        nothing(&engine);
    }
}

/// Issue #88: whoever asks for the list takes no lock in another order than the rest. The commands, the
/// looks of each second and those of the list go on side by side to their end.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_list_holds_nobody_up() {
    let mut w = World::new(FILES).await;
    let over = Arc::new(AtomicBool::new(false));
    let askers: Vec<_> = (0..4)
        .map(|_| {
            let (engine, over) = (w.engine().clone(), over.clone());
            std::thread::spawn(move || {
                let mut asked = 0;
                while !over.load(Ordering::SeqCst) {
                    engine.disk_jobs();
                    engine.disk_job_counts();
                    asked += 1;
                }
                asked
            })
        })
        .collect();
    let work = async {
        for i in 0..15 {
            w.engine().recheck(&w.hash).await.unwrap();
            w.settle().await;
            w.engine().move_storage(&w.hash, w.root().join(format!("to{i}"))).await.unwrap();
            w.settle().await;
            w.sh().publish();
        }
    };
    let done = tokio::time::timeout(Duration::from_secs(90), work).await;
    over.store(true, Ordering::SeqCst);
    done.expect("somebody waits for somebody");
    for asker in askers {
        assert!(asker.join().unwrap() > 0);
    }
    nothing(w.engine());
    w.close().await;
}

/// `cargo test --release -- --ignored a_thousand_measured --nocapture`
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "a measurement, not a check"]
async fn a_thousand_measured() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let engine = offline(root);
    let sh = &engine.shared;
    let session = session_with_slots(root, "session-intake", 4).await;
    let sessions = Sessions { air: None, intake: Some(session.clone()) };
    sh.view.lock().sessions = sessions.clone();
    {
        let mut store = sh.store.lock();
        store.settings.behaviour.max_checking = 4;
        store.settings.max_active_downloads = 2000;
        store.settings.max_active_seeds = Some(2000);
    }
    for i in 0..1000 {
        let files: Vec<(String, Vec<u8>)> = (0..20).map(|f| (format!("{f}.bin"), noise(i * 20 + f, 1000))).collect();
        let files: Vec<(&str, Vec<u8>)> = files.iter().map(|(n, d)| (&**n, d.clone())).collect();
        let seed = listed_real(&engine, root, &format!("Pack {i}"), &files, i as u32).await;
        for (name, data) in &files {
            put_file(&engine, &seed, name, data);
        }
        let _guard = sh.op_lock.lock().await;
        sh.attach(&session, &seed, Vec::new(), false).await;
    }
    let measure = |what: &str| {
        for (call, ask) in [
            ("list", (|e: &Engine| e.disk_jobs().len()) as fn(&Engine) -> usize),
            ("counts", |e| e.disk_job_counts().queued as usize),
        ] {
            let at = Instant::now();
            let n = (0..200).map(|_| ask(&engine)).max().unwrap();
            println!("{what}, {call}: {:?} each, {n} jobs", at.elapsed() / 200);
        }
    };
    measure("all wait for their check");
    while !engine.disk_jobs().is_empty() {
        tick(&engine, &sessions).await;
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    measure("nothing goes on");
    stop(&sessions).await;
}
