//! Issue #176: a torrent removed with its files and added again.

use super::{drop_files::tests::World, *};

const FILES: &[(&str, usize)] = &[("a.bin", 300_000), ("b.bin", 300_000), ("c.bin", 300_000)];

fn again(w: &World, start_paused: bool) -> AddRequest {
    AddRequest {
        source: Source::File(w.root().join("Pack.torrent")),
        kind: Kind::Intake,
        folder: w.root().join("dl"),
        only_files: None,
        start_paused,
        ratio_limit: None,
        opts: Default::default(),
    }
}

/// The guard stands for a deletion that still runs, one that begins behind the lock too.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn files_still_being_deleted_are_waited_for_and_then_refused() {
    let w = World::listed(FILES, Default::default()).await;
    let seed = w.seed();
    let meta = w.sh().metainfo(&w.hash).unwrap();
    w.engine().remove(&w.hash, false).await.unwrap();
    let guard = w.sh().op_lock.lock().await;
    let add = w.engine().add_request(again(&w, true));
    let ends = async {
        // It is past its first look and waits for the lock.
        tokio::time::sleep(Duration::from_millis(300)).await;
        w.sh().reserve_deletion(&seed, &meta);
        drop(guard);
        tokio::time::sleep(Duration::from_millis(600)).await;
        assert!(w.sh().seed(&w.hash).is_err(), "not over files that are being deleted");
        w.sh().deleting.lock().clear();
    };
    let (added, ()) = tokio::join!(add, ends);
    added.unwrap();

    w.engine().remove(&w.hash, false).await.unwrap();
    w.sh().reserve_deletion(&seed, &meta);
    let refused = w.engine().add_request(again(&w, true)).await.unwrap_err();
    assert!(refused.to_string().contains("still being deleted"), "{refused:#}");
}
