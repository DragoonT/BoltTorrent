//! The one test here that takes a whole minute, for that is the shortest limit there is. The tests begin in the order of
//! the alphabet, and this name is the first of them: the others run beside it instead of being waited for by it.

use crate::{
    common::*,
    share_limits::{add_download, event_text, start},
};
use bolttorrent_core::{EventKind, SeedState, ShareSettings};

/// A minute seeding without any upload reaches an inactive limit of one minute; the global
/// value applies to a download that follows the global limits.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_inactive_seeding_time_stops_an_idle_download() {
    init_logs();
    let tmp = tempfile::tempdir().unwrap();
    let tracker = FakeTracker::start().await;
    let tor = make_single(tmp.path(), 1, &tracker).await;
    let source = serve(&tor, &tracker).await;
    let engine = start(&test_config(tmp.path())).await;
    engine
        .set_share_settings(ShareSettings {
            inactive_mins: Some(1),
            ..ShareSettings::default()
        })
        .await
        .unwrap();
    let hash = add_download(&engine, &tor.torrent_file, &tmp.path().join("dl")).await;
    assert_eq!(row(&engine, &hash).inactive_limit_mins, Some(1));
    wait_until("seeding", 30, || {
        row(&engine, &hash).state == SeedState::Seeding
    })
    .await;
    wait_until("the idle time is counted", 10, || {
        row(&engine, &hash).idle_secs >= 2
    })
    .await;
    assert_eq!(row(&engine, &hash).state, SeedState::Seeding);
    wait_until("stopped after a minute without upload", 90, || {
        row(&engine, &hash).state == SeedState::Done
    })
    .await;
    assert!(row(&engine, &hash).idle_secs >= 60);
    assert_eq!(
        event_text(&engine, &hash, EventKind::RatioReached).as_deref(),
        Some("Inactive seeding time limit reached")
    );
    engine.shutdown().await;
    source.stop().await;
}
