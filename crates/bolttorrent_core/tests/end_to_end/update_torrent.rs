//! A new .torrent takes the place of the one in the list (issue #196): what is here stays and is not downloaded, what
//! is not known is read, and the rest comes from the peers. Real downloads on the loopback.

use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

use bolttorrent_core::{
    AddRequest, Batch, Config, Engine, EngineOptions, Event, EventKind, PartsIn, SeedState, Source, TorrentFormat, TorrentMeta,
    UpdatePlan,
    store::Store,
};
use librqbit::{
    AddTorrent, AddTorrentOptions, CreateTorrentOptions, Session, create_torrent, spawn_utils::BlockingSpawner,
};
use crate::common::{
    pack::{self, PIECE, seeding, started},
    *,
};

/// One version of a release: the files in the order of their names, and another client that has all of it.
struct Version {
    torrent: PathBuf,
    hash: String,
    source: Arc<Session>,
    parent: PathBuf,
}

/// A file of it: its path, which bytes, how many.
type File<'a> = (&'a str, u64, usize);

struct Make<'a> {
    name: &'a str,
    piece: usize,
    format: TorrentFormat,
}

const SHOW: Make = Make { name: "Show", piece: PIECE, format: TorrentFormat::V1 };

impl Version {
    async fn of(root: &Path, tag: &str, how: &Make<'_>, files: &[File<'_>], tracker: &FakeTracker) -> Self {
        let parent = root.join("originals").join(tag);
        let dir = parent.join(how.name);
        for (path, seed, len) in files {
            let path = dir.join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, noise(*seed, *len)).unwrap();
        }
        let created = create_torrent(
            &dir,
            CreateTorrentOptions {
                trackers: vec![tracker.url()],
                piece_length: Some(how.piece as u32),
                format: how.format,
                ..Default::default()
            },
            &BlockingSpawner::new(2),
        )
        .await
        .unwrap();
        let torrent = root.join(format!("{tag}.torrent"));
        std::fs::write(&torrent, created.as_bytes().unwrap()).unwrap();
        let hash = created.as_info().info_hash.as_string();
        let source = Session::new_with_opts(parent.clone(), local_peer_options()).await.unwrap();
        let handle = source
            .add_torrent(
                AddTorrent::from_bytes(std::fs::read(&torrent).unwrap()),
                Some(AddTorrentOptions {
                    overwrite: true,
                    output_folder: Some(dir.to_str().unwrap().to_owned()),
                    ..Default::default()
                }),
            )
            .await
            .unwrap()
            .into_handle()
            .unwrap();
        tokio::time::timeout(Duration::from_secs(30), handle.wait_until_completed()).await.unwrap().unwrap();
        tracker.set_peer(&hash, source.listen_addr().unwrap().port());
        Self { torrent, hash, source, parent }
    }

    fn file(&self) -> Source {
        Source::File(self.torrent.clone())
    }

    /// Nobody has it any more.
    async fn gone(&self) {
        self.source.stop().await;
        let _ = std::fs::remove_dir_all(&self.parent);
    }
}

struct Place {
    tmp: tempfile::TempDir,
    tracker: FakeTracker,
    cfg: Config,
}

impl Place {
    async fn new() -> Self {
        init_logs();
        let tmp = tempfile::tempdir().unwrap();
        let cfg = test_config(tmp.path());
        Self { tracker: FakeTracker::start().await, cfg, tmp }
    }

    fn dl(&self) -> PathBuf {
        self.tmp.path().join("dl")
    }

    async fn version(&self, tag: &str, how: &Make<'_>, files: &[File<'_>]) -> Version {
        Version::of(self.tmp.path(), tag, how, files, &self.tracker).await
    }

    /// The first version of it, downloaded.
    async fn downloaded(&self, engine: &Engine, how: &Make<'_>, files: &[File<'_>]) -> Version {
        let first = self.version("first", how, files).await;
        engine.add_request(intake(first.file(), self.dl())).await.unwrap();
        seeding(engine, &first.hash).await;
        first
    }

    fn saved(&self, hash: &str, extension: &str) -> bool {
        let folder = self.cfg.data_dir().join("session-intake");
        std::fs::read_dir(folder).unwrap().flatten().any(|e| {
            let name = e.file_name().into_string().unwrap().to_lowercase();
            name.contains(hash) && name.ends_with(extension)
        })
    }
}

fn events(engine: &Engine, hash: &str, kind: EventKind) -> Vec<Event> {
    let of = |e: &Event| e.info_hash.as_deref() == Some(hash) && e.kind == kind;
    engine.events().into_iter().filter(of).collect()
}

fn check(folder: &Path, files: &[File<'_>]) {
    for (path, seed, len) in files {
        assert!(std::fs::read(folder.join(path)).unwrap() == noise(*seed, *len), "{path}");
    }
}

fn paths(files: &[bolttorrent_core::UpdateFile]) -> Vec<&str> {
    files.iter().map(|f| f.path.as_str()).collect()
}

/// How much it has downloaded. The counter is behind by a look or two.
async fn came(engine: &Engine, hash: &str) -> u64 {
    tokio::time::sleep(Duration::from_millis(2500)).await;
    row(engine, hash).downloaded_bytes
}

/// It has all of the new version, with no more downloaded than `most`.
async fn complete(engine: &Engine, plan: &UpdatePlan, before: u64, most: usize) {
    seeding(engine, &plan.info_hash).await;
    let came = came(engine, &plan.info_hash).await - before;
    assert!(came <= most as u64, "{came} bytes were downloaded, not {most}");
    assert!(!engine.snapshot().torrents.iter().any(|t| t.info_hash == plan.old));
}

const E1: File = ("E01.mkv", 1, 300_000);
const E2: File = ("E02.mkv", 2, 290_000);
const E3: File = ("E03.mkv", 3, 100_000);

/// Another episode, and the folder has another name in the torrent: only the episode is downloaded and nothing is read.
/// What the user set stays, and a restart finds it as it was.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn another_episode() {
    let at = Place::new().await;
    let engine = started(&at.cfg).await;
    let first = at.downloaded(&engine, &Make { name: "Show [1-2]", ..SHOW }, &[E1, E2]).await;
    let next = at.version("next", &Make { name: "Show [1-3]", ..SHOW }, &[E1, E2, E3]).await;
    engine.set_categories(vec![bolttorrent_core::Category::new("Series", None)]).await.unwrap();
    let meta = TorrentMeta {
        hash: first.hash.clone(),
        name: Some("My show".into()),
        category: Some("Series".into()),
        tags: vec!["new".into()],
    };
    let done: Batch = engine.set_torrents_meta(vec![meta]).await.unwrap();
    assert!(done.failed.is_empty(), "{done:?}");
    came(&engine, &first.hash).await;
    let before = row(&engine, &first.hash);

    let plan = engine.update_plan(&first.hash, next.file()).await.unwrap();
    assert_eq!(paths(&plan.stays), ["E01.mkv", "E02.mkv"]);
    assert_eq!(paths(&plan.new), ["E03.mkv"]);
    assert!(plan.gone.is_empty() && plan.changed.is_empty());
    assert_eq!(plan.read_bytes, 0, "{plan:?}");
    assert!(plan.known_bytes > 590_000 - PIECE as u64, "{plan:?}");
    assert_eq!(row(&engine, &first.hash).state, SeedState::Seeding, "a look changes nothing");

    let plan = engine.update_torrent(&first.hash, next.file()).await.unwrap();
    assert_eq!(plan.info_hash, next.hash);
    complete(&engine, &plan, before.downloaded_bytes, E3.2 + 2 * PIECE).await;
    check(&at.dl().join("Show [1-2]"), &[E1, E2, E3]);
    assert!(!at.dl().join("Show [1-3]").exists());
    let now = row(&engine, &next.hash);
    assert_eq!((now.added_unix, &now.record.name), (before.added_unix, &before.record.name));
    assert_eq!(now.record.folder, before.record.folder);
    assert_eq!(now.record.category.as_deref(), Some("Series"));
    assert_eq!(now.record.tags, ["new"]);
    assert_eq!(engine.snapshot().torrents.len(), 1);
    let said = events(&engine, &next.hash, EventKind::CheckDone);
    assert!(said.iter().any(|e| e.text.starts_with("Updated with a new torrent")), "{said:?}");
    assert_eq!(events(&engine, &next.hash, EventKind::DownloadDone).len(), 2, "the old one's goes on, and the episode");
    assert!(!at.saved(&first.hash, "") && !at.cfg.data_dir().join("torrents").join(format!("{}.torrent", first.hash)).exists());
    assert!(!at.cfg.data_dir().join("removed").exists());
    engine.shutdown().await;
    assert!(at.saved(&next.hash, ".bitv") && !at.saved(&next.hash, ".behind") && !at.saved(&next.hash, ".part"));

    next.gone().await;
    first.gone().await;
    let engine = started(&at.cfg).await;
    seeding(&engine, &next.hash).await;
    assert_eq!(row(&engine, &next.hash).downloaded_bytes, now.downloaded_bytes);
    check(&at.dl().join("Show [1-2]"), &[E1, E2, E3]);
    engine.shutdown().await;
}

/// A file in the middle moves everything after it, and v1 hashes say nothing of that: it is read, not downloaded. One that
/// changed on the disk meanwhile is found and comes again.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_file_in_the_middle() {
    for is_damaged in [false, true] {
        let at = Place::new().await;
        let engine = started(&at.cfg).await;
        let first = at.downloaded(&engine, &SHOW, &[E1, E3]).await;
        let next = at.version("next", &SHOW, &[E1, E2, E3]).await;
        if is_damaged {
            std::fs::write(at.dl().join("Show/E03.mkv"), noise(99, E3.2)).unwrap();
        }
        let before = came(&engine, &first.hash).await;
        let plan = engine.update_torrent(&first.hash, next.file()).await.unwrap();
        assert_eq!(paths(&plan.stays), ["E01.mkv", "E03.mkv"]);
        assert!(plan.read_bytes > 0 && plan.read_bytes <= E3.2 as u64, "{plan:?}");
        let again = if is_damaged { E3.2 } else { 0 };
        complete(&engine, &plan, before, E2.2 + again + 2 * PIECE).await;
        check(&at.dl().join("Show"), &[E1, E2, E3]);
        engine.shutdown().await;
    }
}

/// With another piece size every file is read again, and none is downloaded. When a sample is enough for the user, none is
/// read either: each piece is hashed before anybody gets it.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn another_piece_size() {
    for is_sample_enough in [false, true] {
        let at = Place::new().await;
        let mut store = Store::load(at.cfg.data_dir().join("seeds.json")).unwrap();
        store.settings.behaviour.verify_on_upload = is_sample_enough;
        store.settings.behaviour.trust_after_sample = is_sample_enough;
        store.save().unwrap();
        drop(store);
        let engine = started(&at.cfg).await;
        let first = at.downloaded(&engine, &SHOW, &[E1, E2]).await;
        let next = at.version("next", &Make { piece: 2 * PIECE, ..SHOW }, &[E1, E2, E3]).await;
        let before = came(&engine, &first.hash).await;
        let plan = engine.update_torrent(&first.hash, next.file()).await.unwrap();
        assert_eq!(plan.read_bytes == 0, is_sample_enough, "{plan:?}");
        complete(&engine, &plan, before, E3.2 + 4 * PIECE).await;
        check(&at.dl().join("Show"), &[E1, E2, E3]);
        // Somebody gets all of it from here.
        let mut peer = pack::Peer::connect(&engine, &next.hash).await;
        let mut all = noise(E1.1, E1.2);
        all.extend(noise(E2.1, E2.2));
        for piece in 0..all.len() / (2 * PIECE) {
            let start = piece * 2 * PIECE;
            assert!(peer.ask(piece, 0, PIECE).await.unwrap() == all[start..start + PIECE]);
        }
        assert_eq!(events(&engine, &next.hash, EventKind::DownloadDone).len(), 2, "{is_sample_enough}");
        engine.shutdown().await;
    }
}

/// The new version has another file under a name and size that are here: by the hashes that is certain, and it is said
/// before anything is done. A file of another size under its name comes in its place too.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_file_that_was_replaced() {
    let at = Place::new().await;
    let engine = started(&at.cfg).await;
    let info: File = ("info.txt", 8, 9_000);
    let first = at.downloaded(&engine, &SHOW, &[E1, E2, info]).await;
    let (other, longer): (File, File) = (("E02.mkv", 22, E2.2), ("info.txt", 9, 12_000));
    let next = at.version("next", &SHOW, &[E1, other, longer]).await;
    let before = came(&engine, &first.hash).await;
    let plan = engine.update_torrent(&first.hash, next.file()).await.unwrap();
    assert_eq!(paths(&plan.changed), ["E02.mkv", "info.txt"]);
    assert_eq!(paths(&plan.stays), ["E01.mkv"]);
    complete(&engine, &plan, before, E2.2 + longer.2 + 3 * PIECE).await;
    check(&at.dl().join("Show"), &[E1, other, longer]);
    engine.shutdown().await;
}

/// A shorter file takes the place of a longer one of the old version: the user was told, and it does not stand and ask.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_file_that_got_shorter() {
    let at = Place::new().await;
    let engine = started(&at.cfg).await;
    let (long, short): (File, File) = (("info.txt", 8, 90_000), ("info.txt", 9, 60_000));
    let first = at.downloaded(&engine, &SHOW, &[E1, long]).await;
    let next = at.version("next", &SHOW, &[E1, short]).await;
    let before = came(&engine, &first.hash).await;
    let plan = engine.update_torrent(&first.hash, next.file()).await.unwrap();
    complete(&engine, &plan, before, short.2 + 2 * PIECE).await;
    check(&at.dl().join("Show"), &[E1, short]);
    engine.shutdown().await;
}

/// A longer file of the user's own lies where the new episode goes: as with any download, it is left alone until he says.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_file_of_somebody_else_is_asked_about() {
    let at = Place::new().await;
    let engine = started(&at.cfg).await;
    let first = at.downloaded(&engine, &SHOW, &[E1, E2]).await;
    let next = at.version("next", &SHOW, &[E1, E2, E3]).await;
    let own: File = (E3.0, 77, E3.2 + 5000);
    std::fs::write(at.dl().join("Show").join(own.0), noise(own.1, own.2)).unwrap();
    engine.update_torrent(&first.hash, next.file()).await.unwrap();
    wait_until("it asks", 30, || row(&engine, &next.hash).record.found_part.is_some()).await;
    came(&engine, &next.hash).await;
    check(&at.dl().join("Show"), &[E1, E2, own]);
    engine.shutdown().await;
}

/// A file that leaves the torrent stays on the disk. With nothing to download nothing is announced as complete, whether the
/// files are read again or not.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_file_that_leaves() {
    for (left, stay) in [(E3, [E1, E2]), (E1, [E2, E3])] {
        let at = Place::new().await;
        let engine = started(&at.cfg).await;
        let first = at.downloaded(&engine, &SHOW, &[E1, E2, E3]).await;
        let next = at.version("next", &SHOW, &stay).await;
        next.source.stop().await;
        let before = came(&engine, &first.hash).await;
        let plan = engine.update_torrent(&first.hash, next.file()).await.unwrap();
        assert_eq!(paths(&plan.gone), [left.0]);
        if left == E1 {
            complete(&engine, &plan, before, 0).await;
        } else {
            // Its last piece ended in the file that went, and is another one now: it is read.
            complete(&engine, &plan, before, 0).await;
            assert!(plan.read_bytes < PIECE as u64, "{plan:?}");
        }
        check(&at.dl().join("Show"), &[E1, E2, E3]);
        assert_eq!(events(&engine, &next.hash, EventKind::DownloadDone).len(), 1, "that of the old one");
        engine.shutdown().await;
    }
}

/// A file renamed here keeps its name, and one that was not chosen stays that, its parts beside the download as before.
/// The new episode comes under its own name.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn names_and_the_choice_of_files_stay() {
    let at = Place::new().await;
    let engine = started(&at.cfg).await;
    let first = at.version("first", &SHOW, &[E1, E2, E3]).await;
    let add = AddRequest { only_files: Some(vec![0, 2]), ..intake(first.file(), at.dl()) };
    engine.add_request(add).await.unwrap();
    seeding(&engine, &first.hash).await;
    engine.rename_path(&first.hash, vec!["E01.mkv".into()], "Pilot.mkv".into()).await.unwrap();
    seeding(&engine, &first.hash).await;
    let part = |hash: &str| at.dl().join(".bolttorrent-parts").join(hash).join("1.part");
    assert!(part(&first.hash).exists());

    let e4: File = ("E04.mkv", 4, 70_000);
    let next = at.version("next", &SHOW, &[E1, E2, E3, e4]).await;
    let before = came(&engine, &first.hash).await;
    let plan = engine.update_torrent(&first.hash, next.file()).await.unwrap();
    assert_eq!(plan.read_bytes, 0, "{plan:?}");
    assert_eq!(paths(&plan.stays), ["Pilot.mkv", "E02.mkv", "E03.mkv"]);
    // Neither the pieces shared with the one left out.
    complete(&engine, &plan, before, e4.2 + PIECE).await;
    let folder = at.dl().join("Show");
    assert!(std::fs::read(folder.join("Pilot.mkv")).unwrap() == noise(E1.1, E1.2));
    check(&folder, &[E3, e4]);
    assert!(!folder.join("E01.mkv").exists() && !folder.join("E02.mkv").exists());
    let files = engine.files(&next.hash).unwrap();
    assert_eq!(files.iter().map(|f| f.included).collect::<Vec<_>>(), [true, false, true, true]);
    wait_until("the old parts are gone", 20, || !part(&first.hash).exists()).await;
    assert!(part(&next.hash).exists());
    engine.shutdown().await;
}

/// The old one lacked an episode nobody has: the new one gets it, and what was here is not downloaded again. Paused, it
/// stays that.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn one_that_was_not_complete() {
    let at = Place::new().await;
    let engine = started(&at.cfg).await;
    let first = at.version("first", &SHOW, &[E1, E2]).await;
    first.gone().await;
    let folder = at.dl().join("Show");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join(E1.0), noise(E1.1, E1.2)).unwrap();
    engine.add_request(intake(first.file(), at.dl())).await.unwrap();
    wait_until("the first is read", 30, || {
        let r = row(&engine, &first.hash);
        r.state == SeedState::Downloading && r.progress_bytes > 250_000 && r.rest.is_none()
    })
    .await;
    engine.pause_one(&first.hash, true).await.unwrap();
    let next = at.version("next", &SHOW, &[E1, E2, E3]).await;
    let plan = engine.update_torrent(&first.hash, next.file()).await.unwrap();
    assert_eq!(plan.read_bytes, 0, "what was missing is known to be: {plan:?}");
    tokio::time::sleep(Duration::from_secs(2)).await;
    let r = row(&engine, &next.hash);
    assert_eq!((r.state.clone(), r.downloaded_bytes), (SeedState::Paused, 0), "{r:?}");
    assert!(r.progress_bytes > 250_000, "it says what it has: {}", r.progress_bytes);
    engine.resume(vec![next.hash.clone()]).await.unwrap();
    complete(&engine, &plan, 0, E2.2 + E3.2 + 2 * PIECE).await;
    check(&folder, &[E1, E2, E3]);
    engine.shutdown().await;
}

/// v2 and hybrid: a file is the same under another path too, and lies where it lay.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_file_under_another_path_in_v2() {
    for format in [TorrentFormat::V2, TorrentFormat::Hybrid] {
        let at = Place::new().await;
        let engine = started(&at.cfg).await;
        let how = Make { format, ..SHOW };
        let first = at.downloaded(&engine, &how, &[E1, E2]).await;
        let moved: File = ("Season 1/E01.mkv", E1.1, E1.2);
        let next = at.version("next", &how, &[E2, E3, moved]).await;
        let before = came(&engine, &first.hash).await;
        let plan = engine.update_torrent(&first.hash, next.file()).await.unwrap();
        assert_eq!((plan.stays.len(), plan.gone.len(), plan.read_bytes), (2, 0, 0), "{plan:?}");
        complete(&engine, &plan, before, E3.2 + PIECE).await;
        check(&at.dl().join("Show"), &[E1, E2, E3]);
        assert!(!at.dl().join("Show/Season 1").exists());
        engine.shutdown().await;
    }
}

/// By a magnet link, whose files are known only from the peers.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn by_a_magnet_link() {
    let at = Place::new().await;
    let engine = started(&at.cfg).await;
    let first = at.downloaded(&engine, &SHOW, &[E1, E2]).await;
    let next = at.version("next", &SHOW, &[E1, E2, E3]).await;
    let link = Source::Magnet(format!("magnet:?xt=urn:btih:{}&tr={}", next.hash, at.tracker.url()));
    let before = came(&engine, &first.hash).await;
    let plan = engine.update_torrent(&first.hash, link).await.unwrap();
    complete(&engine, &plan, before, E3.2 + 2 * PIECE).await;
    check(&at.dl().join("Show"), &[E1, E2, E3]);
    engine.shutdown().await;
}

/// What is no update is refused, and the list stays as it is.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn refusals() {
    let at = Place::new().await;
    let engine = started(&at.cfg).await;
    let first = at.downloaded(&engine, &SHOW, &[E1, E2]).await;
    let refused = async |source: Source, words: &str| {
        for e in [
            engine.update_plan(&first.hash, source.clone()).await.unwrap_err(),
            engine.update_torrent(&first.hash, source).await.unwrap_err(),
        ] {
            assert!(format!("{e:#}").contains(words), "{e:#}");
        }
        assert_eq!(row(&engine, &first.hash).state, SeedState::Seeding);
    };
    refused(first.file(), "in the list already, so there is nothing to update").await;
    let other = at.version("other", &SHOW, &[("Film.mkv", 7, 50_000)]).await;
    refused(other.file(), "none of the files of this one").await;
    let single = make_single(at.tmp.path(), 5, &at.tracker).await;
    refused(Source::File(single.torrent_file.clone()), "single file and the other a folder").await;

    // The new file would lie in the place of another download's.
    let next = at.version("next", &SHOW, &[E1, E2, ("payload-6.bin", 1, 40_000)]).await;
    let single = make_single(at.tmp.path(), 6, &at.tracker).await;
    let there = intake(Source::File(single.torrent_file.clone()), at.dl().join("Show"));
    engine.add_request(there).await.unwrap();
    refused(next.file(), "which belongs to \"payload-6.bin\"").await;
    // Or of a folder.
    let blocked = at.version("blocked", &SHOW, &[E1, E2, E3]).await;
    std::fs::create_dir(at.dl().join("Show/E03.mkv")).unwrap();
    refused(blocked.file(), "Unsafe download path").await;
    std::fs::remove_dir(at.dl().join("Show/E03.mkv")).unwrap();
    // It is in the list by itself.
    engine.add_request(intake(blocked.file(), at.tmp.path().join("apart"))).await.unwrap();
    refused(blocked.file(), "in the list already as a torrent of its own").await;
    engine.shutdown().await;
}

/// A file the user deleted stays deleted, wherever the parts of files left out are kept.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_was_deleted_does_not_come_back() {
    for place in [PartsIn::Among, PartsIn::Beside] {
        let at = Place::new().await;
        let engine = started(&at.cfg).await;
        engine.set_parts_in(place.clone()).await.unwrap();
        let first = at.downloaded(&engine, &SHOW, &[E1, E2, E3]).await;
        let done = engine.delete_files(&first.hash, vec![1], false).await.unwrap();
        assert_eq!(done.deleted, 1);
        seeding(&engine, &first.hash).await;
        let e4: File = ("E04.mkv", 4, 70_000);
        let next = at.version("next", &SHOW, &[E1, E2, E3, e4]).await;
        let before = came(&engine, &first.hash).await;
        let plan = engine.update_torrent(&first.hash, next.file()).await.unwrap();
        assert_eq!((paths(&plan.new), plan.read_bytes), (vec!["E04.mkv"], 0), "{place:?}: {plan:?}");
        complete(&engine, &plan, before, e4.2 + PIECE).await;
        let folder = at.dl().join("Show");
        check(&folder, &[E1, E3, e4]);
        assert!(!folder.join(E2.0).exists(), "{place:?}");
        let files = engine.files(&next.hash).unwrap();
        assert!(files[1].deleted && !files[1].included, "{place:?}");
        // Ticked again it is a download as any other.
        engine.set_only_files(&next.hash, vec![0, 1, 2, 3]).await.unwrap();
        wait_until("it is back", 40, || std::fs::read(folder.join(E2.0)).is_ok_and(|b| b == noise(E2.1, E2.2))).await;
        engine.shutdown().await;
    }
}

/// The folder for finished downloads takes a new download that is complete, and not one that was complete before and
/// stands where its user keeps it.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_complete_one_is_not_moved_for_an_episode() {
    for was_complete in [true, false] {
        let at = Place::new().await;
        let engine = started(&at.cfg).await;
        let done = at.tmp.path().join("done");
        let first = if was_complete {
            let first = at.downloaded(&engine, &SHOW, &[E1, E2]).await;
            wait_until("it is known to be complete", 20, || row(&engine, &first.hash).finished_unix.is_some()).await;
            first
        } else {
            let first = at.version("first", &SHOW, &[E1, E2]).await;
            engine.add_request(AddRequest { start_paused: true, ..intake(first.file(), at.dl()) }).await.unwrap();
            first
        };
        let options = EngineOptions { move_completed_to: Some(done.clone()), ..Default::default() };
        engine.set_engine_options(options).await.unwrap();
        let next = at.version("next", &SHOW, &[E1, E2, E3]).await;
        engine.update_torrent(&first.hash, next.file()).await.unwrap();
        engine.pause_one(&next.hash, false).await.unwrap();
        seeding(&engine, &next.hash).await;
        let (stays, goes) = (at.dl().join("Show"), done.join("Show"));
        let there = if was_complete { &stays } else { &goes };
        wait_until("it is where it is to be", 30, || there.join(E3.0).exists()).await;
        tokio::time::sleep(Duration::from_secs(2)).await;
        check(there, &[E1, E2, E3]);
        assert_eq!(goes.exists(), !was_complete);
        engine.shutdown().await;
    }
}

/// The one file that was chosen has left, and nothing is new: it stands without files, and the plan says so.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn nothing_that_was_chosen_is_left() {
    let at = Place::new().await;
    let engine = started(&at.cfg).await;
    let first = at.version("first", &SHOW, &[E1, E2, E3]).await;
    engine.add_request(AddRequest { only_files: Some(vec![2]), ..intake(first.file(), at.dl()) }).await.unwrap();
    seeding(&engine, &first.hash).await;
    let next = at.version("next", &SHOW, &[E1, E2]).await;
    let plan = engine.update_plan(&first.hash, next.file()).await.unwrap();
    assert!(plan.leaves_none, "{plan:?}");
    engine.update_torrent(&first.hash, next.file()).await.unwrap();
    let r = row(&engine, &next.hash);
    assert_eq!((r.state.clone(), r.finished_unix, r.record.no_files), (SeedState::Paused, None, true));
    check(&at.dl().join("Show"), &[E3]);
    engine.set_only_files(&next.hash, vec![0]).await.unwrap();
    engine.pause_one(&next.hash, false).await.unwrap();
    seeding(&engine, &next.hash).await;
    check(&at.dl().join("Show"), &[E1, E3]);
    engine.shutdown().await;
}

/// The hint of the add dialog: half of what is there is in the new one, or it would lie on its files. The same files under
/// another hash are another swarm of the same release.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_looks_like_an_update() {
    let at = Place::new().await;
    let engine = started(&at.cfg).await;
    let first = at.downloaded(&engine, &SHOW, &[E1, E2]).await;
    engine.rename_path(&first.hash, vec!["E01.mkv".into()], "Pilot.mkv".into()).await.unwrap();
    let is_it = async |files: &[(&str, usize)], folder: Option<PathBuf>| {
        let files = files.iter().map(|(p, len)| (vec![(*p).to_owned()], *len as u64)).collect();
        engine.likely_update_of(&"a".repeat(40), true, files, folder).await.unwrap()
    };
    let (e1, e2) = ((E1.0, E1.2), (E2.0, E2.2));
    let found = Some(first.hash.clone());
    assert_eq!(is_it(&[e1, e2, ("E03.mkv", 5)], None).await, found);
    assert_eq!(is_it(&[e1, ("E03.mkv", 5)], None).await, found, "a renamed file counts by its name in the torrent");
    assert_eq!(is_it(&[e1, e2], Some(at.dl().join("Show"))).await, None, "the same files");
    assert_eq!(is_it(&[(E2.0, 7), ("x", 8)], None).await, None);
    assert_eq!(is_it(&[(E2.0, 7), ("x", 8)], Some(at.dl().join("Show"))).await, found, "it would write over that one");
    assert_eq!(is_it(&[(E2.0, 7), ("x", 8)], Some(at.dl())).await, None, "its files do not lie there");
    assert_eq!(is_it(&[(E2.0, 7), ("x", 8)], Some(at.tmp.path().join("other"))).await, None);
    assert_eq!(is_it(&[("x", 8)], Some(at.dl().join("Show"))).await, None);
    engine.shutdown().await;
}
