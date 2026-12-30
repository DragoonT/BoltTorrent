//! The hidden folder beside each download (issue #180): what comes into it and when, that it goes where the
//! download goes, and that nothing is lost where it cannot be.

use super::*;

#[path = "names.rs"]
mod names;

const HIDDEN: &str = ".bolttorrent-parts";

/// The files left out are b, as `Case` has it, and the ends of it lie among the torrent's files.
async fn new_download() -> Case {
    let mut case = Case::new(|w| leftover(w, LEFT)).await;
    case.folder = case.w.root().join("dl").join(HIDDEN);
    case
}

impl Case {
    async fn choose(&self, files: &[usize]) {
        self.w.engine().set_only_files(&self.w.hash, files.to_vec()).await.unwrap();
        self.round().await;
    }

    /// The parts are beside the download.
    async fn put_beside(&self) {
        self.sh().parts_due(&self.w.hash);
        self.round().await;
        assert_eq!(fs::read(self.part()).unwrap(), self.ends());
    }

    /// The list is as a version before this left it: nothing of its parts, and no choice.
    async fn is_an_old_one(&self) {
        self.sh().edit_seed(&self.w.hash, |s| {
            s.parts = None;
            Ok(())
        })
        .await
        .unwrap();
        assert_eq!(self.sh().parts_choice(), (PartsIn::Beside, false));
    }

    fn told(&self) -> Option<PathBuf> {
        self.w.seed().parts.filter(|p| !p.files.is_empty()).map(|p| p.folder)
    }

    async fn whole(&self) {
        self.w.sound(&HAVE, &["a.bin", "c.bin"]).await;
    }

    /// The other place the download moves to, with the folder that is beside it there.
    fn goes_to(&mut self) -> PathBuf {
        let to = self.w.root().join("dl").join("Two");
        self.folder = to.join(HIDDEN);
        to
    }
}

/// A download that is new gets the folder without a word from anybody, and only once there is something for it. It is
/// gone with the last part in it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn it_comes_with_the_first_part_and_goes_with_the_last() {
    let mut case = new_download().await;
    let seed = case.w.seed();
    let marked = Parts { folder: case.folder.clone(), files: BTreeMap::new(), ..Parts::default() };
    assert_eq!(seed.parts.map(|p| Parts { drive: None, ..p }), Some(marked), "every file was chosen when it was added");
    case.round().await;
    assert!(!case.folder.exists(), "nobody asked for it yet");
    case.put_beside().await;
    assert_eq!(tree(&case.w.home()), ["a.bin", "c.bin"]);
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt as _;
        assert_eq!(fs::metadata(&case.folder).unwrap().file_attributes() & 2, 2, "hidden");
    }
    case.whole().await;
    case.w.reopen().await;
    case.whole().await;
    assert_eq!(case.sh().parts_gone(), None);

    case.w.engine().set_only_files(&case.w.hash, vec![0, 1, 2]).await.unwrap();
    assert_eq!(case.w.have().await, HAVE);
    assert!(!case.folder.exists() && case.b().exists());
    case.w.close().await;
}

/// The update rearranges nothing that was in the list: no look, no move. When the person changes the option, it does.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn what_was_in_the_list_waits_for_a_word() {
    let mut case = new_download().await;
    case.is_an_old_one().await;
    case.w.reopen().await;
    let before = tree(&case.w.root().join("dl"));
    for _ in 0..2 {
        case.round().await;
    }
    // Nor when its files are chosen and left out again.
    case.choose(&[0]).await;
    case.choose(&[0, 2]).await;
    assert_eq!((tree(&case.w.root().join("dl")), case.w.seed().parts), (before.clone(), None));

    case.w.engine().set_parts_in(PartsIn::Among).await.unwrap();
    case.round().await;
    assert_eq!(tree(&case.w.root().join("dl")), before);
    case.w.engine().set_parts_in(PartsIn::Beside).await.unwrap();
    case.round().await;
    assert_eq!(fs::read(case.part()).unwrap(), case.ends());
    case.whole().await;
    case.w.close().await;
}

/// The choice is taken back before anything came of it: it is as if nobody had chosen, and what was in the list stays as
/// it was.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_choice_taken_back_is_none() {
    let mut case = new_download().await;
    case.is_an_old_one().await;
    case.w.reopen().await;
    let before = tree(&case.w.root().join("dl"));
    for place in [PartsIn::Among, PartsIn::Beside] {
        case.w.engine().set_parts_in(place).await.unwrap();
        case.w.engine().set_parts_in(None).await.unwrap();
        assert_eq!(case.sh().parts_choice(), (PartsIn::Beside, false));
        for _ in 0..2 {
            case.round().await;
        }
        assert_eq!((tree(&case.w.root().join("dl")), case.w.seed().parts), (before.clone(), None));
    }
    let text = serde_json::to_value(&case.sh().store.lock().settings).unwrap();
    assert!(text.get("parts_place").is_none() && text.get("parts_folder").is_none());
    case.w.close().await;
}

/// A folder of the person's own stays theirs over the update. From there the parts go beside the download when the
/// person says so, and back.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn from_a_folder_of_ones_own_and_back() {
    let mut case = new_download().await;
    let own = case.w.root().join("dl").join("Parts");
    case.is_an_old_one().await;
    case.turn_on(&own).await;
    case.w.reopen().await;
    case.round().await;
    let there = own.join(&case.w.hash).join("1.part");
    assert!(there.exists() && !case.folder.exists());
    case.w.engine().set_parts_in(PartsIn::Beside).await.unwrap();
    case.round().await;
    assert_eq!(fs::read(case.part()).unwrap(), case.ends());
    assert!(!there.exists() && own.is_dir(), "the person's folder is not removed");
    case.whole().await;
    case.turn_on(&own).await;
    assert!(there.exists() && !case.folder.exists());
    case.whole().await;
    case.w.close().await;
}

/// The parts go along with the files in the move itself, whatever the option says now. The old folder is gone.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_move_takes_the_parts_along() {
    for among in [false, true] {
        let mut case = new_download().await;
        case.put_beside().await;
        let old = case.folder.clone();
        if among {
            case.w.engine().set_parts_in(PartsIn::Among).await.unwrap();
        }
        let to = case.goes_to();
        case.w.engine().move_storage(&case.w.hash, to.clone()).await.unwrap();
        // At once, not with the next round.
        assert_eq!(fs::read(case.part()).unwrap(), case.ends());
        assert_eq!(case.told(), Some(case.folder.clone()));
        assert!(!old.exists());
        assert_eq!(tree(&to.join("Pack")), ["a.bin", "c.bin"]);
        case.whole().await;
        case.w.close().await;
    }
}

/// Issue #178: every file is left out while the parts of one lie beside. They stay, go along when it is moved, over a start
/// too, and are there when files are chosen again; b comes out of them.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn parts_outlast_a_time_without_files() {
    for with_b in [false, true] {
        let mut case = new_download().await;
        case.put_beside().await;
        let (old, hash) = (case.folder.clone(), case.w.hash.clone());
        case.w.engine().set_only_files(&hash, vec![]).await.unwrap();
        for _ in 0..2 {
            case.sh().parts_round().await;
        }
        assert_eq!(fs::read(case.part()).unwrap(), case.ends());
        let to = case.goes_to();
        case.w.engine().move_storage(&hash, to.clone()).await.unwrap();
        assert_eq!(fs::read(case.part()).unwrap(), case.ends());
        assert!(!old.exists() && case.told() == Some(case.folder.clone()));
        case.w.close().await;
        case.w.open().await;
        case.sh().parts_round().await;
        assert!(case.sh().parts.due.lock().is_empty(), "nothing waits for it");
        assert_eq!(tree(&to.join("Pack")), ["a.bin", "c.bin"]);

        let files = if with_b { vec![0, 1, 2] } else { vec![0, 2] };
        case.w.engine().set_only_files(&hash, files).await.unwrap();
        assert_eq!(case.w.have().await, HAVE, "nothing was lost");
        if with_b {
            let b = fs::read(to.join("Pack").join("b.bin")).unwrap();
            assert_eq!([&b[..HEAD], &b[40_000 - TAIL..]].concat(), case.ends());
            assert!(!case.folder.exists());
        } else {
            case.whole().await;
        }
        case.w.close().await;
    }
}

/// Removed while none of its files is chosen, with its files or without: the hidden folder goes.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn removed_without_files_its_parts_go() {
    for with_files in [false, true] {
        let mut case = new_download().await;
        case.put_beside().await;
        case.w.engine().set_only_files(&case.w.hash, vec![]).await.unwrap();
        case.w.engine().remove(&case.w.hash, with_files).await.unwrap();
        for _ in 0..400 {
            if !case.folder.exists() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        assert!(!case.folder.exists() && case.w.home().exists() != with_files);
        case.w.close().await;
    }
}

/// Issue #181: the list of disk jobs says where the parts really go, in a move and in a round by itself.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_job_names_the_place_beside() {
    let mut case = new_download().await;
    let (engine, hash) = (case.w.engine().clone(), case.w.hash.clone());
    let seen = Arc::new(Mutex::new(Vec::new()));
    let told = seen.clone();
    LOOKS.lock().push((
        hash.clone(),
        Arc::new(move |at| {
            if at == At::Written {
                let jobs = engine.disk_jobs().into_iter().filter(|j| j.kind == crate::JobKind::MovingParts);
                told.lock().extend(jobs.map(|j| (j.folder.unwrap(), j.to.unwrap())));
            }
            false
        }),
    ));
    case.put_beside().await;
    let first = case.folder.clone();
    let to = case.goes_to();
    case.w.engine().move_storage(&hash, to).await.unwrap();
    LOOKS.lock().retain(|(h, _)| *h != hash);
    assert_eq!(*seen.lock(), [(case.w.home(), first.clone()), (first, case.folder.clone())]);
    assert!(case.w.engine().disk_jobs().iter().all(|j| j.kind != crate::JobKind::MovingParts));
    case.w.close().await;
}

/// The power goes when the files are moved and the parts are written there, or when the list names them already: the
/// old ones count until then, and after the next start and a round they are all in the new place.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_power_cut_in_the_middle_of_a_move() {
    for until in [At::Written, At::Listed] {
        let mut case = new_download().await;
        case.put_beside().await;
        let (hash, root, old) = (case.w.hash.clone(), case.w.root().to_owned(), case.folder.clone());
        LOOKS.lock().push((
            hash.clone(),
            Arc::new(move |at| {
                if at == until {
                    for part in ["state", "dl"] {
                        copy_all(&root.join(part), &root.join("cut").join(part));
                    }
                }
                false
            }),
        ));
        let to = case.goes_to();
        case.w.engine().move_storage(&hash, to).await.unwrap();
        LOOKS.lock().retain(|(h, _)| *h != hash);
        case.w.power_cut().await;
        let of_old = old.join(&hash).join("1.part");
        assert!(case.part().exists() && of_old.exists(), "{until:?}: both are there");
        case.w.engine_again();
        // What was copied by a copy of the disk has other stamps: such an old one stays, never the only one.
        let named = case.told().unwrap().join(&hash).join("1.part");
        assert_eq!(fs::read(named).unwrap(), case.ends(), "{until:?}");
        case.w.open().await;
        assert_eq!(case.w.have().await, HAVE, "{until:?}");
        case.round().await;
        assert_eq!(case.told(), Some(case.folder.clone()), "{until:?}");
        assert_eq!(fs::read(case.part()).unwrap(), case.ends());
        case.whole().await;
        case.w.close().await;
    }
}

/// Where the download goes a file has the folder's name, or something is in the way of its parts, as on a full disk: it
/// moves all the same, and its parts are read where they were.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn parts_that_cannot_go_along_stay_and_count() {
    for in_the_way in [HIDDEN.to_owned(), format!("{HIDDEN}/hash")] {
        let mut case = new_download().await;
        case.put_beside().await;
        let old = case.folder.clone();
        let to = case.goes_to();
        let file = to.join(in_the_way.replace("hash", &case.w.hash));
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, b"mine").unwrap();
        case.w.engine().move_storage(&case.w.hash, to).await.unwrap();
        case.round().await;
        assert_eq!(case.told(), Some(old.clone()));
        case.whole().await;
        assert_eq!(fs::read(&file).unwrap(), b"mine");
        // Not again and again in this run, but after the next start.
        assert!(case.sh().parts.refused.lock().contains_key(&case.w.hash));
        fs::remove_file(&file).unwrap();
        case.w.reopen().await;
        case.round().await;
        assert_eq!(fs::read(case.part()).unwrap(), case.ends());
        assert!(!old.exists());
        case.whole().await;
        case.w.close().await;
    }
}

/// An unfinished download went where its parts cannot follow, and then the old hidden folder is deleted. Nothing is left to
/// wait for: the parts are among the files, and the pieces are asked for again. It is not called complete without a chosen
/// file's last bytes.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn parts_lost_behind_a_move_are_downloaded_again() {
    let mut case = new_download().await;
    case.put_beside().await;
    case.w.close().await;
    // The end of a, in the piece it shares with b, has not come yet.
    let mut a = case.w.data("a.bin").to_vec();
    a[4000..].fill(0);
    fs::write(case.w.home().join("a.bin"), a).unwrap();
    case.w.open().await;
    case.w.engine().recheck(&case.w.hash).await.unwrap();
    case.w.settle().await;
    case.sh().edit_seed(&case.w.hash, |s| {
        s.finished_unix = None;
        Ok(())
    })
    .await
    .unwrap();
    let (old, to) = (case.folder.clone(), case.goes_to());
    fs::create_dir_all(&to).unwrap();
    fs::write(to.join(HIDDEN), b"mine").unwrap();
    case.w.engine().move_storage(&case.w.hash, to.clone()).await.unwrap();
    case.round().await;
    assert_eq!(case.told(), Some(old.clone()), "there they are read");
    case.w.close().await;
    fs::remove_dir_all(&old).unwrap();
    case.w.open().await;
    for _ in 0..3 {
        case.round().await;
    }
    assert_eq!(case.told(), None);
    assert!(case.sh().no_place_for(&case.w.seed()).is_empty());
    assert_eq!(case.w.have().await, [false, false, false, true]);
    assert!(!case.w.settle().await.stats().finished, "a is not whole");
    assert_eq!((case.w.seed().finished_unix, fs::read(to.join(HIDDEN)).unwrap()), (None, b"mine".to_vec()));
    case.w.close().await;
}

/// The name is taken by a file, or by a link to a folder of somebody's: nothing goes there or through it, and the
/// download does without. The same when it happens to one that has its parts there already.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_name_that_is_taken_is_left_alone() {
    for link in [false, true] {
        let mut case = new_download().await;
        let theirs = case.w.root().join("theirs");
        fs::create_dir_all(&theirs).unwrap();
        let take = |at: &Path| match link {
            true => crate::disk::link_folder(at, &theirs),
            false => fs::write(at, b"mine").unwrap(),
        };
        take(&case.folder);
        case.sh().parts_due(&case.w.hash);
        case.round().await;
        assert_eq!(tree(&case.w.home()), ["a.bin", LEFT, "c.bin"]);
        assert_eq!((case.told(), tree(&theirs)), (None, vec![]));
        case.whole().await;
        // It is free, and taken again when the parts are in it.
        match link && cfg!(windows) {
            true => fs::remove_dir(&case.folder).unwrap(),
            false => fs::remove_file(&case.folder).unwrap(),
        }
        case.sh().parts.look_again();
        case.put_beside().await;
        case.w.reopen().await;
        let away = case.w.root().join("away");
        fs::rename(&case.folder, &away).unwrap();
        take(&case.folder);
        case.round().await;
        assert_eq!((case.told(), tree(&theirs)), (None, vec![]), "{link}");
        case.w.reopen().await;
        // Its chosen files are whole whatever became of the parts.
        for name in ["a.bin", "c.bin"] {
            assert!(fs::read(case.w.home().join(name)).unwrap() == case.w.data(name));
        }
        assert!(case.w.settle().await.stats().finished && case.sh().seed_errors.lock().is_empty());
        assert!(away.join(&case.w.hash).join("1.part").exists());
        case.w.close().await;
    }
}

/// A link in the place of the folder leads to the parts themselves, put on another drive say. They are read once and
/// lie among the files from then on; what is behind the link stays.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn parts_behind_a_link_come_back_among_the_files() {
    let mut case = new_download().await;
    case.put_beside().await;
    case.w.reopen().await;
    let away = case.w.root().join("away");
    fs::rename(&case.folder, &away).unwrap();
    crate::disk::link_folder(&case.folder, &away);
    case.round().await;
    assert_eq!(case.told(), None);
    let b = fs::read(case.b()).unwrap();
    assert_eq!([&b[..HEAD], &b[40_000 - TAIL..]].concat(), case.ends());
    assert!(away.join(&case.w.hash).join("1.part").exists());
    case.w.have_in_time(&HAVE).await;
    case.w.close().await;
}

/// Somebody deletes the folder. Nobody is told of a missing folder: the pieces it had a part of are wanted again, and
/// the download stays complete.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_folder_somebody_deletes_is_made_again() {
    let mut case = new_download().await;
    case.put_beside().await;
    case.w.reopen().await;
    case.round().await;
    fs::remove_dir_all(&case.folder).unwrap();
    case.round().await;
    assert_eq!(case.w.have().await, [false, false, false, true]);
    assert_eq!((case.sh().parts_gone(), case.told()), (None, Some(case.folder.clone())));
    assert!(case.sh().no_place_for(&case.w.seed()).is_empty(), "they may come again");
    assert!(case.w.settle().await.stats().finished);
    case.w.close().await;
}

/// Somebody deletes the folder, and a neighbour has it made again before anybody looks: the pieces are missed all the same.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_neighbour_does_not_hide_that_it_was_deleted() {
    let mut case = new_download().await;
    case.put_beside().await;
    case.w.reopen().await;
    case.round().await;
    fs::remove_dir_all(&case.folder).unwrap();
    crate::disk::make_parts_dir(&case.folder.join("c".repeat(40))).unwrap();
    case.round().await;
    let now = [false, false, false, true];
    assert_eq!((case.w.true_pieces().as_slice(), case.w.have().await.as_slice()), (&now[..], &now[..]));
    // Once: it does not leave its session again and again for that.
    assert!(case.sh().parts.again.lock().is_empty());
    case.round().await;
    assert!(case.w.settle().await.stats().finished);
    case.w.close().await;
}

/// Nobody may write into the folder: the system's own mount point.
fn deny(dir: &Path, on: bool) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        let args = if on { ["/deny", "*S-1-1-0:(WD,AD)"] } else { ["/remove:d", "*S-1-1-0"] };
        let done = std::process::Command::new("icacls").arg(dir).args(args).creation_flags(0x0800_0000).output();
        assert!(done.unwrap().status.success());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        fs::set_permissions(dir, fs::Permissions::from_mode(if on { 0o555 } else { 0o755 })).unwrap();
    }
}

/// A drive mounted on a folder, which stays there empty when it is unplugged.
struct Drive {
    at: PathBuf,
    away: PathBuf,
}

impl Drive {
    fn on(at: PathBuf) -> Self {
        crate::disk::MOUNTS.lock().push((at.clone(), true));
        Self { away: at.with_extension("away"), at }
    }

    fn unplug(&self) {
        fs::rename(&self.at, &self.away).unwrap();
        fs::create_dir(&self.at).unwrap();
        deny(&self.at, true);
        self.is_there(false);
    }

    fn plug_in(&self) {
        deny(&self.at, false);
        fs::remove_dir_all(&self.at).unwrap();
        fs::rename(&self.away, &self.at).unwrap();
        self.is_there(true);
    }

    fn is_there(&self, now: bool) {
        crate::disk::MOUNTS.lock().iter_mut().filter(|(d, _)| *d == self.at).for_each(|m| m.1 = now);
    }
}

impl Drop for Drive {
    fn drop(&mut self) {
        crate::disk::MOUNTS.lock().retain(|(d, _)| *d != self.at);
    }
}

/// The drive of a download is unplugged, while it runs or before the program starts. Nothing is decided without it: its
/// parts stay in the list, and every piece is there when it is back.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unplugged_drive_costs_no_parts() {
    for running in [true, false] {
        let mut case = new_download().await;
        let drive = Drive::on(case.w.root().join("dl"));
        case.put_beside().await;
        case.w.reopen().await;
        if running {
            let handle = case.w.settle().await;
            for _ in 0..200 {
                if handle.live().is_some() {
                    break;
                }
                case.w.tick().await;
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            let _ = handle.live().expect("it runs").on_fatal_error(anyhow!("error writing: device not configured"));
            drive.unplug();
        } else {
            case.w.close().await;
            drive.unplug();
            case.w.open().await;
        }
        for _ in 0..3 {
            case.sh().parts.due.lock().insert(case.w.hash.clone(), None);
            case.sh().parts_round().await;
            // Asked for by hand, it is still nothing to decide.
            case.sh().leave_beside(&case.w.hash).await;
        }
        assert_eq!(case.told(), Some(case.folder.clone()), "running: {running}");
        assert_eq!(tree(&drive.at), [""; 0], "nothing is made on the system's drive");
        assert_eq!(case.sh().parts_gone(), None, "the download itself says that its drive is away");
        case.w.close().await;
        drive.plug_in();
        case.w.open().await;
        case.round().await;
        assert_eq!(fs::read(case.part()).unwrap(), case.ends());
        case.whole().await;
        case.w.close().await;
    }
}

/// The download is elsewhere and its parts could not go along; then the drive they are on is unplugged. The window says
/// so, and when it is back the pieces are.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn parts_left_on_an_unplugged_drive_are_told_of() {
    let mut case = new_download().await;
    let drive = Drive::on(case.w.root().join("dl"));
    case.put_beside().await;
    let to = case.w.root().join("elsewhere");
    fs::create_dir_all(&to).unwrap();
    fs::write(to.join(HIDDEN), b"mine").unwrap();
    case.w.engine().move_storage(&case.w.hash, to).await.unwrap();
    case.w.close().await;
    drive.unplug();
    case.w.open().await;
    let gone = [false, false, false, true];
    for _ in 0..2 {
        case.round().await;
        assert_eq!(case.w.have().await, gone);
        assert_eq!(case.told(), Some(case.folder.clone()));
        let said = case.sh().parts_gone().unwrap();
        assert_eq!((said.folder, said.torrents, said.pieces), (case.folder.clone(), 1, 2));
    }
    drive.plug_in();
    case.round().await;
    case.round().await;
    case.w.have_in_time(&HAVE).await;
    assert_eq!(case.sh().parts_gone(), None);
    assert_eq!(fs::read(case.part()).unwrap(), case.ends());
    case.w.close().await;
}

/// A part that is there and cannot be read now is not dropped from the list, neither on the way among the files nor on the
/// way to another folder.
#[cfg(windows)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_part_that_cannot_be_read_stays_in_the_list() {
    use std::os::windows::fs::OpenOptionsExt as _;
    let mut case = new_download().await;
    case.put_beside().await;
    case.w.close().await;
    let held = fs::OpenOptions::new().read(true).share_mode(0).open(case.part()).unwrap();
    case.w.open().await;
    case.sh().leave_beside(&case.w.hash).await;
    assert_eq!(case.told(), Some(case.folder.clone()));
    case.w.engine().set_parts_in(PartsIn::Folder(case.w.root().join("own"))).await.unwrap();
    case.round().await;
    assert_eq!(case.told(), Some(case.folder.clone()));
    drop(held);
    assert_eq!(fs::read(case.part()).unwrap(), case.ends());
    case.w.close().await;
}

/// The folder of a download that goes into its session is on a drive that takes its time: the rest of the program goes on.
#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn going_into_the_session_holds_up_nobody() {
    let mut case = new_download().await;
    case.put_beside().await;
    case.w.reopen().await;
    fs::remove_dir_all(&case.folder).unwrap();
    let (held, is_held) = std::sync::mpsc::channel();
    let (release, is_over) = std::sync::mpsc::channel::<()>();
    let folder = case.folder.clone();
    // It answers after 8 seconds by itself: with the only worker waiting for it no timer runs either.
    let slow = std::thread::spawn(move || {
        crate::disk::with_folder(&folder, || {
            held.send(()).unwrap();
            is_over.recv_timeout(Duration::from_secs(8)).is_ok()
        })
    });
    is_held.recv().unwrap();
    let (sh, hash) = (case.sh().clone(), case.w.hash.clone());
    let comes = tokio::spawn(async move { sh.attach_anew(&hash).await });
    for _ in 0..15 {
        tokio::time::sleep(Duration::from_millis(200)).await;
        tokio::spawn(async {}).await.unwrap();
    }
    let is_waiting = !comes.is_finished();
    let _ = release.send(());
    assert!(slow.join().unwrap(), "nothing went on before the drive answered");
    assert!(comes.await.unwrap() && is_waiting);
    case.w.close().await;
}

/// A download stops with an error of its drive.
async fn stop_with_an_error(case: &Case) {
    let handle = case.w.settle().await;
    for _ in 0..200 {
        if let Some(live) = handle.live() {
            let _ = live.on_fatal_error(anyhow!("error writing: device not configured"));
            break;
        }
        case.w.tick().await;
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    for _ in 0..200 {
        if matches!(handle.stats().state, TorrentStatsState::Error) {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("it did not stop");
}

/// The folder things are saved in is a link to another drive, and that drive is away: the link leads nowhere. That is no
/// folder somebody deleted.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_save_folder_behind_a_link_to_a_drive_that_is_away() {
    let mut case = new_download().await;
    case.w.close().await;
    let (dl, usb, away) = (case.w.root().join("dl"), case.w.root().join("usb"), case.w.root().join("usb-away"));
    fs::rename(&dl, &usb).unwrap();
    crate::disk::link_folder(&dl, &usb);
    case.w.open().await;
    case.put_beside().await;
    case.w.reopen().await;
    stop_with_an_error(&case).await;
    fs::rename(&usb, &away).unwrap();
    for _ in 0..2 {
        case.sh().parts_round().await;
        case.sh().leave_beside(&case.w.hash).await;
    }
    assert_eq!(case.told(), Some(case.folder.clone()));
    case.w.close().await;
    fs::rename(&away, &usb).unwrap();
    case.w.open().await;
    case.round().await;
    assert_eq!(fs::read(case.part()).unwrap(), case.ends());
    case.whole().await;
    case.w.close().await;
}

/// The same when the link leads to where the drive is mounted: that folder is there without it, and empty.
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_save_folder_that_is_a_link_to_a_mount() {
    let mut case = new_download().await;
    case.w.close().await;
    let (dl, usb) = (case.w.root().join("dl"), case.w.root().canonicalize().unwrap().join("usb"));
    fs::rename(&dl, &usb).unwrap();
    crate::disk::link_folder(&dl, &usb);
    let drive = Drive::on(usb);
    case.w.open().await;
    case.put_beside().await;
    case.w.reopen().await;
    stop_with_an_error(&case).await;
    drive.unplug();
    for _ in 0..2 {
        case.sh().parts_round().await;
        case.sh().leave_beside(&case.w.hash).await;
    }
    assert_eq!(case.told(), Some(case.folder.clone()));
    case.w.close().await;
    drive.plug_in();
    case.w.open().await;
    case.round().await;
    case.whole().await;
    case.w.close().await;
}

/// What a drive was mounted on is a plain folder now, with everything in it: a dataset became a folder, or the disk was
/// copied. Its files say that it is there, whatever is mounted.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_mount_that_is_a_plain_folder_now() {
    for among_the_files in [false, true] {
        let mut case = new_download().await;
        let drive = Drive::on(case.w.root().join("dl"));
        if !among_the_files {
            case.put_beside().await;
        }
        case.w.reopen().await;
        assert_eq!(case.w.seed().drive.as_deref(), Some(&*drive.at));
        case.w.close().await;
        drive.is_there(false);
        case.w.open().await;
        if among_the_files {
            // They are brought in line there too.
            case.put_beside().await;
            case.whole().await;
        }
        let old = case.folder.clone();
        let to = case.w.root().join("elsewhere");
        case.folder = to.join(HIDDEN);
        case.w.engine().move_storage(&case.w.hash, to).await.unwrap();
        case.round().await;
        assert_eq!(case.told(), Some(case.folder.clone()));
        assert_eq!(fs::read(case.part()).unwrap(), case.ends());
        assert!(!old.exists() && case.sh().parts_gone().is_none());
        case.whole().await;
        case.w.close().await;
    }
}

/// The person renamed the folder things are saved in while a download stood with an error. It is not made again for the
/// hidden one, and the list keeps the parts: the person may show where it is now, or name it back.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_renamed_save_folder_is_not_made_again() {
    let mut case = new_download().await;
    case.put_beside().await;
    case.w.reopen().await;
    stop_with_an_error(&case).await;
    let (dl, films) = (case.w.root().join("dl"), case.w.root().join("films"));
    fs::rename(&dl, &films).unwrap();
    for _ in 0..2 {
        case.sh().parts_round().await;
    }
    assert!(!dl.exists(), "{:?}", tree(&dl));
    assert!(crate::disk::make_parts_folder(&case.folder).is_err() && !dl.exists());
    assert_eq!(case.told(), Some(case.folder.clone()));
    case.w.close().await;
    fs::rename(&films, &dl).unwrap();
    case.w.open().await;
    case.round().await;
    assert_eq!(fs::read(case.part()).unwrap(), case.ends());
    case.whole().await;
    case.w.close().await;
}

/// A slow drive with many folders: what it answered in time counts, and the next look begins with the rest.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_drive_with_many_folders_is_asked_in_turns() {
    let mut case = new_download().await;
    let many = case.w.root().join("many");
    crate::disk::MORE_DRIVES.lock().push(many.clone());
    let folders: Vec<PathBuf> = (0..60).map(|i| many.join(i.to_string())).collect();
    let mut seen = HashSet::new();
    for _ in 0..6 {
        let slow = |_: &Path| std::thread::sleep(Duration::from_millis(100));
        let got = case.sh().ask_drives(look::Ask::Folders, folders.clone(), slow).await;
        assert!(!got.is_empty() && got.len() < 60, "{} answers", got.len());
        assert!(!case.sh().is_silent(&many), "it answers");
        seen.extend(got.into_iter().map(|(folder, ())| folder));
    }
    assert_eq!(seen.len(), 60);
    // One that hangs after some answers: those count too.
    let asked = AtomicU32::new(0);
    let (release, is_over) = std::sync::mpsc::channel::<()>();
    let is_over = Mutex::new(is_over);
    let ask = move |_: &Path| {
        if asked.fetch_add(1, Ordering::Relaxed) == 7 {
            let _ = is_over.lock().recv();
        }
    };
    assert_eq!(case.sh().ask_drives(look::Ask::Beside, folders, ask).await.len(), 7);
    assert!(case.sh().is_silent(&many));
    drop(release);
    crate::disk::MORE_DRIVES.lock().retain(|d| *d != many);
    case.w.close().await;
}

/// The names Windows takes only in a form of their own, from 260 letters on.
#[cfg(windows)]
#[test]
fn a_long_path_is_hidden_too() {
    use std::os::windows::fs::MetadataExt as _;
    let dir = tempfile::tempdir().unwrap();
    let base = (0..5).fold(dir.path().to_owned(), |p, i| p.join(format!("{i}{}", "d".repeat(60))));
    fs::create_dir_all(&base).unwrap();
    let folder = crate::disk::parts_beside(&base);
    crate::disk::make_parts_folder(&folder).unwrap();
    assert_eq!(fs::metadata(&folder).unwrap().file_attributes() & 2, 2);
}

/// A torrent of a copy does not come into the place of the parts of others.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_copy_puts_nothing_where_parts_are() {
    let mut case = new_download().await;
    let torrent = fs::read(case.w.seed().torrent_file).unwrap();
    let there = tempfile::tempdir().unwrap();
    let engine = offline(there.path());
    let own = there.path().join("own");
    engine.set_parts_in(PartsIn::Folder(own.clone())).await.unwrap();
    for folder in [there.path().join("dl").join(HIDDEN).join("Pack"), own.join("a".repeat(40))] {
        let seed = Seed { folder: folder.clone(), parts: None, ..case.w.seed() };
        let done = engine.restore(vec![carry::Returning::new(seed, torrent.clone()).unwrap()]).await.unwrap();
        assert!(done.added.is_empty() && done.failed.len() == 1, "{folder:?}: {done:?}");
        // Nor does it go there when it is finished.
        let seed = Seed { folder: there.path().join("dl").join("Pack"), final_folder: Some(folder.clone()), parts: None, ..case.w.seed() };
        let done = engine.restore(vec![carry::Returning::new(seed, torrent.clone()).unwrap()]).await.unwrap();
        assert!(done.added.is_empty() && done.failed.len() == 1, "{folder:?}: {done:?}");
    }
    engine.shutdown().await;
    case.w.close().await;
}

/// The save folder is a link on a partition of its own, as `/home` may be, to a drive whose mount point stays without it,
/// empty. It is the drive behind the link that counts.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_link_on_a_mounted_drive_to_another_one() {
    let mut case = new_download().await;
    case.w.close().await;
    let (dl, usb) = (case.w.root().join("dl"), case.w.root().canonicalize().unwrap().join("usb"));
    fs::rename(&dl, &usb).unwrap();
    crate::disk::link_folder(&dl, &usb);
    let drive = Drive::on(usb);
    let home = Drive::on(case.w.root().to_owned());
    case.w.open().await;
    case.put_beside().await;
    case.w.reopen().await;
    stop_with_an_error(&case).await;
    drive.unplug();
    for _ in 0..2 {
        case.sh().parts_round().await;
        case.sh().leave_beside(&case.w.hash).await;
    }
    assert_eq!(case.told(), Some(case.folder.clone()));
    case.w.close().await;
    drive.plug_in();
    case.w.open().await;
    case.round().await;
    assert_eq!(fs::read(case.part()).unwrap(), case.ends());
    case.whole().await;
    case.w.close().await;
    drop(home);
}

/// The other way round: the drive with the link goes, and the one the parts are on stays.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_drive_with_the_link_goes() {
    let mut case = new_download().await;
    let root = case.w.root().canonicalize().unwrap();
    let (first, usb) = (case.w.root().join("first"), root.join("usb"));
    fs::create_dir_all(&first).unwrap();
    fs::create_dir_all(&usb).unwrap();
    let to = first.join("films");
    crate::disk::link_folder(&to, &usb);
    let (first, _usb) = (Drive::on(first), Drive::on(usb));
    case.folder = to.join(HIDDEN);
    case.w.engine().move_storage(&case.w.hash, to).await.unwrap();
    case.put_beside().await;
    case.w.reopen().await;
    stop_with_an_error(&case).await;
    first.unplug();
    for _ in 0..2 {
        case.sh().parts_round().await;
        case.sh().leave_beside(&case.w.hash).await;
    }
    assert_eq!(case.told(), Some(case.folder.clone()));
    case.w.close().await;
    first.plug_in();
    case.w.open().await;
    case.round().await;
    case.whole().await;
    case.w.close().await;
}

/// Between two looks at every folder there are eleven at next to none: what is behind waits for its turn all the same, as
/// long as it is in use.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn folders_that_are_behind_keep_their_turn() {
    let mut case = new_download().await;
    let many = case.w.root().join("many");
    crate::disk::MORE_DRIVES.lock().push(many.clone());
    let folders: Vec<PathBuf> = (0..100).map(|i| many.join(i.to_string())).collect();
    let mut seen = HashSet::new();
    // Seven looks are enough where a tenth of a second is one; without the turns no number of them is.
    for _ in 0..40 {
        if seen.len() == 100 {
            break;
        }
        let slow = |_: &Path| std::thread::sleep(Duration::from_millis(100));
        seen.extend(case.sh().ask_drives(look::Ask::Folders, folders.clone(), slow).await.into_iter().map(|(f, ())| f));
        // It has its answer then, and gives its turn to the others.
        let one = case.sh().ask_drives(look::Ask::Folders, [folders[0].clone()], |_| ()).await;
        seen.extend(one.into_iter().map(|(f, ())| f));
    }
    assert_eq!(seen.len(), 100);
    assert!(!case.sh().parts.behind.lock().is_empty());
    case.sh().parts_round().await;
    assert!(case.sh().parts.behind.lock().values().all(Vec::is_empty), "nobody uses them");
    crate::disk::MORE_DRIVES.lock().retain(|d| *d != many);
    case.w.close().await;
}

/// Nor does a file of it have the very path of a small one, in a torrent without a folder of its own. Other names of ours
/// stay as they were in the copy.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_copy_has_no_file_in_the_place_of_a_small_one() {
    let mut case = new_download().await;
    let there = tempfile::tempdir().unwrap();
    let engine = offline(there.path());
    let odd = ".bolttorrent-partz";
    for (inner, is_taken) in [(case.w.hash.as_str(), false), ("notes", true)] {
        let source = case.w.root().join(format!("evil-{is_taken}")).join("Evil");
        fs::create_dir_all(source.join(odd).join(inner)).unwrap();
        fs::write(source.join(odd).join(inner).join("1.part"), vec![9; 20_000]).unwrap();
        fs::write(source.join("z.bin"), vec![8; 20_000]).unwrap();
        let options = librqbit::CreateTorrentOptions { piece_length: Some(16384), ..Default::default() };
        let made = librqbit::create_torrent(&source, options, &BlockingSpawner::new(2)).await.unwrap();
        let mut bytes = made.as_bytes().unwrap().to_vec();
        let at = bytes.windows(odd.len()).position(|w| w == odd.as_bytes()).unwrap();
        bytes[at..at + odd.len()].copy_from_slice(HIDDEN.as_bytes());
        let seed = Seed {
            info_hash: Metainfo::parse(&bytes).unwrap().info_hash,
            name: "Evil".into(),
            folder: there.path().join(format!("dl-{is_taken}")),
            root: Some(crate::adding::Root::None),
            parts: None,
            only_files: None,
            ..case.w.seed()
        };
        let done = engine.restore(vec![carry::Returning::new(seed, bytes).unwrap()]).await.unwrap();
        assert_eq!((done.added.len(), done.failed.len()), if is_taken { (1, 0) } else { (0, 1) }, "{done:?}");
    }
    engine.shutdown().await;
    case.w.close().await;
}

/// The link to a drive became a real folder with everything in it, and the drive is gone for good. The next start sees
/// where the download is now, also when the hidden folder did not come along.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_link_that_became_a_folder() {
    for with_parts in [true, false] {
        let mut case = new_download().await;
        case.w.close().await;
        let (dl, usb) = (case.w.root().join("dl"), case.w.root().canonicalize().unwrap().join("usb"));
        fs::rename(&dl, &usb).unwrap();
        crate::disk::link_folder(&dl, &usb);
        let drive = Drive::on(usb.clone());
        case.w.open().await;
        case.put_beside().await;
        assert_eq!(case.w.seed().parts.unwrap().drive, Some(usb.clone()));
        case.w.close().await;
        if cfg!(windows) { fs::remove_dir(&dl) } else { fs::remove_file(&dl) }.unwrap();
        fs::rename(&usb, &dl).unwrap();
        if !with_parts {
            fs::remove_dir_all(&case.folder).unwrap();
        }
        drive.is_there(false);
        case.w.open().await;
        case.round().await;
        assert_ne!(case.w.seed().parts.unwrap().drive, Some(usb));
        let have = if with_parts { HAVE } else { [false, false, false, true] };
        assert_eq!(case.w.have().await, have);
        let to = case.w.root().join("elsewhere");
        case.folder = to.join(HIDDEN);
        case.w.engine().move_storage(&case.w.hash, to).await.unwrap();
        case.round().await;
        assert_eq!((case.told(), case.sh().parts_gone()), (Some(case.folder.clone()), None));
        assert!(case.sh().no_place_for(&case.w.seed()).is_empty());
        assert_eq!(case.w.have().await, have);
        case.w.close().await;
    }
}

/// Nothing asks a drive again and again: a download that stopped has its folder tried once for that error, and one that
/// cannot be brought in line now is left alone for a while after the look.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_drive_is_not_kept_awake() {
    let mut case = new_download().await;
    case.put_beside().await;
    case.w.reopen().await;
    let (hash, handle) = (case.w.hash.clone(), case.w.settle().await);
    let stop = async || {
        for _ in 0..200 {
            if let Some(live) = handle.live() {
                let _ = live.on_fatal_error(anyhow!("no answer"));
                return;
            }
            case.w.tick().await;
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        panic!("it does not run");
    };
    let used = HashMap::from([(case.folder.clone(), vec![hash.clone()])]);
    let looks = async || {
        let mut writes = 0;
        for _ in 0..4 {
            let at = fs::metadata(&case.folder).unwrap().modified().unwrap();
            tokio::time::sleep(Duration::from_millis(50)).await;
            assert!(case.sh().cannot_be_beside(&used, false).await.is_empty());
            writes += usize::from(fs::metadata(&case.folder).unwrap().modified().unwrap() != at);
        }
        writes
    };
    stop().await;
    assert_eq!(looks().await, 1);
    case.sh().attach_anew(&hash).await;
    assert_eq!(looks().await, 0, "it goes on");
    case.w.close().await;

    // What it chooses changes in the middle of each look.
    let mut case = new_download().await;
    let (hash, seen) = (case.w.hash.clone(), Arc::new(AtomicU32::new(0)));
    let (sh, count, of) = (Arc::downgrade(case.sh()), seen.clone(), hash.clone());
    LOOKS.lock().push((
        hash.clone(),
        Arc::new(move |at| {
            if at == At::Looked {
                let n = count.fetch_add(1, Ordering::Relaxed);
                let sh = sh.upgrade().unwrap();
                sh.store.lock().find_mut(&of).unwrap().incomplete_suffix = Some(format!("!x{n}"));
            }
            false
        }),
    ));
    case.sh().parts_due(&hash);
    for _ in 0..3 {
        case.sh().parts_round().await;
    }
    assert_eq!(seen.load(Ordering::Relaxed), 1);
    case.sh().parts_due(&hash);
    case.sh().parts_round().await;
    assert_eq!(seen.load(Ordering::Relaxed), 2, "asked for, it is looked at at once");
    LOOKS.lock().retain(|(h, _)| *h != hash);
    case.w.close().await;
}

/// A share whose server is gone keeps its answer for minutes: the folders on other drives are looked at all the same, what
/// is on it is asked once and not again, and nothing is concluded about it.
#[allow(clippy::await_holding_lock)] // Nobody who is waited for here takes it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_drive_that_does_not_answer_holds_up_no_other() {
    let mut case = new_download().await;
    case.put_beside().await;
    case.w.reopen().await;
    case.round().await;
    let share = case.w.root().join("share");
    crate::disk::MORE_DRIVES.lock().push(share.clone());
    let answer = Arc::new(Mutex::new(()));
    look::SILENT.lock().push((share.clone(), answer.clone()));
    let is_silent = answer.lock();
    let (gone, there) = (crate::disk::parts_beside(&share), case.folder.clone());
    let used = HashMap::from([(gone.clone(), vec!["f".repeat(40)]), (there.clone(), vec![case.w.hash.clone()])]);
    fs::remove_dir_all(&there).unwrap();
    for _ in 0..2 {
        let began = Instant::now();
        case.sh().watch_folders(&used, true).await;
        assert!(began.elapsed() < Duration::from_secs(20));
        assert!(case.sh().parts.again.lock().contains(&case.w.hash));
        assert!(case.sh().is_silent(&gone) && !case.sh().is_silent(&there));
    }
    assert!(case.sh().cannot_be_beside(&used, true).await.is_empty());
    drop(is_silent);
    for _ in 0..400 {
        if !case.sh().is_silent(&gone) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    assert!(!case.sh().is_silent(&gone), "asked again from now on");
    look::SILENT.lock().retain(|(d, _)| *d != share);
    crate::disk::MORE_DRIVES.lock().retain(|d| *d != share);
    case.w.close().await;
}

/// Two torrents saved in one folder have it together: it stays while one of them names files in it. What is not ours in it
/// stays, and so does the folder then.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn two_torrents_share_it() {
    let mut case = new_download().await;
    case.put_beside().await;
    let other = case.folder.join("0".repeat(40));
    fs::create_dir_all(&other).unwrap();
    fs::write(other.join("3.part"), b"other").unwrap();
    sweep(&case.folder, &case.w.hash, |_| false);
    assert_eq!(tree(&case.folder), [format!("{}/", "0".repeat(40)), format!("{}/3.part", "0".repeat(40))]);
    fs::write(case.folder.join("note.txt"), b"mine").unwrap();
    sweep(&case.folder, &"0".repeat(40), |_| false);
    assert_eq!(tree(&case.folder), ["note.txt"]);
    drop_parts_folder(&case.folder);
    fs::remove_file(case.folder.join("note.txt")).unwrap();
    case.sh().parts_folder_over(&case.folder);
    assert!(case.folder.exists(), "the list names files in it, and an older version looks for the folder");
    case.w.engine().remove(&case.w.hash, false).await.unwrap();
    for _ in 0..400 {
        if !case.folder.exists() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    assert!(!case.folder.exists());
    case.w.close().await;
}

/// The disk is full while a torrent is added: its parts belong beside it all the same.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_full_disk_is_no_folder_that_cannot_be_used() {
    let mut case = new_download().await;
    let (bytes, meta) = read_seed_metainfo(&case.w.seed()).unwrap();
    let mut seed = Seed { parts: None, folder: case.w.root().join("dl").join("Fresh"), ..case.w.seed() };
    crate::disk::FULL_DISKS.lock().push(case.w.root().to_owned());
    case.sh().give_parts_a_place(&mut seed, &meta, &bytes, false);
    crate::disk::FULL_DISKS.lock().retain(|d| d != case.w.root());
    assert_eq!(seed.parts.map(|p| (p.folder, p.files.len())), Some((case.folder.clone(), 1)));
    case.w.close().await;
}

/// While one torrent comes with its first part or leaves with its last, others try the same folder and come into the list:
/// none of them finds it unfit.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn neighbours_do_not_get_in_each_others_way() {
    let mut case = new_download().await;
    let (bytes, meta) = read_seed_metainfo(&case.w.seed()).unwrap();
    let mut fresh = case.w.seed();
    // Nothing of it is on the disk.
    fresh.folder = case.w.root().join("dl").join("Fresh");
    let (folder, sh) = (case.folder.clone(), case.sh().clone());
    let is_over = AtomicBool::new(false);
    std::thread::scope(|s| {
        for letter in ["b", "c"] {
            let (folder, is_over) = (&folder, &is_over);
            s.spawn(move || {
                let hash = letter.repeat(40);
                while !is_over.load(Ordering::Acquire) {
                    crate::disk::make_parts_dir(&folder.join(&hash)).unwrap();
                    fs::write(folder.join(&hash).join("1.part"), b"x").unwrap();
                    sweep(folder, &hash, |_| false);
                    drop_parts_folder(folder);
                }
            });
        }
        let comes = s.spawn(|| {
            (0..500).filter(|_| {
                let mut seed = Seed { parts: None, ..fresh.clone() };
                sh.give_parts_a_place(&mut seed, &meta, &bytes, false);
                crate::disk::make_parts_folder(&folder).is_err() || seed.parts.is_none()
            })
            .count()
        });
        let refused = comes.join();
        is_over.store(true, Ordering::Release);
        assert_eq!(refused.unwrap(), 0);
    });
    // Tried for nothing, it goes again.
    sh.parts_folder_over(&folder);
    assert!(!folder.exists());
    drop(sh);
    case.w.close().await;
}

/// The person moved the whole folder by hand, the hidden one with it, and shows where the files are now.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn found_elsewhere_with_the_parts_beside() {
    for with_parts in [true, false] {
        let mut case = new_download().await;
        case.put_beside().await;
        case.w.close().await;
        let old = case.folder.clone();
        let to = case.goes_to();
        fs::create_dir_all(&to).unwrap();
        fs::rename(case.w.home(), to.join("Pack")).unwrap();
        if with_parts {
            fs::rename(&old, &case.folder).unwrap();
        }
        case.w.open().await;
        let found = case.w.engine().use_folder(&case.w.hash, to.join("Pack")).await.unwrap();
        assert!(found.is_complete(), "{found:?}");
        assert_eq!(case.told(), Some(if with_parts { &case.folder } else { &old }.clone()));
        case.round().await;
        assert_eq!(fs::read(case.part()).unwrap(), case.ends());
        assert!(!old.exists());
        case.whole().await;
        case.w.close().await;
    }
}

/// The same of a torrent whose files were put straight into the folder: the hidden one is in it, with the files.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn found_elsewhere_with_the_parts_among_the_files() {
    let mut case = new_download().await;
    case.sh().edit_seed(&case.w.hash, |s| {
        s.root = Some(crate::adding::Root::None);
        s.parts.as_mut().unwrap().folder = s.parts_beside(true);
        Ok(())
    })
    .await
    .unwrap();
    case.folder = case.w.home().join(HIDDEN);
    case.put_beside().await;
    case.w.close().await;
    let home = case.w.home();
    let to = case.goes_to();
    fs::create_dir_all(&to).unwrap();
    fs::rename(home, to.join("Pack")).unwrap();
    case.w.open().await;
    let found = case.w.engine().use_folder(&case.w.hash, to.join("Pack")).await.unwrap();
    assert!(found.is_complete(), "{found:?}");
    assert_eq!(case.told(), Some(to.join("Pack").join(HIDDEN)));
    case.round().await;
    assert_eq!(fs::read(case.part()).unwrap(), case.ends());
    assert_eq!(tree(&to.join("Pack")), ["a.bin", "c.bin"]);
    case.whole().await;
    case.w.close().await;
}

/// Brought in with a copy of the settings, from here or from another system: the parts belong beside the download where
/// it is now, and those that did not come along are downloaded again. Nobody is told of a folder that is missing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_copy_of_the_settings_has_them_beside_too() {
    let mut case = new_download().await;
    case.put_beside().await;
    let (seed, hash) = (case.w.seed(), case.w.hash.clone());
    let torrent = fs::read(&seed.torrent_file).unwrap();
    for was in [case.folder.clone(), "C:\\dl\\.bolttorrent-parts".into(), "/home/me/.bolttorrent-parts".into()] {
        let there = tempfile::tempdir().unwrap();
        let engine = offline(there.path());
        let mut seed = seed.clone();
        seed.folder = there.path().join("films").join("Pack");
        seed.parts.as_mut().unwrap().folder = was;
        let one = carry::Returning::new(seed, torrent.clone()).unwrap();
        let done = engine.restore(vec![one]).await.unwrap();
        assert_eq!(done.added, [hash.as_str()], "{done:?}");
        let parts = engine.shared.seed(&hash).unwrap().parts.unwrap();
        assert_eq!(parts.folder, there.path().join("films").join(HIDDEN));
        assert!(parts.files.contains_key(&1));
        assert!(engine.shared.no_place_for(&engine.shared.seed(&hash).unwrap()).is_empty());
        engine.shutdown().await;
    }
    case.whole().await;
    case.w.close().await;
}

/// No folder of the person's own gets the name of the hidden ones, however it is written. One they chose before that was a
/// rule stays theirs, also once the option is changed: they are told when it is away, and it is not removed when empty.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_folder_of_ones_own_with_our_name() {
    let mut case = new_download().await;
    let (usb, away) = (case.w.root().join("usb"), case.w.root().join("usb-away"));
    for name in [HIDDEN, ".BoltTorrent-Parts", ".bolttorrent-parts. "] {
        let said = case.w.engine().set_parts_in(PartsIn::Folder(usb.join(name))).await.unwrap_err();
        assert!(format!("{said:#}").contains("another name"), "{said:#}");
        assert!(!usb.exists());
    }
    assert_eq!(case.sh().parts_choice(), (PartsIn::Beside, false));

    // As the version before left its settings and its list.
    let own = usb.join(HIDDEN);
    fs::create_dir_all(&own).unwrap();
    case.is_an_old_one().await;
    case.sh().settings_in_turn(|s| {
        s.parts_folder = Some(usb.join(HIDDEN));
        Ok(())
    })
    .await
    .unwrap();
    case.w.reopen().await;
    case.round().await;
    case.round().await;
    let part = own.join(&case.w.hash).join("1.part");
    assert_eq!(fs::read(&part).unwrap(), case.ends());
    for option_is_changed in [false, true] {
        if option_is_changed {
            case.w.engine().set_parts_in(PartsIn::Among).await.unwrap();
        }
        case.w.close().await;
        fs::rename(&usb, &away).unwrap();
        // Another run of the program knows only what is in its files.
        crate::disk::OWN.lock().remove(&own);
        case.w.open().await;
        case.round().await;
        assert_eq!(case.sh().parts_gone().map(|g| (g.folder, g.pieces)), Some((own.clone(), 2)));
        assert!(!usb.exists(), "it is not made anew behind the person's back");
        case.w.close().await;
        fs::rename(&away, &usb).unwrap();
        case.w.open().await;
        case.round().await;
        case.whole().await;
    }
    case.w.engine().set_only_files(&case.w.hash, vec![0, 1, 2]).await.unwrap();
    assert!(!part.exists() && own.is_dir());
    case.w.close().await;
}

/// Where it is: in the folder the torrent is saved in, never in its own, and never off its drive.
#[test]
fn beside_is_where_the_torrent_is_saved() {
    use crate::adding::Root;
    let base = std::path::absolute("saved").unwrap();
    let at = |folder: &Path, root, drive: Option<&Path>| {
        let seed = Seed { folder: folder.to_owned(), root, drive: drive.map(Into::into), ..Seed::default() };
        (seed.parts_beside(true), seed.parts_beside(false))
    };
    let (own, hidden) = (base.join("Pack"), base.join(HIDDEN));
    for root in [Root::Own, Root::Found] {
        assert_eq!(at(&own, Some(root), None), (hidden.clone(), hidden.clone()));
        assert_eq!(at(&own, Some(root), Some(&base)), (hidden.clone(), hidden.clone()));
    }
    assert_eq!(at(&base, Some(Root::None), None), (hidden.clone(), hidden.clone()));
    // A record from before the root was kept: a torrent of many files had a folder of its own.
    assert_eq!(at(&own, None, None), (hidden.clone(), own.join(HIDDEN)));
    // Its folder is where a drive is mounted: beside it is another drive.
    assert_eq!(at(&own, Some(Root::Found), Some(&own)).0, own.join(HIDDEN));
    let drive = base.ancestors().last().unwrap();
    assert_eq!(at(drive, Some(Root::Found), None).0, drive.join(HIDDEN));
    for path in ["C:\\dl\\.bolttorrent-parts", "/dl/.bolttorrent-parts"] {
        assert!(is_beside(Path::new(path)));
    }
    assert!(!is_beside(Path::new("/dl/.bolttorrent-parts/x")) && !is_beside(Path::new("/dl/Parts")));
}

/// What an older version reads in the settings, and what this one reads after it.
#[test]
fn the_choice_is_kept_for_older_versions_too() {
    use crate::store::EngineSettings;
    let own = PathBuf::from("/parts");
    let mut settings = EngineSettings::default();
    let text = serde_json::to_value(&settings).unwrap();
    assert!(text.get("parts_place").is_none() && text.get("parts_folder").is_none(), "nobody said anything");
    for (place, folder) in [
        (PartsIn::Beside, None),
        (PartsIn::Among, None),
        (PartsIn::Folder(own.clone()), Some(serde_json::json!("/parts"))),
    ] {
        settings.set_parts_in(Some(place.clone()));
        let mut text = serde_json::to_value(&settings).unwrap();
        assert_eq!(text.get("parts_folder"), folder.as_ref(), "all an older version knows");
        let back: EngineSettings = serde_json::from_value(text.clone()).unwrap();
        assert_eq!((back.parts_in(), &back), (place.clone(), &settings));
        // It writes the list without what it does not know.
        text.as_object_mut().unwrap().remove("parts_place");
        let back: EngineSettings = serde_json::from_value(text).unwrap();
        assert_eq!(back.parts_in(), if folder.is_some() { place } else { PartsIn::Beside });
        assert_eq!(back.parts_place, None);
    }
}
