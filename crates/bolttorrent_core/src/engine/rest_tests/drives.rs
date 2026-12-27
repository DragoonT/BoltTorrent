//! Issue #116: the drive of a download is not mounted, and the folder it is mounted on is an ordinary one.

use super::*;
use crate::disk::MOUNTS;

fn mount(drive: &Path, there: bool) {
    let mut mounts = MOUNTS.lock();
    mounts.retain(|(d, _)| d != drive);
    mounts.push((drive.to_owned(), there));
}

/// A download at 0 % and one with a file there, on a drive that goes between two starts. The first makes nothing in its
/// place, not after a resume either, and goes on when the drive is back. One added while the drive was away downloads.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn nothing_is_made_in_the_place_of_a_drive_that_is_away() {
    let dir = tempfile::tempdir().unwrap();
    let mut b = Bench::new(dir.path(), 1).await;
    let drive = b.root.join("in");
    mount(&drive, true);
    let made = [files(700), files(710), files(720)];
    let new = listed_real(&b.engine, &b.root, "New", &made[0], 1).await;
    let other = listed_real(&b.engine, &b.root, "Other", &made[1], 2).await;
    let late = listed_real(&b.engine, &b.root, "Late", &made[2], 3).await;
    let peer = b.seeder(&new, &made[0]).await;
    let other_peer = b.seeder(&other, &made[1]).await;
    let late_peer = b.seeder(&late, &made[2]).await;
    let _ = std::fs::remove_dir_all(&drive);
    b.attach(&new, Vec::new()).await;
    b.until("it runs", || b.handle(&new).live().is_some()).await;
    assert_eq!(b.sh().seed(&new.info_hash).unwrap().drive.as_deref(), Some(&*drive));
    let text = serde_json::to_string(&b.sh().seed(&new.info_hash).unwrap()).unwrap();
    assert!(serde_json::from_str::<Seed>(&text).unwrap().drive.is_some());

    // The next start, without it.
    let leave = async |seed: &Seed| {
        let id = TorrentIdOrHash::Hash(Id20::from_str(&seed.info_hash).unwrap());
        b.sessions.get(Kind::Intake).unwrap().forget_keep_fastresume(id).await.unwrap();
        b.sh().telemetry.lock().observed.remove(&seed.info_hash);
    };
    leave(&new).await;
    std::fs::remove_dir_all(&drive).unwrap();
    mount(&drive, false);
    b.attach(&new, vec![peer]).await;
    for _ in 0..2 {
        b.tick().await;
        let row = b.row(&new);
        assert_eq!(row.state, SeedState::Error);
        assert!(row.error.unwrap().contains("Is its drive connected?"));
        assert!(!drive.exists());
        b.engine.set_paused(&new.info_hash, false).await.unwrap();
    }

    // Added now, it is an ordinary folder.
    b.attach(&other, vec![other_peer]).await;
    b.until("it downloads", || b.row(&other).finished).await;
    assert!(b.sh().seed(&other.info_hash).unwrap().drive.is_none() && !new.folder.exists());

    // Back again.
    mount(&drive, true);
    b.engine.set_paused(&new.info_hash, false).await.unwrap();
    b.until("it runs again", || b.handle(&new).live().is_some()).await;
    b.meet(&new, peer).await;
    b.until("complete", || b.row(&new).finished).await;
    b.assert_whole(&new, &made[0]);

    // Its files are there without the drive: the drives were put together another way.
    leave(&new).await;
    mount(&drive, false);
    b.attach(&new, Vec::new()).await;
    b.until("it seeds", || b.row(&new).state == SeedState::Seeding).await;

    // Paused, and the drive goes while nobody looks: a resume makes nothing either.
    mount(&drive, true);
    b.sh().store.lock().find_mut(&late.info_hash).unwrap().set_pause_reason(Some(PauseReason::Manual));
    b.attach(&late, vec![late_peer]).await;
    b.sh().paused_checks.lock().insert(late.info_hash.clone());
    b.until("checked", || matches!(b.handle(&late).stats().state, TorrentStatsState::Paused)).await;
    mount(&drive, false);
    b.engine.set_paused(&late.info_hash, false).await.unwrap();
    for _ in 0..50 {
        b.tick().await;
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert!(!late.folder.exists());
    MOUNTS.lock().retain(|(d, _)| *d != drive);
    b.stop().await;
}
