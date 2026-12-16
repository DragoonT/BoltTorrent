use super::storage_tests::setup;
use super::*;
use std::fs;

#[tokio::test]
async fn restart_uses_the_durable_folder_and_keeps_partial_extensions() {
    for committed in [false, true] {
        let (dir, engine, hash) = setup().await;
        let from = dir.path().join("in");
        let to = dir.path().join("out");
        fs::write(from.join("file.!qB"), b"data").unwrap();
        let journal = Journal::begin(
            engine.data_dir(),
            &hash,
            &from,
            &to,
            &[("file.!qB".into(), 4)],
        )
        .unwrap();
        journal.transfer(true, "file").unwrap();
        if committed {
            engine
                .shared
                .edit_seed(&hash, |s| {
                    s.folder = to.clone();
                    Ok(())
                })
                .unwrap();
        }
        drop(engine);
        let reopened = super::storage_tests::offline(dir.path());
        let expected = if committed { &to } else { &from };
        assert_eq!(reopened.shared.seed(&hash).unwrap().folder, *expected);
        assert_eq!(fs::read(expected.join("file.!qB")).unwrap(), b"data");
        assert!(
            !reopened
                .data_dir()
                .join(format!("moves/{hash}.json"))
                .exists()
        );
        assert_eq!(from.join("file.!qB").exists(), !committed);
        assert_eq!(to.join("file.!qB").exists(), committed);
    }
}

#[tokio::test]
async fn recovery_rejects_replaced_destination_and_unrelated_manifest_entries() {
    let (dir, engine, hash) = setup().await;
    let from = dir.path().join("in");
    let to = dir.path().join("out");
    fs::write(from.join("file"), b"data").unwrap();
    let journal =
        Journal::begin(engine.data_dir(), &hash, &from, &to, &[("file".into(), 4)]).unwrap();
    journal.transfer(true, "file").unwrap();
    fs::rename(to.join("file"), to.join("other")).unwrap();
    fs::write(to.join("file"), b"keep").unwrap();
    assert!(journal::recover_all(&engine.shared).is_err());
    assert_eq!(fs::read(to.join("file")).unwrap(), b"keep");
    assert!(!from.join("file").exists());
    journal.clear().unwrap();
    Journal::begin(engine.data_dir(), &hash, &to, &from, &[("other".into(), 4)]).unwrap();
    assert!(journal::recover_all(&engine.shared).is_err());
    assert_eq!(fs::read(to.join("other")).unwrap(), b"data");
}

#[test]
fn a_different_volume_at_the_same_path_never_receives_the_rollback() {
    let dir = tempfile::tempdir().unwrap();
    let from = dir.path().join("in");
    let to = dir.path().join("out");
    fs::create_dir(&from).unwrap();
    fs::write(from.join("one"), b"1234").unwrap();
    let plan = Journal::begin(dir.path(), "move", &from, &to, &[("one".into(), 4)]).unwrap();
    plan.transfer(true, "file").unwrap();
    let mut json = serde_json::to_value(&plan).unwrap();
    let id = json["volumes"][0].as_u64().unwrap();
    json["volumes"][0] = serde_json::json!(id ^ 1);
    let different: Journal = serde_json::from_value(json).unwrap();
    assert!(different.transfer(false, "file").is_err());
    assert_eq!(fs::read(to.join("one")).unwrap(), b"1234");
    assert!(!from.join("one").exists());
}

#[test]
fn interrupted_batch_can_retry_when_the_destination_returns() {
    interrupted_batch(None);
}

#[test]
#[ignore = "requires BOLTTORRENT_TEST_VOLUME on a different drive"]
fn real_two_volume_recovery() {
    let base = PathBuf::from(std::env::var_os("BOLTTORRENT_TEST_VOLUME").unwrap());
    interrupted_batch(Some(&base));
}

fn interrupted_batch(volume: Option<&Path>) {
    let root = tempfile::tempdir().unwrap();
    let second = tempfile::tempdir_in(volume.unwrap_or(root.path())).unwrap();
    let from = root.path().join("in");
    let to = second.path().join("out");
    let away = second.path().join("detached");
    fs::create_dir(&from).unwrap();
    fs::create_dir(&to).unwrap();
    let files = vec![(PathBuf::from("one"), 4), (PathBuf::from("two"), 4)];
    fs::write(from.join("one"), b"1234").unwrap();
    fs::write(from.join("two"), b"5678").unwrap();
    let plan = Journal::begin(root.path(), "move", &from, &to, &files).unwrap();
    let mut progress = MoveProgress {
        name: "batch",
        total: 8,
        done: 0,
        logged: Instant::now(),
        share: &plan.share,
    };
    move_file(
        &from.join("one"),
        &to.join("one"),
        &mut progress,
        Some(&plan.receipt(0, true)),
    )
    .unwrap();
    assert_eq!(plan.receipt(0, true).exists(), volume.is_some());
    fs::rename(&to, &away).unwrap();
    assert!(plan.transfer(false, "batch").is_err());
    assert_eq!(fs::read(from.join("two")).unwrap(), b"5678");
    fs::rename(&away, &to).unwrap();
    plan.transfer(false, "batch").unwrap();
    plan.transfer(false, "batch").unwrap();
    plan.clear().unwrap();
    assert_eq!(fs::read(from.join("one")).unwrap(), b"1234");
    assert_eq!(fs::read(from.join("two")).unwrap(), b"5678");
    assert_eq!(fs::read_dir(root.path().join("moves")).unwrap().count(), 0);
}
