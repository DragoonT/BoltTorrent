//! The hidden folder beside each download for parts of files left out (issue #180), as it is without a word from
//! anybody: real downloads on the loopback, in temporary folders.

use std::path::{Path, PathBuf};

use bolttorrent_core::{AddRequest, EventKind, PartsIn, SeedState, Source};
use crate::common::{
    pack::{PIECE, Pack, Peer, seeding, started},
    *,
};

/// a in the pieces 0-2, b in 2-5, c in 5-9; a and c are chosen.
const FILES: [(&str, usize); 3] = [("a.bin", 40_000), ("b.bin", 50_000), ("c.bin", 60_000)];
/// The parts of b in the pieces 2 and 5.
const ENDS: u64 = (3 * PIECE - 40_000 + 90_000 - 5 * PIECE) as u64;
const HIDDEN: &str = ".bolttorrent-parts";

fn names(dir: &Path) -> Vec<String> {
    let entries = std::fs::read_dir(dir).into_iter().flatten();
    let mut names: Vec<String> = entries.map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    names.sort();
    names
}

fn request(pack: &Pack, to: PathBuf) -> AddRequest {
    AddRequest { only_files: Some(vec![0, 2]), ..intake(Source::File(pack.torrent.clone()), to) }
}

fn part(saved_in: &Path, hash: &str) -> PathBuf {
    saved_in.join(HIDDEN).join(hash).join("1.part")
}

/// The folder of the torrent has the chosen files and no other, over a restart and a move, and every shared piece is
/// given to others. Removed with its files or without them, nothing of it is left.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_episode_comes_without_its_neighbours() {
    init_logs();
    let tmp = tempfile::tempdir().unwrap();
    let tracker = FakeTracker::start().await;
    let pack = Pack::make(tmp.path(), &FILES, &tracker).await;
    let source = pack.served(&tracker).await;
    let cfg = test_config(tmp.path());
    let mut engine = started(&cfg).await;
    let mut saved_in = tmp.path().join("dl");
    let hash = engine.add_request(request(&pack, saved_in.clone())).await.unwrap();
    for round in 0..3 {
        match round {
            1 => {
                engine.shutdown().await;
                engine = started(&cfg).await;
            }
            2 => {
                saved_in = tmp.path().join("moved");
                engine.move_storage(&hash, saved_in.clone()).await.unwrap();
                assert!(names(&tmp.path().join("dl")).is_empty(), "the parts went along, and their folder is gone");
            }
            _ => {}
        }
        seeding(&engine, &hash).await;
        assert_eq!(names(&saved_in), [HIDDEN, "Pack"], "round {round}");
        assert_eq!(names(&saved_in.join("Pack")), ["a.bin", "c.bin"], "round {round}");
        assert_eq!(std::fs::metadata(part(&saved_in, &hash)).unwrap().len(), ENDS);
        let mut peer = Peer::connect(&engine, &hash).await;
        assert!((0..10).all(|p| peer.has(p) != [3, 4].contains(&p)), "round {round}");
        for piece in [2, 5] {
            assert_eq!(peer.ask(piece, 0, PIECE).await.unwrap(), pack.piece(piece));
        }
        assert!(engine.snapshot().parts_gone.is_none());
    }
    engine.remove(&hash, false).await.unwrap();
    wait_until("its parts are gone", 20, || names(&saved_in) == ["Pack"]).await;

    let again = tmp.path().join("again");
    let hash = engine.add_request(request(&pack, again.clone())).await.unwrap();
    seeding(&engine, &hash).await;
    assert!(part(&again, &hash).exists());
    engine.remove(&hash, true).await.unwrap();
    wait_until("nothing is left", 20, || names(&again).is_empty()).await;
    engine.shutdown().await;
    source.stop().await;
}

/// It downloads in the folder for unfinished downloads, its parts beside it there, and both go to its own folder when
/// it is complete, also when its files went one by one.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_finished_download_brings_its_parts_home() {
    init_logs();
    for one_by_one in [false, true] {
        let tmp = tempfile::tempdir().unwrap();
        let tracker = FakeTracker::start().await;
        let pack = Pack::make(tmp.path(), &FILES, &tracker).await;
        let source = pack.served(&tracker).await;
        let engine = started(&test_config(tmp.path())).await;
        let (inc, dl) = (tmp.path().join("inc"), tmp.path().join("dl"));
        engine.set_disk_options(false, Some(inc.clone()), true, one_by_one).await.unwrap();
        let hash = engine.add_request(request(&pack, dl.clone())).await.unwrap();
        wait_until("it is home with its parts", 60, || {
            row(&engine, &hash).folder == dl.join("Pack") && part(&dl, &hash).exists() && names(&inc).is_empty()
        })
        .await;
        seeding(&engine, &hash).await;
        assert_eq!(names(&dl.join("Pack")), ["a.bin", "c.bin"]);
        let peer = Peer::connect(&engine, &hash).await;
        assert!(peer.has(2) && peer.has(5));
        engine.shutdown().await;
        source.stop().await;
    }
}

/// Whether an older version, which knows nothing of this folder, would find it for each record that names files in it: one
/// that is not there it takes for lost, and never asks anybody for the pieces with a part in it.
fn older_version_finds_them(data: &Path) -> usize {
    let list: serde_json::Value = serde_json::from_slice(&std::fs::read(data.join("seeds.json")).unwrap()).unwrap();
    let all = list["seeds"].as_array().unwrap().iter().map(|s| &s["parts"]);
    let named = all.filter(|p| p["files"].as_object().is_some_and(|f| !f.is_empty()));
    named.inspect(|p| assert!(Path::new(p["folder"].as_str().unwrap()).is_dir(), "{p}")).count()
}

/// Back to an older version at any moment: before the first piece, after a start without the folder, after a move.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_folder_is_there_as_long_as_the_list_names_it() {
    init_logs();
    let tmp = tempfile::tempdir().unwrap();
    let tracker = FakeTracker::start().await;
    let pack = Pack::make(tmp.path(), &FILES, &tracker).await;
    let cfg = test_config(tmp.path());
    let data = cfg.data_dir.clone().unwrap();
    let engine = started(&cfg).await;
    let dl = tmp.path().join("dl");
    let add = AddRequest { start_paused: true, ..request(&pack, dl.clone()) };
    let hash = engine.add_request(add).await.unwrap();
    assert_eq!(older_version_finds_them(&data), 1);
    engine.shutdown().await;
    assert_eq!(older_version_finds_them(&data), 1);

    std::fs::remove_dir_all(dl.join(HIDDEN)).unwrap();
    let engine = started(&cfg).await;
    wait_until("it is made again", 20, || dl.join(HIDDEN).is_dir()).await;
    engine.move_storage(&hash, tmp.path().join("moved")).await.unwrap();
    assert_eq!(older_version_finds_them(&data), 1);
    assert!(!dl.join(HIDDEN).exists());
    engine.set_only_files(&hash, vec![0, 1, 2]).await.unwrap();
    assert_eq!(older_version_finds_them(&data), 0);
    assert!(!tmp.path().join("moved").join(HIDDEN).exists());
    engine.shutdown().await;
}

/// The hidden folder is deleted while the program is off, and its saved pieces say that all is there. The shared ones
/// are offered to nobody and sent to nobody, whatever says how a start trusts them; nothing stops, and they are
/// downloaded again as soon as somebody has them.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_folder_deleted_while_the_program_was_off() {
    init_logs();
    for verify_on_upload in [false, true] {
        let tmp = tempfile::tempdir().unwrap();
        let tracker = FakeTracker::start().await;
        let pack = Pack::make(tmp.path(), &FILES, &tracker).await;
        let source = pack.served(&tracker).await;
        let cfg = test_config(tmp.path());
        let engine = started(&cfg).await;
        if verify_on_upload {
            let mut behaviour = engine.snapshot().settings.behaviour.clone();
            behaviour.verify_on_upload = true;
            engine.set_behaviour(behaviour).await.unwrap();
        }
        let dl = tmp.path().join("dl");
        let hash = engine.add_request(request(&pack, dl.clone())).await.unwrap();
        seeding(&engine, &hash).await;
        engine.shutdown().await;
        source.stop().await;
        std::fs::remove_dir_all(dl.join(HIDDEN)).unwrap();

        let engine = started(&cfg).await;
        seeding(&engine, &hash).await;
        let mut peer = Peer::connect(&engine, &hash).await;
        assert_eq!((0..10).filter(|p| peer.has(*p)).collect::<Vec<_>>(), [0, 1, 6, 7, 8, 9]);
        for piece in [2, 5] {
            // Asked for all the same: no answer, and above all no wrong one.
            let said = tokio::time::timeout(std::time::Duration::from_secs(2), peer.ask(piece, 0, PIECE)).await;
            assert!(!matches!(said, Ok(Some(_))), "{piece}");
            peer = Peer::connect(&engine, &hash).await;
        }
        assert!(engine.snapshot().parts_gone.is_none());

        let source = pack.served(&tracker).await;
        wait_until("the shared pieces are here again", 90, || {
            std::fs::metadata(part(&dl, &hash)).is_ok_and(|m| m.len() == ENDS)
                && engine.files(&hash).unwrap()[1].have_bytes == ENDS
        })
        .await;
        let mut peer = Peer::connect(&engine, &hash).await;
        for piece in [2, 5] {
            assert_eq!(peer.ask(piece, 0, PIECE).await.unwrap(), pack.piece(piece));
        }
        assert_eq!(row(&engine, &hash).state, SeedState::Seeding);
        assert_eq!(engine.events().iter().filter(|e| e.kind == EventKind::TorrentError).count(), 0);
        assert_eq!(names(&dl.join("Pack")), ["a.bin", "c.bin"]);
        for name in ["a.bin", "c.bin"] {
            assert_eq!(std::fs::read(dl.join("Pack").join(name)).unwrap(), pack.original(name));
        }
        engine.shutdown().await;
        source.stop().await;
    }
}

/// A torrent whose names are now kept for BoltTorrent itself was in the list before that: it is read and given from where it
/// is, and moves with those names.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_torrent_of_that_name_in_an_old_list_keeps_its_files() {
    init_logs();
    let tmp = tempfile::tempdir().unwrap();
    let tracker = FakeTracker::start().await;
    let cfg = test_config(tmp.path());
    let data = cfg.data_dir.clone().unwrap();
    // Made under names as long, which are then written over: our own maker leaves such folders out.
    let source = tmp.path().join("xbolttorrent-parts");
    let files = [("a.bin", 40_000), ("xbolttorrent/b.bin", 50_000)];
    for (i, (name, len)) in files.iter().enumerate() {
        let path = source.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, noise(i as u64 + 900, *len)).unwrap();
    }
    let options = librqbit::CreateTorrentOptions {
        trackers: vec![tracker.url()],
        piece_length: Some(PIECE as u32),
        ..Default::default()
    };
    let made = librqbit::create_torrent(&source, options, &librqbit::spawn_utils::BlockingSpawner::new(2)).await.unwrap();
    let mut bytes = made.as_bytes().unwrap().to_vec();
    for at in 0..bytes.len() - 5 {
        if &bytes[at..at + 5] == b"xbolt" {
            bytes[at] = b'.';
        }
    }
    let hash = bolttorrent_core::qb_import::info_hash(&bytes).unwrap();
    let torrent = data.join("torrents").join(format!("{hash}.torrent"));
    std::fs::create_dir_all(torrent.parent().unwrap()).unwrap();
    std::fs::write(&torrent, &bytes).unwrap();
    let dl = tmp.path().join("dl");
    let folder = dl.join(HIDDEN);
    std::fs::create_dir_all(&dl).unwrap();
    std::fs::rename(&source, &folder).unwrap();
    std::fs::rename(folder.join("xbolttorrent"), folder.join(".bolttorrent")).unwrap();
    let list = serde_json::json!({
        "seeds": [{
            "info_hash": hash, "name": HIDDEN, "total_bytes": 90_000, "folder": folder, "torrent_file": torrent,
            "added_unix": 1_700_000_000, "uploaded_total": 5, "paused": false, "kind": "intake", "queue_pos": 0,
            "downloaded_total": 90_000, "finished_unix": 1_700_000_100, "names": 1, "root": "own",
        }],
        "settings": { "intake_dht": false, "intake_lsd": false, "intake_upnp": false, "upload_limit_kib": null },
    });
    std::fs::write(data.join("seeds.json"), list.to_string()).unwrap();
    let mut engine = started(&cfg).await;
    let mut home = folder;
    for round in 0..3 {
        match round {
            1 => {
                engine.move_storage(&hash, tmp.path().join("moved")).await.unwrap();
                home = tmp.path().join("moved").join(HIDDEN);
            }
            2 => {
                engine.shutdown().await;
                engine = started(&cfg).await;
            }
            _ => {}
        }
        seeding(&engine, &hash).await;
        assert_eq!(names(&home), [".bolttorrent", "a.bin"], "{round}");
        assert_eq!(std::fs::read(home.join("a.bin")).unwrap(), noise(900, 40_000));
        assert_eq!(std::fs::read(home.join(".bolttorrent/b.bin")).unwrap(), noise(901, 50_000));
        let mut peer = Peer::connect(&engine, &hash).await;
        assert!((0..6).all(|p| peer.has(p)));
        assert!(peer.ask(3, 0, PIECE).await.unwrap() == noise(901, 50_000)[3 * PIECE - 40_000..4 * PIECE - 40_000]);
    }
    engine.shutdown().await;
}

/// Two torrents of one folder have the hidden folder together: the one that is removed leaves the other's alone.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_parts_of_a_neighbour_stay() {
    init_logs();
    let tmp = tempfile::tempdir().unwrap();
    let tracker = FakeTracker::start().await;
    let one = Pack::make(&tmp.path().join("1"), &FILES, &tracker).await;
    let two = Pack::make(&tmp.path().join("2"), &[("a.mkv", 30_000), ("b.mkv", 40_000), ("c.mkv", 30_000)], &tracker).await;
    let (of_one, of_two) = (one.served(&tracker).await, two.served(&tracker).await);
    let engine = started(&test_config(tmp.path())).await;
    let dl = tmp.path().join("dl");
    let first = engine.add_request(request(&one, dl.clone())).await.unwrap();
    let second = engine.add_request(request(&two, dl.clone())).await.unwrap();
    seeding(&engine, &first).await;
    seeding(&engine, &second).await;
    let kept = std::fs::read(part(&dl, &second)).unwrap();
    engine.remove(&first, true).await.unwrap();
    wait_until("the first one's are gone", 20, || names(&dl.join(HIDDEN)) == [second.as_str()]).await;
    assert_eq!(std::fs::read(part(&dl, &second)).unwrap(), kept);
    engine.remove(&second, false).await.unwrap();
    wait_until("the folder too", 20, || !dl.join(HIDDEN).exists()).await;
    engine.shutdown().await;
    of_one.stop().await;
    of_two.stop().await;
}

/// The hidden folder cannot be made, its name being a file's, or cannot be any more once the download runs: it
/// downloads all the same, and what is not needed lies among its files.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn where_it_cannot_be_the_download_goes_on() {
    init_logs();
    for from_the_start in [true, false] {
        let tmp = tempfile::tempdir().unwrap();
        let tracker = FakeTracker::start().await;
        let pack = Pack::make(tmp.path(), &FILES, &tracker).await;
        let engine = started(&test_config(tmp.path())).await;
        let dl = tmp.path().join("dl");
        std::fs::create_dir_all(&dl).unwrap();
        let take = || std::fs::write(dl.join(HIDDEN), b"mine").unwrap();
        if from_the_start {
            take();
        }
        let hash = engine.add_request(request(&pack, dl.clone())).await.unwrap();
        if !from_the_start {
            // Nobody has a piece yet: the folder is empty.
            std::fs::remove_dir(dl.join(HIDDEN)).unwrap();
            take();
        }
        let source = pack.served(&tracker).await;
        wait_until("it is complete", 60, || row(&engine, &hash).finished).await;
        seeding(&engine, &hash).await;
        assert_eq!(names(&dl.join("Pack")), ["a.bin", "b.bin", "c.bin"]);
        for name in ["a.bin", "c.bin"] {
            assert_eq!(std::fs::read(dl.join("Pack").join(name)).unwrap(), pack.original(name));
        }
        assert_eq!(std::fs::read(dl.join(HIDDEN)).unwrap(), b"mine");
        engine.shutdown().await;
        source.stop().await;
    }
}

/// Whether anybody may make something in `dir`, in this folder alone.
fn may_write(dir: &Path, may: bool) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        let args = if may { ["/remove:d", "*S-1-1-0"] } else { ["/deny", "*S-1-1-0:(WD,AD)"] };
        // CREATE_NO_WINDOW
        let done = std::process::Command::new("icacls").arg(dir).args(args).creation_flags(0x0800_0000).output();
        assert!(done.unwrap().status.success());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(if may { 0o755 } else { 0o555 })).unwrap();
    }
}

/// Nobody may make a folder where the torrent is saved, only in the torrent's own one: a drive whose root belongs to
/// the system. The download does without, and is complete.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_folder_nobody_may_write_to() {
    init_logs();
    let tmp = tempfile::tempdir().unwrap();
    let tracker = FakeTracker::start().await;
    let pack = Pack::make(tmp.path(), &FILES, &tracker).await;
    let source = pack.served(&tracker).await;
    let engine = started(&test_config(tmp.path())).await;
    let dl = tmp.path().join("dl");
    std::fs::create_dir_all(dl.join("Pack")).unwrap();
    may_write(&dl, false);
    if std::fs::create_dir(dl.join("try")).is_ok() {
        // As root on Linux: there is no such folder for it.
        engine.shutdown().await;
        source.stop().await;
        return;
    }
    let hash = engine.add_request(request(&pack, dl.clone())).await.unwrap();
    seeding(&engine, &hash).await;
    let seen = (names(&dl), names(&dl.join("Pack")));
    may_write(&dl, true);
    assert_eq!(seen.0, ["Pack"]);
    assert_eq!(seen.1, ["a.bin", "b.bin", "c.bin"]);
    assert!(row(&engine, &hash).finished);
    engine.shutdown().await;
    source.stop().await;
}

/// "Among the torrent's files" is as it always was, and what one download has beside it stays there.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn among_the_files_when_the_person_says_so() {
    init_logs();
    let tmp = tempfile::tempdir().unwrap();
    let tracker = FakeTracker::start().await;
    let pack = Pack::make(tmp.path(), &FILES, &tracker).await;
    let source = pack.served(&tracker).await;
    let engine = started(&test_config(tmp.path())).await;
    engine.set_parts_in(PartsIn::Among).await.unwrap();
    let dl = tmp.path().join("dl");
    let hash = engine.add_request(request(&pack, dl.clone())).await.unwrap();
    seeding(&engine, &hash).await;
    assert_eq!((names(&dl), names(&dl.join("Pack"))), (vec!["Pack".into()], vec!["a.bin".into(), "b.bin".into(), "c.bin".into()]));
    // Said by hand, it is for those in the list too.
    engine.set_parts_in(PartsIn::Beside).await.unwrap();
    if cfg!(not(target_os = "macos")) {
        wait_until("its parts are beside it", 60, || part(&dl, &hash).exists() && !dl.join("Pack/b.bin").exists()).await;
    }
    seeding(&engine, &hash).await;
    engine.shutdown().await;
    source.stop().await;
}
