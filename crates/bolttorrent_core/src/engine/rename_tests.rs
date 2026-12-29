//! See `rename.rs`.
use super::*;
use crate::engine::drop_files::tests::{World, copy_tree, tree};
use std::fs;

/// The steps of a rename a test can cut it off at, as a power cut would.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum At {
    /// The record is there, no file has another name.
    Recorded,
    /// Those of a circle have their names in between.
    Between,
    /// Every file has its new name, and the list the old ones.
    Renamed,
    ListSaved,
}

type Hook = Arc<dyn Fn(At) + Send + Sync>;

static HOOKS: Mutex<Vec<(String, Hook)>> = Mutex::new(Vec::new());

pub(super) fn reached(hash: &str, at: At) {
    let hooks: Vec<Hook> =
        HOOKS.lock().iter().filter(|(h, _)| h == hash).map(|(_, hook)| hook.clone()).collect();
    for hook in hooks {
        hook(at);
    }
}

fn hook(w: &World, hook: impl Fn(At) + Send + Sync + 'static) {
    HOOKS.lock().push((w.hash.clone(), Arc::new(hook)));
}

fn link_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap().flatten() {
        let at = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            link_tree(&entry.path(), &at);
        } else {
            fs::hard_link(entry.path(), at).unwrap();
        }
    }
}

/// What the disk has at `step` comes back with `cut`, changed by `then`.
fn copy_at(w: &World, step: At, then: impl Fn(&Path) + Send + Sync + 'static) {
    let root = w.root().to_owned();
    hook(w, move |at| {
        if at == step {
            let cut = root.join("cut");
            copy_tree(&root.join("state"), &cut.join("state"));
            // The very files, as a power cut leaves them.
            link_tree(&root.join("dl"), &cut.join("dl"));
            then(&cut.join("dl").join("Pack"));
        }
    });
}

async fn cut(w: &mut World) {
    HOOKS.lock().retain(|(hash, _)| *hash != w.hash);
    w.power_cut().await;
}

/// Two episodes, a third in the folder of its season, and one more: pieces 0 a | 1 a b | 2 b c | 3 c d.
const SEASON: &[(&str, usize)] =
    &[("ep 1.mkv", 20000), ("ep 2.mkv", 16000), ("s2/ep 1.mkv", 17000), ("s2/note.txt", 900)];
const ALL: [&str; 4] = ["ep 1.mkv", "ep 2.mkv", "s2/ep 1.mkv", "s2/note.txt"];

fn names<const N: usize>(names: [(usize, &str); N]) -> BTreeMap<usize, String> {
    names.into_iter().map(|(i, n)| (i, n.to_owned())).collect()
}

fn listed(w: &World) -> Vec<String> {
    let mut files: Vec<String> =
        w.engine().files(&w.hash).unwrap().iter().map(|f| f.path.join("/")).collect();
    files.sort();
    files
}

fn on_disk(w: &World) -> Vec<String> {
    on_disk_in(&w.home())
}

fn on_disk_in(home: &Path) -> Vec<String> {
    tree(home).into_iter().filter(|p| !p.ends_with('/')).collect()
}

fn no_record(w: &World) {
    assert!(!record_path(&w.sh().data_dir, &w.hash).exists());
    w.no_record();
}

async fn refused(w: &World, asked: BTreeMap<usize, String>) -> String {
    let before = (on_disk(w), listed(w), w.seed().renames);
    let error = w.engine().rename_files(&w.hash, asked).await.unwrap_err();
    assert_eq!((on_disk(w), listed(w), w.seed().renames), before, "{error:#}");
    no_record(w);
    format!("{error:#}")
}

/// A season gets its names while it seeds: it stays in its session with what it has checked, the
/// list is written once, and a restart finds the files. Then the torrent's own names come back.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_season_is_renamed_at_once_and_seeds_on() {
    let mut w = World::new(SEASON).await;
    let handle = w.settle().await;
    let events = w.engine().events().len();
    let new = names([(0, "S01E01.mkv"), (1, "S01E02.mkv"), (2, " S02E01.mkv ")]);
    w.engine().rename_files(&w.hash, new).await.unwrap();
    let want = ["S01E01.mkv", "S01E02.mkv", "s2/S02E01.mkv", "s2/note.txt"];
    assert_eq!((on_disk(&w), listed(&w)), (want.map(String::from).to_vec(), want.map(String::from).to_vec()));
    // The very same download, and nothing of it is read again.
    let after = torrent_handle(w.sh().session(Kind::Intake).as_ref(), &w.hash).unwrap();
    assert!(Arc::ptr_eq(&handle, &after));
    assert!(matches!(after.stats().state, TorrentStatsState::Live), "{:?}", after.stats());
    assert!(after.rest_of_check().is_none() && after.stats().finished);
    assert_eq!((after.unverified_pieces(), w.engine().events().len()), (0, events));
    // `seeds.json.bak` is the list before the last write: there was only one.
    let bak = fs::read_to_string(w.root().join("state").join("seeds.json.bak")).unwrap();
    assert!(!bak.contains("S01E0"), "{bak}");
    assert!(w.engine().has_new_names(&w.hash));
    no_record(&w);
    drop((handle, after));
    w.sound(&[true; 4], &ALL).await;
    w.reopen().await;
    assert_eq!(listed(&w), want);
    w.sound(&[true; 4], &ALL).await;

    // A folder of another name too, and one name that is right already.
    w.engine().rename_path(&w.hash, vec!["s2".into()], "Season 2".into()).await.unwrap();
    w.engine().rename_files(&w.hash, names([(0, "S01E01.mkv")])).await.unwrap();
    w.engine().restore_names(&w.hash).await.unwrap();
    assert_eq!((on_disk(&w), listed(&w)), (ALL.map(String::from).to_vec(), ALL.map(String::from).to_vec()));
    assert!(!w.home().join("Season 2").exists());
    assert!(w.seed().renames.is_empty() && !w.engine().has_new_names(&w.hash));
    w.engine().restore_names(&w.hash).await.unwrap();
    w.sound(&[true; 4], &ALL).await;
    w.close().await;
}

/// Names that change places, one that moves up into the next, and one that changes its case, in a
/// session and out of it.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn names_go_round_in_a_circle() {
    let files = [("a", 20000), ("b", 16000), ("c", 17000), ("d", 9000), ("Case", 3000)];
    let all = files.map(|(f, _)| f);
    for open in [true, false] {
        let mut w = World::new(&files).await;
        if !open {
            w.close().await;
            w.engine_again();
        }
        // a -> b -> a, c -> d -> e.
        let new = [("a", "b"), ("b", "a"), ("c", "d"), ("d", "e"), ("Case", "caSE")];
        let new = names(new.map(|(own, new)| (w.index(own), new)));
        w.engine().rename_files(&w.hash, new).await.unwrap();
        let mut disk = on_disk(&w);
        disk.sort_by_key(|n| n.to_lowercase());
        assert_eq!(disk, ["a", "b", "caSE", "d", "e"]);
        for (file, name) in all.iter().zip(["b", "a", "d", "e", "caSE"]) {
            assert!(fs::read(w.home().join(name)).unwrap() == w.data(file), "{file} as {name}");
        }
        no_record(&w);
        if !open {
            w.open().await;
        }
        w.sound(&[true; 4], &all).await;
        w.engine().restore_names(&w.hash).await.unwrap();
        w.reopen().await;
        w.sound(&[true; 4], &all).await;
        w.close().await;
    }
}

/// FILE_SHARE_READ | FILE_SHARE_WRITE, without FILE_SHARE_DELETE: the file keeps its name.
#[cfg(windows)]
fn hold(path: PathBuf) -> fs::File {
    use std::os::windows::fs::OpenOptionsExt as _;
    fs::OpenOptions::new().read(true).share_mode(3).open(path).unwrap()
}

/// One file in the middle cannot be renamed: every name is as it was, on the disk and in the list.
#[cfg(windows)]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_file_somebody_holds_stops_them_all() {
    for open in [true, false] {
        let mut w = World::new(SEASON).await;
        if !open {
            w.close().await;
            w.engine_again();
        }
        let held = hold(w.home().join("s2/ep 1.mkv"));
        let error = refused(&w, names([(0, "1"), (1, "2"), (2, "3"), (3, "4")])).await;
        assert!(error.contains("Could not rename"), "{error}");
        // In a circle some have a name in between already.
        let held_too = hold(w.home().join("ep 2.mkv"));
        refused(&w, names([(0, "ep 2.mkv"), (1, "ep 1.mkv"), (2, "note.txt"), (3, "ep 1.mkv")])).await;
        drop((held, held_too));
        w.engine().rename_files(&w.hash, names([(0, "ep 2.mkv"), (1, "ep 1.mkv"), (2, "3")])).await.unwrap();
        if !open {
            w.open().await;
        }
        w.sound(&[true; 4], &ALL).await;
        w.close().await;
    }
}

/// A name that cannot go back, because somebody took the file meanwhile: the download reads it
/// where it is, and it has its own name again as soon as it is let go.
#[cfg(windows)]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_name_that_cannot_go_back_is_tried_again() {
    for open in [true, false] {
        let mut w = World::new(SEASON).await;
        if !open {
            w.close().await;
            w.engine_again();
        }
        let held = stuck(&w).await;
        assert_eq!(listed(&w), ALL);
        if open {
            assert_eq!(w.have().await, [true; 4]);
        }
        drop(held);
        if open {
            sync(&w).await;
        } else {
            w.open().await;
        }
        assert_eq!(on_disk(&w), ALL, "open: {open}");
        no_record(&w);
        w.sound(&[true; 4], &ALL).await;
        w.close().await;
    }
}

/// A download whose first file is stuck under its name in between: another program holds it. Returns
/// what holds it.
#[cfg(windows)]
async fn stuck(w: &World) -> fs::File {
    let other = hold(w.home().join("ep 2.mkv"));
    let held = Arc::new(Mutex::new(None));
    let (home, taken) = (w.home(), held.clone());
    hook(w, move |at| {
        if at == At::Between {
            let name = tree(&home).into_iter().find(|n| n.starts_with("bolttorrent-renaming")).unwrap();
            *taken.lock() = Some(hold(home.join(name)));
        }
    });
    w.engine().rename_files(&w.hash, names([(0, "EP 1.mkv"), (1, "2")])).await.unwrap_err();
    HOOKS.lock().retain(|(hash, _)| *hash != w.hash);
    drop(other);
    assert!(w.sh().names_left(&w.hash) && !w.home().join("ep 1.mkv").exists());
    held.lock().take().unwrap()
}

#[cfg(windows)]
async fn sync(w: &World) {
    let _guard = w.sh().op_lock.lock().await;
    w.sh().sync_disk_names(w.sh().session(Kind::Intake).as_ref()).await;
}

/// The record goes with the last wrong name, or with the download. A later start leaves alone what the
/// person did with the files since, whatever names they have.
#[cfg(windows)]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_old_record_never_touches_files_of_somebody_else() {
    for mended in [true, false] {
        let mut w = World::new(SEASON).await;
        let record = record_path(&w.sh().data_dir, &w.hash);
        drop(stuck(&w).await);
        assert!(record.exists());
        if mended {
            sync(&w).await;
            assert_eq!(on_disk(&w), ALL);
            assert!(!record.exists() && !w.sh().names_left(&w.hash));
        }
        w.engine().remove(&w.hash, false).await.unwrap();
        assert_eq!(on_disk(&w), ALL, "mended by the removal");
        assert!(!record.exists());
        w.close().await;
    }
    // It could not be settled at the removal: the start after takes the name in between only.
    let mut w = World::new(SEASON).await;
    let held = stuck(&w).await;
    w.engine().remove(&w.hash, false).await.unwrap();
    w.close().await;
    drop(held);
    assert_eq!(aside(&w).len(), 1);
    fs::rename(w.home().join("ep 2.mkv"), w.home().join("2")).unwrap();
    w.engine_again();
    assert_eq!(on_disk(&w), ["2", "ep 1.mkv", "s2/ep 1.mkv", "s2/note.txt"]);
    assert!(aside(&w).is_empty());
    no_record(&w);
    w.close().await;
}

/// While one is stuck nothing is done with the files that would lose sight of it: another rename, a
/// check and a move say why, and go on once it is let go. A pause does it no harm.
#[cfg(windows)]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_stuck_file_is_settled_before_anything_else() {
    for what in 0..3 {
        let mut w = World::new(SEASON).await;
        let held = stuck(&w).await;
        w.engine().set_paused(&w.hash, true).await.unwrap();
        w.tick().await;
        w.engine().set_paused(&w.hash, false).await.unwrap();
        assert_eq!(w.have().await, [true; 4]);
        let ask = async |w: &World| match what {
            0 => w.engine().rename_files(&w.hash, names([(3, "n.txt")])).await,
            1 => w.engine().recheck(&w.hash).await,
            _ => w.engine().move_storage(&w.hash, w.root().join("out")).await,
        };
        let error = format!("{:#}", ask(&w).await.unwrap_err());
        assert!(error.contains("was interrupted") && error.contains("Could not rename"), "{error}");
        assert!(w.sh().names_left(&w.hash));
        assert_eq!(w.have().await, [true; 4]);
        drop(held);
        ask(&w).await.unwrap();
        no_record(&w);
        assert!(!w.sh().names_left(&w.hash));
        w.sound(&[true; 4], &ALL).await;
        w.close().await;
    }
}

/// Whoever looks for a stuck file finds it where it is: a check that goes on, a pause of a complete download.
/// The record stays until it has its name.
#[cfg(windows)]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_look_never_loses_a_stuck_file() {
    let mut w = World::new(SEASON).await;
    w.sh().store.lock().find_mut(&w.hash).unwrap().finished_unix = Some(5);
    let held = stuck(&w).await;
    let layout = w.sh().layouts.lock().get(&w.hash).cloned().unwrap();
    let known = layout.on_disk(0).unwrap();
    assert!(!layout.is_longer(0));
    assert_eq!(layout.on_disk(0).as_ref(), Some(&known));
    w.engine().set_paused(&w.hash, true).await.unwrap();
    w.tick().await;
    w.engine().set_paused(&w.hash, false).await.unwrap();
    w.settle().await;
    assert_eq!(w.sh().seed_errors.lock().get(&w.hash), None);
    assert_eq!(layout.on_disk(0).as_ref(), Some(&known));
    assert_eq!(w.have().await, [true; 4]);
    // Its Mark-of-the-Web is written once it has its name.
    w.sh().motw.lock().push(w.hash.clone());
    w.sh().run_motw();
    assert!(w.sh().motw.lock().contains(&w.hash));
    // Not known to the session any more, by whatever way: it is on the disk all the same.
    layout.found_already(&[(0, None)]);
    sync(&w).await;
    assert!(w.sh().names_left(&w.hash));
    drop(held);
    w.engine().rename_files(&w.hash, names([(3, "n.txt")])).await.unwrap();
    assert!(on_disk(&w).contains(&"ep 1.mkv".to_owned()), "{:?}", on_disk(&w));
    no_record(&w);
    w.sound(&[true; 4], &ALL).await;
    w.close().await;
}

/// A download runs while the rest of its files wait for their check (issue #32). The check reads the stuck
/// one where it is, and nothing of it is downloaded into a new file.
#[cfg(windows)]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_check_that_goes_on_reads_a_stuck_file() {
    let mut w = World::new(SEASON).await;
    w.close().await;
    let saved = w.root().join("state/session-intake");
    for file in tree(&saved).iter().filter(|f| !f.ends_with(".bitv")) {
        let _ = fs::remove_file(saved.join(file));
    }
    fs::File::options().write(true).open(w.home().join("s2/ep 1.mkv")).unwrap().set_len(10000).unwrap();
    w.open().await;
    let handle = || torrent_handle(w.sh().session(Kind::Intake).as_ref(), &w.hash).unwrap();
    for _ in 0..500 {
        if handle().rest_of_check().is_some() {
            break;
        }
        w.tick().await;
        tokio::time::sleep(Duration::from_millis(2)).await;
    }
    assert!(handle().rest_of_check().is_some());
    let held = stuck(&w).await;
    for _ in 0..1000 {
        if handle().rest_of_check().is_none() {
            break;
        }
        w.tick().await;
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    sync(&w).await;
    assert!(w.sh().names_left(&w.hash) && !w.home().join("ep 1.mkv").exists());
    drop(held);
    sync(&w).await;
    assert!(!w.sh().names_left(&w.hash));
    let disk = on_disk(&w);
    w.close().await;
    assert_eq!(disk, ALL);
}

/// Two of one size change names and the power goes; one of them is lost. The other is never taken for
/// it. And two that nothing tells apart are left where they are.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_file_is_never_taken_for_another_one() {
    let mut w = World::new(&[("a", 20000), ("b", 20000), ("c", 900)]).await;
    copy_at(&w, At::Recorded, |home| fs::remove_file(home.join("a")).unwrap());
    w.engine().rename_files(&w.hash, names([(0, "b"), (1, "a")])).await.unwrap();
    cut(&mut w).await;
    w.engine_again();
    assert_eq!(on_disk(&w), ["b", "c"]);
    assert!(fs::read(w.home().join("b")).unwrap() == w.data("b"));
    assert!(!w.sh().names_left(&w.hash));
    w.close().await;

    // The names are changed and the list is not: by the numbers of the drive they would go back.
    let mut w = World::new(&[("a", 20000), ("b", 20000), ("c", 900)]).await;
    let same = std::time::SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_000);
    for name in ["a", "b"] {
        fs::File::options().write(true).open(w.home().join(name)).unwrap().set_modified(same).unwrap();
    }
    copy_at(&w, At::Renamed, |_| ());
    w.engine().rename_files(&w.hash, names([(0, "b"), (1, "a")])).await.unwrap();
    cut(&mut w).await;
    let path = record_path(&w.root().join("state"), &w.hash);
    let mut record: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    for file in record["files"].as_array_mut().unwrap() {
        file["stamp"]["lasting_id"] = false.into();
    }
    fs::write(&path, record.to_string()).unwrap();
    w.engine_again();
    assert!(fs::read(w.home().join("b")).unwrap() == w.data("a"), "nobody can tell: not touched");
    let saved = w.root().join("state").join("session-intake");
    assert!(!tree(&saved).iter().any(|f| f.ends_with(".bitv")), "all is read again");
    assert!(!path.exists());
    w.close().await;
}

/// A drive that has another number since the last start (Linux gives them as it finds the drives) is no
/// other drive when the very files are on it.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_drive_with_another_number_is_known_by_its_files() {
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Drive {
        /// It keeps the numbers of its files, and one of them was written to since the record.
        Lasting,
        /// It numbers the files anew too (exFAT), with all three under names in between.
        InBetween,
        /// The same, no name in between: it may be another stick with a copy of the files.
        Another,
    }
    for drive in [Drive::Lasting, Drive::InBetween, Drive::Another] {
        let mut w = World::new(SEASON).await;
        let (step, new) = match drive {
            Drive::InBetween => (At::Between, [(0, "ep 2.mkv"), (1, "ep 1.mkv"), (2, "EP 1.mkv")]),
            _ => (At::Renamed, [(0, "1.mkv"), (1, "2.mkv"), (2, "3.mkv")]),
        };
        copy_at(&w, step, move |home| {
            if drive == Drive::Lasting {
                let later = std::time::SystemTime::now() + Duration::from_secs(9);
                fs::File::options().write(true).open(home.join("1.mkv")).unwrap().set_modified(later).unwrap();
            }
        });
        w.engine().rename_files(&w.hash, names(new)).await.unwrap();
        cut(&mut w).await;
        let path = record_path(&w.root().join("state"), &w.hash);
        let mut record: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        for file in record["files"].as_array_mut().unwrap() {
            file["volume"] = 7.into();
            file["stamp"]["volume"] = 7.into();
            if drive != Drive::Lasting {
                file["stamp"]["id"] = 7.into();
                file["stamp"]["lasting_id"] = false.into();
            }
        }
        fs::write(&path, record.to_string()).unwrap();
        w.open().await;
        w.tick().await;
        if drive == Drive::Another {
            let fault = w.sh().seed_errors.lock().get(&w.hash).cloned();
            assert!(fault.is_some_and(|f| f.contains("Is the drive of")));
            assert!(path.exists() && w.home().join("1.mkv").exists());
        } else {
            w.settle().await;
            assert_eq!(on_disk(&w), ALL, "{drive:?}");
            no_record(&w);
            w.sound(&[true; 4], &ALL).await;
        }
        w.close().await;
    }
}

/// A file with a second name outside the torrent, as a media library gives it, and one written to between the
/// record and the cut: both are known by the number of the file, at whatever step the power goes.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn files_with_two_names_or_written_to_are_known() {
    for step in [At::Recorded, At::Between, At::Renamed, At::ListSaved] {
        let mut w = World::new(SEASON).await;
        w.close().await;
        fs::hard_link(w.home().join("ep 1.mkv"), w.home().join("library.mkv")).unwrap();
        w.open().await;
        w.settle().await;
        copy_at(&w, step, |home| {
            let later = std::time::SystemTime::now() + Duration::from_secs(9);
            for name in on_disk_in(home).iter().filter(|n| *n != "library.mkv") {
                fs::File::options().write(true).open(home.join(name)).unwrap().set_modified(later).unwrap();
            }
        });
        let new = names([(0, "ep 2.mkv"), (1, "ep 1.mkv"), (2, "x.mkv")]);
        w.engine().rename_files(&w.hash, new).await.unwrap();
        cut(&mut w).await;
        w.open().await;
        w.settle().await;
        assert_eq!(on_disk(&w).len(), 5, "{step:?}");
        no_record(&w);
        w.sound(&[true; 4], &ALL).await;
        w.close().await;
    }
}

/// A complete file somebody deleted stops the rename, by its name; nothing of it counts as here later.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_deleted_file_is_not_renamed_in_the_list() {
    for looked in [true, false] {
        let mut w = World::new(SEASON).await;
        if !looked {
            // Its session has not opened it since: only its pieces say that it was there.
            w.reopen().await;
        }
        fs::remove_file(w.home().join("ep 2.mkv")).unwrap();
        let error = refused(&w, names([(0, "1"), (1, "2")])).await;
        assert!(error.contains("ep 2.mkv is gone from the disk"), "{error}");
        let one = w.engine().rename_path(&w.hash, vec!["ep 2.mkv".into()], "2".into()).await;
        assert!(format!("{:#}", one.unwrap_err()).contains("is gone from the disk"));
        w.engine().rename_files(&w.hash, names([(0, "1")])).await.unwrap();
        w.close().await;
    }
}

/// How long it takes, and how long nothing of the download can be read meanwhile.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "a measurement, not a check"]
async fn two_thousand_files_measured() {
    let list: Vec<String> = (0..2000).map(|i| format!("ep {i}.mkv")).collect();
    let files: Vec<(&str, usize)> = list.iter().map(|n| (n.as_str(), 100)).collect();
    let mut w = World::new(&files).await;
    let layout = w.sh().layouts.lock().get(&w.hash).cloned().unwrap();
    let watched = async |what: &str, work: Answer<()>| {
        let stop = Arc::new(AtomicBool::new(false));
        let (seen, layout) = (stop.clone(), layout.clone());
        let watch = std::thread::spawn(move || {
            let mut worst = Duration::ZERO;
            while !seen.load(std::sync::atomic::Ordering::SeqCst) {
                let at = Instant::now();
                layout.on_disk(0);
                worst = worst.max(at.elapsed());
                std::thread::sleep(Duration::from_millis(1));
            }
            worst
        });
        let at = Instant::now();
        let done = work.await;
        let took = at.elapsed();
        stop.store(true, std::sync::atomic::Ordering::SeqCst);
        println!("{what}: {took:?}, held for {:?}, {}", watch.join().unwrap(), done.is_ok());
    };
    // What the drive takes for as many plain renames, nobody having the files open.
    let plain = w.root().join("plain");
    fs::create_dir_all(&plain).unwrap();
    for i in 0..2000 {
        fs::write(plain.join(format!("ep {i}.mkv")), [1; 100]).unwrap();
    }
    let at = Instant::now();
    for i in 0..2000 {
        disk::rename_noreplace(&plain.join(format!("ep {i}.mkv")), &plain.join(format!("Show - S01E{i}.mkv"))).unwrap();
    }
    println!("2000 plain renames: {:?}", at.elapsed());
    let new = (0..2000).map(|i| (i, format!("Show - S01E{i}.mkv"))).collect();
    watched("2000 files", w.engine().rename_files(&w.hash, new)).await;
    let round = (0..2000).map(|i| (i, format!("Show - S01E{}.mkv", (i + 1) % 2000))).collect();
    watched("2000 in a circle", w.engine().rename_files(&w.hash, round)).await;
    watched("the own names", w.engine().restore_names(&w.hash)).await;
    watched("one file", w.engine().rename_path(&w.hash, vec!["ep 7.mkv".into()], "x".into())).await;
    w.close().await;
}

/// The power goes at each step, with a circle in it. Until the list is written the old names come
/// back, then the new ones hold; no name in between is left, and every byte is under its name.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_power_cut_at_any_step_leaves_no_half() {
    for (step, half) in [
        (At::Recorded, false),
        (At::Between, false),
        (At::Between, true),
        (At::Renamed, false),
        (At::ListSaved, false),
    ] {
        let mut w = World::new(SEASON).await;
        copy_at(&w, step, move |home| {
            // One of the circle has come further than the others.
            if half {
                let between = tree(home).into_iter().find(|n| n.starts_with("bolttorrent-renaming"));
                fs::rename(home.join(between.unwrap()), home.join("ep 2.mkv")).unwrap();
            }
        });
        let new = names([(0, "ep 2.mkv"), (1, "ep 1.mkv"), (2, "S02E01.mkv")]);
        w.engine().rename_files(&w.hash, new).await.unwrap();
        cut(&mut w).await;
        assert!(record_path(&w.root().join("state"), &w.hash).exists());
        w.open().await;
        w.settle().await;
        no_record(&w);
        let now = if step == At::ListSaved {
            ["ep 1.mkv", "ep 2.mkv", "s2/S02E01.mkv", "s2/note.txt"]
        } else {
            ALL
        };
        assert_eq!((on_disk(&w), listed(&w)), (now.map(String::from).to_vec(), now.map(String::from).to_vec()), "{step:?}");
        assert_eq!(w.seed().renames.len(), if step == At::ListSaved { 3 } else { 0 }, "{step:?}");
        w.sound(&[true; 4], &ALL).await;
        w.close().await;
    }
}

/// The drive is away at the next start: the download waits with the reason, and goes on when the
/// drive is back. Taken off the list meanwhile, its files get their names at the start after.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_rename_cut_off_waits_for_its_drive() {
    for remove in [false, true] {
        let mut w = World::new(SEASON).await;
        copy_at(&w, At::Between, |_| ());
        w.engine().rename_files(&w.hash, names([(0, "ep 2.mkv"), (1, "ep 1.mkv")])).await.unwrap();
        cut(&mut w).await;
        let path = record_path(&w.root().join("state"), &w.hash);
        let on = |drive: Option<serde_json::Value>| {
            let mut record: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
            let was = record["files"].clone();
            match drive {
                Some(files) => record["files"] = files,
                None => for file in record["files"].as_array_mut().unwrap() {
                    file["volume"] = 1.into();
                    file["stamp"]["volume"] = 1.into();
                    file["stamp"]["id"] = 1.into();
                },
            }
            fs::write(&path, record.to_string()).unwrap();
            was
        };
        let drive = on(None);
        let (home, elsewhere) = (w.root().join("dl"), w.root().join("elsewhere"));
        fs::rename(&home, &elsewhere).unwrap();
        w.open().await;
        w.tick().await;
        assert!(torrent_handle(w.sh().session(Kind::Intake).as_ref(), &w.hash).is_none());
        let fault = w.sh().seed_errors.lock().get(&w.hash).cloned().unwrap();
        assert!(fault.contains("The renaming of its files was interrupted. Is the drive of"), "{fault}");
        let error = w.engine().rename_files(&w.hash, names([(0, "x")])).await.unwrap_err();
        assert!(format!("{error:#}").contains("was interrupted"), "{error:#}");
        if remove {
            w.engine().remove(&w.hash, false).await.unwrap();
            w.close().await;
            // Still away at the next start.
            w.engine_again();
            assert!(!path.exists() && !w.sh().names_left(&w.hash) && aside(&w).len() == 1);
            w.close().await;
            fs::rename(&elsewhere, &home).unwrap();
            w.engine_again();
            assert_eq!(on_disk(&w), ALL);
            assert!(aside(&w).is_empty());
            w.close().await;
            continue;
        }
        fs::rename(&elsewhere, &home).unwrap();
        on(Some(drive));
        w.engine().recheck(&w.hash).await.unwrap();
        w.sound(&[true; 4], &ALL).await;
        no_record(&w);
        assert_eq!(on_disk(&w), ALL);
        w.close().await;
    }
}

/// What was set aside of the record.
fn aside(w: &World) -> Vec<String> {
    tree(&w.root().join("state/renames")).into_iter().filter(|n| n.ends_with(".left")).collect()
}

async fn add_again(w: &mut World, folder: PathBuf) {
    fs::create_dir_all(&folder).unwrap();
    let file = w.root().join("Pack.torrent");
    w.engine().add_request(crate::AddRequest {
        source: crate::Source::File(file),
        kind: Kind::Intake,
        folder,
        only_files: None,
        start_paused: false,
        ratio_limit: None,
        opts: Default::default(),
    })
    .await
    .unwrap();
}

/// Removed while its drive was away, or while one was held, and added again. What the old record says of
/// another folder, or of a drive that never comes back, keeps nothing from starting; when the drive does come
/// back its files get their names. In the same folder the names come back before the check looks for them.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_old_record_never_stops_the_download_added_again() {
    for same in [false, true] {
        let mut w = World::new(SEASON).await;
        copy_at(&w, At::Between, |_| ());
        w.engine().rename_files(&w.hash, names([(0, "ep 2.mkv"), (1, "ep 1.mkv")])).await.unwrap();
        cut(&mut w).await;
        let (home, elsewhere) = (w.root().join("dl"), w.root().join("elsewhere"));
        let path = record_path(&w.root().join("state"), &w.hash);
        let mut record: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        for file in record["files"].as_array_mut().unwrap() {
            file["volume"] = 1.into();
        }
        fs::write(&path, record.to_string()).unwrap();
        fs::rename(&home, &elsewhere).unwrap();
        w.engine_again();
        w.engine().remove(&w.hash, false).await.unwrap();
        assert_eq!(aside(&w).len(), 1);
        if same {
            // The drive is back first: whole at once, by the names in between.
            fs::rename(&elsewhere, &home).unwrap();
            add_again(&mut w, home.clone()).await;
            w.open().await;
            w.sound(&[true; 4], &ALL).await;
            assert_eq!(on_disk(&w), ALL);
            assert!(aside(&w).is_empty());
            w.close().await;
            continue;
        }
        let new = w.root().join("new");
        add_again(&mut w, new.clone()).await;
        w.open().await;
        for _ in 0..500 {
            w.tick().await;
            if torrent_handle(w.sh().session(Kind::Intake).as_ref(), &w.hash).is_some() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        assert!(torrent_handle(w.sh().session(Kind::Intake).as_ref(), &w.hash).is_some());
        assert_eq!(w.sh().seed_errors.lock().get(&w.hash), None);
        assert_eq!(aside(&w).len(), 1);
        w.close().await;
        fs::rename(&elsewhere, &home).unwrap();
        w.engine_again();
        assert_eq!(on_disk(&w), ALL);
        assert!(aside(&w).is_empty());
        w.close().await;
    }
}

/// Removed with its files while one is held under its name in between. The next start does with it what was
/// done with the others; where it cannot, it stays under its own name, and the events say so.
#[cfg(windows)]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_held_file_of_a_removed_download_goes_after_it() {
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Goes {
        Deleted,
        Recycled,
        /// The drive has no Recycle Bin at the next start.
        Stays,
        /// It is in the list again, in the same folder, before the next start: the file is wanted.
        Wanted,
    }
    for goes in [Goes::Deleted, Goes::Recycled, Goes::Stays, Goes::Wanted] {
        let mut w = World::new(SEASON).await;
        let bin = w.root().join("bin");
        let bins = |bin: Option<PathBuf>| {
            let mut bins = crate::adding::TEST_BINS.lock();
            bins.retain(|(root, _)| *root != w.home());
            bins.push((w.home(), bin));
        };
        let recycles = matches!(goes, Goes::Recycled | Goes::Stays);
        if recycles {
            w.sh().store.lock().settings.adding.remove_mode = crate::adding::RemoveMode::RecycleBin;
            bins(Some(bin.clone()));
        }
        let data = w.data("ep 1.mkv").to_vec();
        let held = stuck(&w).await;
        let error = format!("{:#}", w.engine().remove(&w.hash, true).await.unwrap_err());
        assert!(error.contains("1 of 4 files could not be deleted"), "{error}");
        assert_eq!(on_disk(&w).len(), 1);
        assert_eq!(aside(&w).len(), 1);
        if goes == Goes::Stays {
            bins(None);
        }
        let folder = w.root().join("dl");
        if goes == Goes::Wanted {
            add_again(&mut w, folder).await;
        }
        w.close().await;
        drop(held);
        w.engine_again();
        let told = w.engine().events().iter().any(|e| {
            e.text.contains("Removed from the list, but") && e.text.contains("ep 1.mkv stays: ")
        });
        assert_eq!(told, goes == Goes::Stays, "{goes:?}");
        assert!(aside(&w).is_empty());
        if matches!(goes, Goes::Stays | Goes::Wanted) {
            assert_eq!(on_disk(&w), ["ep 1.mkv"], "{goes:?}");
            assert_eq!(fs::read(w.home().join("ep 1.mkv")).unwrap(), data);
        } else {
            assert!(!w.home().exists(), "{goes:?}");
        }
        if goes == Goes::Recycled {
            assert_eq!(tree(&bin).iter().filter(|n| !n.ends_with('/')).count(), 4);
        }
        crate::adding::TEST_BINS.lock().retain(|(root, _)| *root != w.home());
        w.close().await;
    }
}

/// The same with nothing in between: a held file has the name the rename wanted for it. The answer tells of
/// it, and later it is the user's.
#[cfg(windows)]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_removal_tells_of_a_file_with_a_wrong_name() {
    let mut w = World::new(SEASON).await;
    copy_at(&w, At::Renamed, |_| ());
    w.engine().rename_files(&w.hash, names([(0, "1.mkv"), (1, "2.mkv")])).await.unwrap();
    cut(&mut w).await;
    let held = hold(w.home().join("1.mkv"));
    w.engine_again();
    assert!(w.sh().names_left(&w.hash));
    let error = format!("{:#}", w.engine().remove(&w.hash, true).await.unwrap_err());
    assert!(error.contains("1 of 4 files could not be deleted") && error.contains("1.mkv: "), "{error}");
    assert_eq!(on_disk(&w), ["1.mkv"]);
    w.close().await;
    drop(held);
    w.engine_again();
    assert_eq!(on_disk(&w), ["1.mkv"]);
    assert!(aside(&w).is_empty());
    w.close().await;
}

/// Another torrent of one file, which is the first one of `w` under the name `name`, put into its folder.
async fn add_other(w: &World, name: &str) {
    use librqbit::{CreateTorrentOptions, create_torrent, spawn_utils::BlockingSpawner};
    let source = w.root().join("other").join(name);
    fs::create_dir_all(source.parent().unwrap()).unwrap();
    fs::write(&source, w.data("ep 1.mkv")).unwrap();
    let options = CreateTorrentOptions { piece_length: Some(16384), ..Default::default() };
    let made = create_torrent(&source, options, &BlockingSpawner::new(2)).await.unwrap();
    let file = w.root().join("other.torrent");
    fs::write(&file, made.as_bytes().unwrap()).unwrap();
    w.engine().add_request(crate::AddRequest {
        source: crate::Source::File(file),
        kind: Kind::Intake,
        folder: w.home(),
        only_files: None,
        start_paused: true,
        ratio_limit: None,
        opts: Default::default(),
    })
    .await
    .unwrap();
}

/// A file has the name the rename wanted, and another torrent of the list has it by that name now. It is
/// neither deleted with the first torrent nor renamed for it, out of its session or in it.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_file_another_torrent_has_by_now_is_left_alone() {
    for with_files in [true, false] {
        let mut w = World::new(SEASON).await;
        // The names are changed and the list is not; the old name of the first is taken meanwhile.
        copy_at(&w, At::Renamed, |home| fs::write(home.join("ep 1.mkv"), b"somebody's").unwrap());
        w.engine().rename_files(&w.hash, names([(0, "1.mkv"), (1, "2.mkv")])).await.unwrap();
        cut(&mut w).await;
        w.engine_again();
        assert!(w.sh().names_left(&w.hash), "it could not be settled");
        add_other(&w, "1.mkv").await;
        if with_files {
            w.engine().remove(&w.hash, true).await.unwrap();
        } else {
            // The way is free, and it is not its file any more.
            fs::remove_file(w.home().join("ep 1.mkv")).unwrap();
            w.close().await;
            w.engine_again();
            assert!(!w.sh().names_left(&w.hash) && !w.home().join("ep 1.mkv").exists());
            assert!(w.home().join("ep 2.mkv").exists());
        }
        assert!(fs::read(w.home().join("1.mkv")).unwrap() == w.data("ep 1.mkv"));
        w.close().await;
    }

    let mut w = World::new(SEASON).await;
    let layout = w.sh().layouts.lock().get(&w.hash).cloned().unwrap();
    let (own, wrong) = (w.home().join("ep 1.mkv"), w.home().join("1.mkv"));
    fs::rename(&own, &wrong).unwrap();
    layout.hold(|held| held.renamed(std::iter::once((0, "ep 1.mkv".into(), Some(wrong.clone())))));
    let step = Step {
        index: 0,
        folder: w.home(),
        volume: volume(&w.home()).unwrap(),
        from: own.clone(),
        to: wrong.clone(),
        ending: String::new(),
        via: None,
        stamp: Stamp::at(&wrong).unwrap().unwrap(),
    };
    Record { hash: w.hash.clone(), files: vec![step], removed: None }.save(&w.sh().data_dir).unwrap();
    // Its record is not known yet, so that nothing settles it before the other one is there.
    add_other(&w, "1.mkv").await;
    let _guard = w.sh().op_lock.lock().await;
    w.sh().left_names.lock().insert(w.hash.clone());
    layout.hold(|held| held.renamed(std::iter::once((0, "ep 1.mkv".into(), Some(wrong.clone())))));
    if !wrong.exists() {
        fs::rename(&own, &wrong).unwrap();
    }
    w.sh().settle_left_names(&w.hash).unwrap();
    assert!(wrong.exists() && !own.exists());
    assert!(!w.sh().names_left(&w.hash) && layout.on_disk(0) == Some(own));
    assert!(w.sh().rechecks_due.lock().contains(&w.hash));
    drop(_guard);
    w.close().await;
}

/// The stuck file is deleted by hand: the record goes by itself, and nothing waits for a restart.
#[cfg(windows)]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_stuck_file_that_was_deleted_keeps_no_record() {
    let mut w = World::new(SEASON).await;
    drop(stuck(&w).await);
    let between = on_disk(&w).into_iter().find(|n| n.starts_with(disk::BETWEEN)).unwrap();
    fs::remove_file(w.home().join(between)).unwrap();
    for _ in 0..100 {
        sync(&w).await;
        if !w.sh().names_left(&w.hash) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert!(!w.sh().names_left(&w.hash));
    no_record(&w);
    // As any file deleted by hand: the session knows its name, and makes no empty one in its place.
    let layout = w.sh().layouts.lock().get(&w.hash).cloned().unwrap();
    assert_eq!(layout.on_disk(0), Some(w.home().join("ep 1.mkv")));
    w.close().await;
}

/// Removed while one is held and brought back at once: "Check again" finds the file once it is let go of, and
/// so does a removal with the files.
#[cfg(windows)]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_download_brought_back_finds_what_was_set_aside() {
    for remove in [false, true] {
        let mut w = World::new(SEASON).await;
        w.sh().store.lock().find_mut(&w.hash).unwrap().finished_unix = Some(5);
        let held = stuck(&w).await;
        w.engine().remove_many(vec![w.hash.clone()], false, true).await.unwrap();
        assert_eq!(aside(&w).len(), 1);
        let back = w.engine().bring_back(vec![w.hash.clone()]).await.unwrap();
        assert!(back.failed.is_empty(), "{:?}", back.failed);
        drop(held);
        if remove {
            w.engine().remove(&w.hash, true).await.unwrap();
            assert!(!w.home().exists());
        } else {
            w.engine().recheck(&w.hash).await.unwrap();
            assert_eq!(on_disk(&w), ALL);
            w.sound(&[true; 4], &ALL).await;
        }
        assert!(aside(&w).is_empty());
        w.close().await;
    }
}

/// A record set aside for a drive that is gone for good does not hide a deletion that waits to be finished.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_record_set_aside_hides_no_unfinished_deletion() {
    let mut w = World::new(SEASON).await;
    w.close().await;
    w.engine_again();
    let folder = PathBuf::from(if cfg!(windows) { r"Q:\gone" } else { "/nowhere/gone" });
    let step = Step {
        index: 0,
        volume: 1,
        from: folder.join("ep 1.mkv"),
        to: folder.join("ep 2.mkv"),
        ending: String::new(),
        via: Some(folder.join(format!("{}00000000-1", disk::BETWEEN))),
        stamp: Stamp::at(&w.home().join("ep 1.mkv")).unwrap().unwrap(),
        folder,
    };
    let guard = w.sh().op_lock.lock().await;
    fs::create_dir_all(w.sh().data_dir.join("renames")).unwrap();
    let record = Record { hash: w.hash.clone(), files: vec![step], removed: None };
    w.sh().set_names_aside(&record).unwrap();
    // Without a record of its own the deletion is over: that is all there is to say.
    w.sh().drops.lock().insert(w.hash.clone(), crate::engine::drop_files::DropState::Left);
    w.sh().finish_left_drop(&w.hash).await.unwrap();
    assert!(!w.sh().drops.lock().contains_key(&w.hash));
    drop(guard);
    assert_eq!(aside(&w).len(), 1);
    w.close().await;
}

/// What cannot be is refused before anything is touched, and a strange file is never written over.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_cannot_be_is_refused_as_a_whole() {
    let mut w = World::new(SEASON).await;
    assert!(refused(&w, names([(0, "x"), (1, "X")])).await.contains("already has a file named"));
    assert!(refused(&w, names([(0, "x"), (1, "s2")])).await.contains("both a file and a folder"));
    assert!(refused(&w, names([(0, "x"), (1, "a/b")])).await.contains("cannot contain"));
    assert!(refused(&w, names([(0, "x"), (1, "b.!qB")])).await.contains("cannot end with"));
    assert!(refused(&w, names([(0, "x"), (9, "y")])).await.contains("No such file"));
    fs::write(w.home().join("Strange"), b"mine").unwrap();
    // On Linux these are two names, and both files have room.
    let there = if cfg!(target_os = "linux") { "Strange" } else { "strange" };
    assert!(refused(&w, names([(0, "x"), (1, there)])).await.contains("already exists"));
    // Also where it would be the name of an unfinished file.
    fs::write(w.home().join("new.!qB"), b"mine").unwrap();
    assert!(refused(&w, names([(0, "x"), (1, "new")])).await.contains("already exists"));
    assert_eq!(fs::read(w.home().join("Strange")).unwrap(), b"mine");
    // A drive that is away: the files would be looked for by names they never got.
    let there = w.seed().drive;
    let set = |drive: Option<Box<Path>>| w.sh().store.lock().find_mut(&w.hash).unwrap().drive = drive;
    if cfg!(target_os = "linux") {
        set(Some(w.home().into()));
        assert!(refused(&w, names([(0, "x")])).await.contains("Is its drive connected?"));
        set(there);
    }
    w.sound(&[true; 4], &ALL).await;
    w.close().await;
}

/// A download that has begun: one file with the ending of unfinished ones, one left out, one that
/// is not on the disk yet. All get their names, and a deleted one for when it is back.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn unfinished_and_missing_files_get_their_names_too() {
    let mut w = World::listed(SEASON, Default::default()).await;
    fs::create_dir_all(w.home().join("s2")).unwrap();
    fs::write(w.home().join("ep 1.mkv.!qB"), &w.data("ep 1.mkv")[..9000]).unwrap();
    fs::write(w.home().join("ep 2.mkv"), w.data("ep 2.mkv")).unwrap();
    w.engine().set_only_files(&w.hash, vec![0, 1, 2]).await.unwrap();
    // The two change places, the one with its ending.
    let new = names([(0, "ep 2.mkv"), (1, "ep 1.mkv"), (2, "S02E01.mkv"), (3, "n.txt")]);
    w.engine().rename_files(&w.hash, new).await.unwrap();
    assert_eq!(on_disk(&w), ["ep 1.mkv", "ep 2.mkv.!qB"]);
    assert_eq!(listed(&w), ["ep 1.mkv", "ep 2.mkv", "s2/S02E01.mkv", "s2/n.txt"]);
    assert_eq!(fs::read(w.home().join("ep 1.mkv")).unwrap(), w.data("ep 2.mkv"));
    no_record(&w);
    w.close().await;

    let mut w = World::new(SEASON).await;
    w.delete(&["ep 2.mkv"]).await.unwrap();
    w.engine().set_paused(&w.hash, true).await.unwrap();
    w.engine().rename_files(&w.hash, names([(0, "one"), (1, "two")])).await.unwrap();
    assert_eq!(listed(&w), ["one", "s2/ep 1.mkv", "s2/note.txt", "two"]);
    assert!(w.side("ep 2.mkv").exists() && w.home().join("one").exists());
    w.engine().set_paused(&w.hash, false).await.unwrap();
    w.reopen().await;
    assert_eq!(listed(&w), ["one", "s2/ep 1.mkv", "s2/note.txt", "two"]);
    w.engine().restore_names(&w.hash).await.unwrap();
    assert_eq!(listed(&w), ALL);
    w.close().await;
}

/// Issue #181: a rename is among the disk's jobs while it goes on, also one that fails.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_rename_is_a_job_while_it_lasts() {
    let mut w = World::new(SEASON).await;
    let seen = Arc::new(Mutex::new(Vec::new()));
    let (engine, told) = (w.engine().clone(), seen.clone());
    hook(&w, move |_| told.lock().extend(engine.disk_jobs()));
    w.engine().rename_files(&w.hash, names([(0, "x.mkv"), (1, "y.mkv")])).await.unwrap();
    let jobs = std::mem::take(&mut *seen.lock());
    assert!(jobs.len() >= 3 && jobs.iter().all(|j| j.kind == crate::JobKind::Renaming), "{jobs:?}");
    assert!(jobs.iter().all(|j| (j.state, j.files) == (crate::JobState::Running, Some(2))));
    assert_eq!(w.engine().disk_jobs(), []);
    HOOKS.lock().retain(|(hash, _)| *hash != w.hash);
    refused(&w, names([(0, "y.mkv")])).await;
    assert_eq!(w.engine().disk_jobs(), []);
    w.close().await;
}

/// A file that is left out and was deleted by hand is missed by nobody: it stops no rename, and gets its new
/// name for when it is wanted again.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_file_left_out_and_deleted_by_hand_stops_no_rename() {
    let mut w = World::new(SEASON).await;
    w.engine().set_only_files(&w.hash, vec![0, 1, 2]).await.unwrap();
    w.settle().await;
    fs::remove_file(w.home().join("s2/note.txt")).unwrap();
    w.engine().rename_files(&w.hash, names([(0, "S01E01.mkv"), (3, "n.txt")])).await.unwrap();
    assert_eq!(on_disk(&w), ["S01E01.mkv", "ep 2.mkv", "s2/ep 1.mkv"]);
    assert_eq!(listed(&w), ["S01E01.mkv", "ep 2.mkv", "s2/ep 1.mkv", "s2/n.txt"]);
    no_record(&w);
    let layout = w.sh().layouts.lock().get(&w.hash).cloned().unwrap();
    assert_eq!(layout.hold(|held| held.spot(3)).unwrap(), disk::Spot::Nowhere);
    w.engine().restore_names(&w.hash).await.unwrap();
    assert_eq!(listed(&w), ALL);
    // One that is wanted is missed.
    fs::remove_file(w.home().join("ep 2.mkv")).unwrap();
    assert!(refused(&w, names([(0, "x"), (1, "y")])).await.contains("is gone from the disk"));
    w.close().await;
}
