//! See `undo.rs`: the list, the files put aside and what is left after a crash. The pieces and
//! the session are in `drop_files_tests/undo.rs`.
use super::*;
use std::fs;

fn offline(root: &Path) -> Engine {
    let config = Config {
        data_dir: Some(root.join("state")),
        ..Config::default()
    };
    let probe = Arc::new(crate::SystemProbe::new(config.interface.clone()));
    Engine::start_offline(config, probe, tokio::runtime::Handle::current()).unwrap()
}

/// A download of one 4-byte file `<name>`, whose pieces nobody has.
async fn download(engine: &Engine, root: &Path, name: &str) -> String {
    let mut bytes = format!(
        "d4:infod6:lengthi4e4:name{}:{name}12:piece lengthi16384e6:pieces20:",
        name.len(),
    )
    .into_bytes();
    bytes.extend([7; 20]);
    bytes.extend(b"ee");
    let torrent = root.join(format!("{name}.torrent"));
    fs::write(&torrent, bytes).unwrap();
    let folder = root.join("in");
    fs::create_dir_all(&folder).unwrap();
    engine
        .add_request(AddRequest {
            source: Source::File(torrent),
            kind: Kind::Intake,
            folder,
            only_files: None,
            start_paused: false,
            ratio_limit: None,
            opts: Default::default(),
        })
        .await
        .unwrap()
}

async fn several(engine: &Engine, root: &Path, n: usize) -> Vec<String> {
    let mut out = Vec::new();
    for i in 0..n {
        out.push(download(engine, root, &format!("t{i:02}")).await);
    }
    out
}

/// The whole list as it is saved.
fn list(engine: &Engine) -> serde_json::Value {
    serde_json::to_value(&engine.shared.store.lock().seeds).unwrap()
}

fn saved(root: &Path) -> Vec<String> {
    let file = fs::read(root.join("state").join("seeds.json")).unwrap();
    let json: serde_json::Value = serde_json::from_slice(&file).unwrap();
    json["seeds"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["info_hash"].as_str().unwrap().to_owned())
        .collect()
}

fn aside_now(root: &Path) -> Vec<String> {
    let mut out: Vec<String> = fs::read_dir(root.join("state").join(FOLDER))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    out.sort();
    out
}

/// One torrent with everything a user can give it comes back field by field, in its place.
#[tokio::test]
async fn a_removed_torrent_comes_back_whole() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let engine = offline(root);
    let all = several(&engine, root, 3).await;
    engine
        .shared
        .edit_seed(&all[1], |s| {
            s.category = Some("Films".into());
            s.tags = vec!["a".into(), "b".into()];
            s.display_name = Some("Mine".into());
            s.uploaded_total = 12_345;
            s.downloaded_total = 4;
            s.up_limit_kib = Some(100);
            s.ratio_limit = Some(3.0);
            s.seeding_secs = 77;
            s.set_pause_reason(Some(PauseReason::Manual));
            Ok(())
        })
        .unwrap();
    engine.shared.telemetry.lock().put_days(&all[1], vec![(5, 1024)]);
    let before = list(&engine);
    let torrent = fs::read(engine.torrent_file(&all[1]).unwrap()).unwrap();

    let gone = engine.remove_many(vec![all[1].clone()], false, true).await.unwrap();
    assert_eq!((gone.done.len(), gone.failed.len()), (1, 0));
    // Removed is removed: in the list, in the saved one, for the Web API and the queue.
    assert_eq!(saved(root), [all[0].clone(), all[2].clone()]);
    assert!(engine.torrent_file(&all[1]).is_err());
    assert_eq!(aside_now(root), [format!("{}.torrent", all[1])]);
    let said = |e: &Engine| {
        let (_, events) = e.shared.telemetry.lock().events_since(0);
        events.iter().any(|x| x.kind == EventKind::Removed && !x.hidden)
    };
    assert!(said(&engine));

    let back = engine.bring_back(vec![all[1].clone()]).await.unwrap();
    assert_eq!((back.done, back.failed), (vec![all[1].clone()], vec![]));
    assert_eq!(list(&engine), before);
    assert_eq!(saved(root), all);
    assert_eq!(fs::read(engine.torrent_file(&all[1]).unwrap()).unwrap(), torrent);
    assert_eq!(engine.shared.telemetry.lock().remove_seed(&all[1]), [(5, 1024)]);
    assert!(!said(&engine), "the journal does not tell of what did not happen");
    assert!(aside_now(root).is_empty());
    // Once only.
    let again = engine.bring_back(vec![all[1].clone()]).await.unwrap();
    assert_eq!(again.failed.len(), 1);
    assert_eq!(list(&engine), before);
}

/// Forty of fifty at once: every one in its place in the list and in the queue.
#[tokio::test]
async fn forty_at_once_come_back_in_their_order() {
    let dir = tempfile::tempdir().unwrap();
    let engine = offline(dir.path());
    let all = several(&engine, dir.path(), 50).await;
    let before = list(&engine);
    let some: Vec<String> =
        all.iter().enumerate().filter(|(i, _)| i % 5 != 2).map(|(_, h)| h.clone()).collect();
    assert_eq!(some.len(), 40);
    let gone = engine.remove_many(some.clone(), false, true).await.unwrap();
    assert_eq!(gone.done.len(), 40);
    // Asked for in any order.
    let mut asked = some;
    asked.reverse();
    let back = engine.bring_back(asked).await.unwrap();
    assert_eq!((back.done.len(), back.failed.len()), (40, 0));
    assert_eq!(list(&engine), before);
    // Two removals, brought back the last one first.
    for hash in [&all[10], &all[3]] {
        engine.remove_many(vec![hash.clone()], false, true).await.unwrap();
    }
    for hash in [&all[3], &all[10]] {
        engine.bring_back(vec![hash.clone()]).await.unwrap();
    }
    assert_eq!(list(&engine), before);
}

/// Whoever took its number in the queue meanwhile stands behind it.
#[tokio::test]
async fn its_place_in_the_queue_is_its_own_again() {
    let dir = tempfile::tempdir().unwrap();
    let engine = offline(dir.path());
    let all = several(&engine, dir.path(), 2).await;
    engine.remove_many(vec![all[1].clone()], false, true).await.unwrap();
    let new = download(&engine, dir.path(), "new").await;
    let pos = |h: &str| engine.shared.seed(h).unwrap().queue_pos;
    assert_eq!(pos(&new), 1);
    engine.bring_back(vec![all[1].clone()]).await.unwrap();
    assert_eq!((pos(&all[0]), pos(&all[1]), pos(&new)), (0, 1, 2));
}

/// The program ends (or the power goes) before anybody brought it back: it stays removed, as
/// asked, and nothing of it lies about.
#[tokio::test]
async fn a_restart_in_between_leaves_it_removed() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let all = {
        let engine = offline(root);
        let all = several(&engine, root, 2).await;
        engine.remove_many(vec![all[0].clone()], false, true).await.unwrap();
        assert_eq!(aside_now(root).len(), 1);
        all
    };
    let engine = offline(root);
    assert_eq!(saved(root), [all[1].clone()]);
    assert!(engine.shared.seed(&all[0]).is_err());
    assert!(!root.join("state").join(FOLDER).exists());
    assert!(engine.torrent_file(&all[1]).is_ok());
    let back = engine.bring_back(vec![all[0].clone()]).await.unwrap();
    assert_eq!(back.failed.len(), 1);
}

/// The list cannot be written: it stays without the torrent, and the torrent can still come back.
#[tokio::test]
async fn a_list_that_cannot_be_saved_changes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let engine = offline(root);
    let all = several(&engine, root, 2).await;
    let before = list(&engine);
    engine.remove_many(vec![all[0].clone()], false, true).await.unwrap();
    let without = list(&engine);
    // A folder in the place of the list.
    let file = root.join("state").join("seeds.json");
    fs::rename(&file, root.join("held")).unwrap();
    fs::create_dir(&file).unwrap();
    fs::write(file.join("x"), b"x").unwrap();
    assert!(engine.bring_back(vec![all[0].clone()]).await.is_err());
    assert_eq!(list(&engine), without);
    assert_eq!(aside_now(root), [format!("{}.torrent", all[0])]);
    fs::remove_dir_all(&file).unwrap();
    fs::rename(root.join("held"), &file).unwrap();
    engine.bring_back(vec![all[0].clone()]).await.unwrap();
    assert_eq!(list(&engine), before);
}

/// Added again from its file meanwhile: that one stays as it is, new, and its own copy of the
/// .torrent is not taken for the one put aside, nor the other way round.
#[tokio::test]
async fn the_same_torrent_added_meanwhile_stays_the_new_one() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let engine = offline(root);
    let hash = download(&engine, root, "one").await;
    engine
        .shared
        .edit_seed(&hash, |s| {
            s.uploaded_total = 99;
            Ok(())
        })
        .unwrap();
    engine.remove_many(vec![hash.clone()], false, true).await.unwrap();
    assert_eq!(download(&engine, root, "one").await, hash);
    assert!(aside_now(root).is_empty(), "let go of at once");
    let back = engine.bring_back(vec![hash.clone()]).await.unwrap();
    assert_eq!(back.failed.len(), 1);
    assert_eq!(engine.shared.seed(&hash).unwrap().uploaded_total, 0);
    assert!(engine.torrent_file(&hash).is_ok());
    // And removed once more, the second one is what comes back.
    engine.remove_many(vec![hash.clone()], false, true).await.unwrap();
    engine.bring_back(vec![hash.clone()]).await.unwrap();
    assert!(engine.torrent_file(&hash).is_ok());
}

/// A list of an older program, two records that read one copy of a .torrent: it is never taken
/// from the one that stays, not by a removal, not by a failed return.
#[tokio::test]
async fn a_torrent_file_another_record_needs_stays_where_it_is() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let engine = offline(root);
    let all = several(&engine, root, 2).await;
    // The copy has the name of the one that goes, as any copy of its own.
    let copy = engine.torrent_file(&all[0]).unwrap();
    engine
        .shared
        .edit_seed(&all[1], |s| {
            s.torrent_file = copy.clone();
            Ok(())
        })
        .unwrap();
    let before = list(&engine);
    engine.remove_many(vec![all[0].clone()], false, true).await.unwrap();
    assert!(copy.is_file(), "the other one reads it");
    engine.bring_back(vec![all[0].clone()]).await.unwrap();
    assert!(copy.is_file());
    assert_eq!(list(&engine), before);
    // Gone for good, by its time or by a new one: still there.
    engine.remove_many(vec![all[0].clone()], false, true).await.unwrap();
    engine.shared.let_go_of(&all[0]);
    assert!(copy.is_file() && aside_now(root).is_empty());
}

/// Another download has its files by now: two would write into one.
#[tokio::test]
async fn files_taken_by_another_download_keep_it_out() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let engine = offline(root);
    let hash = download(&engine, root, "same").await;
    engine.remove_many(vec![hash.clone()], false, true).await.unwrap();
    // The same file name, another torrent.
    let mut bytes = b"d4:infod6:lengthi5e4:name4:same12:piece lengthi16384e6:pieces20:".to_vec();
    bytes.extend([9; 20]);
    bytes.extend(b"ee");
    fs::write(root.join("other.torrent"), bytes).unwrap();
    let other = engine
        .add_request(AddRequest {
            source: Source::File(root.join("other.torrent")),
            kind: Kind::Intake,
            folder: root.join("in"),
            only_files: None,
            start_paused: false,
            ratio_limit: None,
            opts: Default::default(),
        })
        .await
        .unwrap();
    let back = engine.bring_back(vec![hash.clone()]).await.unwrap();
    assert_eq!(back.failed.len(), 1, "{back:?}");
    assert_eq!(saved(root), std::slice::from_ref(&other));
    assert_eq!(aside_now(root), [format!("{hash}.torrent")], "it can still come back");
    engine.remove_many(vec![other], false, true).await.unwrap();
    assert_eq!(engine.bring_back(vec![hash.clone()]).await.unwrap().done, [hash]);
}

/// The Web API, a script, a share limit, the older window, and whatever takes files along:
/// removed as before, nothing is put aside.
#[tokio::test]
async fn only_the_windows_removal_can_be_taken_back() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let engine = offline(root);
    let all = several(&engine, root, 4).await;
    let copies: Vec<PathBuf> = all.iter().map(|h| engine.torrent_file(h).unwrap()).collect();
    // `torrents/delete` of the Web API, `DELETE` of the HTTP API, one alone, with the files.
    engine.remove_many(vec![all[0].clone()], false, false).await.unwrap();
    engine.remove_unattended(&all[1], false).await.unwrap();
    engine.remove(&all[2], false).await.unwrap();
    fs::write(root.join("in").join("t03"), b"data").unwrap();
    engine.remove_many(vec![all[3].clone()], true, true).await.unwrap();
    assert!(copies.iter().all(|c| !c.exists()));
    assert!(!root.join("in").join("t03").exists());
    assert!(engine.shared.kept.lock().is_empty() && aside_now(root).is_empty());
    let back = engine.bring_back(all).await.unwrap();
    assert_eq!((back.done.len(), back.failed.len()), (0, 4));
    assert!(saved(root).is_empty());
}

/// After ten minutes it is gone for good.
#[tokio::test]
async fn the_time_to_take_it_back_ends() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let engine = offline(root);
    let all = several(&engine, root, 2).await;
    engine.remove_many(all.clone(), false, true).await.unwrap();
    engine.shared.let_go_of_old();
    assert_eq!(engine.shared.kept.lock().len(), 2, "not yet");
    engine.shared.kept.lock()[0].gone = Instant::now().checked_sub(KEPT_FOR).unwrap();
    engine.shared.let_go_of_old();
    for _ in 0..200 {
        if aside_now(root).len() == 1 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(aside_now(root), [format!("{}.torrent", all[1])]);
    let back = engine.bring_back(all.clone()).await.unwrap();
    assert_eq!(back.done, [all[1].clone()]);
}

/// Its session was paused, or went on, while it was away: it does what the others do.
#[tokio::test]
async fn it_follows_the_sessions_pause_of_now() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let engine = offline(root);
    let all = several(&engine, root, 2).await;
    let why = |h: &str| engine.shared.seed(h).unwrap().pause_reason;
    engine.remove_many(vec![all[0].clone()], false, true).await.unwrap();
    engine.pause_session(Some(Kind::Intake), true).await.unwrap();
    engine.bring_back(vec![all[0].clone()]).await.unwrap();
    assert_eq!(why(&all[0]), why(&all[1]));
    assert_eq!(why(&all[0]), Some(PauseReason::Session));
    engine.remove_many(vec![all[0].clone()], false, true).await.unwrap();
    engine.pause_session(Some(Kind::Intake), false).await.unwrap();
    engine.bring_back(vec![all[0].clone()]).await.unwrap();
    assert_ne!(why(&all[0]), Some(PauseReason::Session));
}
