//! Links as they come from the web, from their files to the add.

use bolttorrent_core::{AddRequest, Engine, Source};
use tokio::runtime::Handle;

use crate::common::*;

/// Issue #124: a link that names no tracker is asked of the trackers the user adds to new
/// downloads; one that names its own is not.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_users_trackers_find_the_files_of_a_link_without_any() {
    init_logs();
    let tmp = tempfile::tempdir().unwrap();
    let (own, theirs) = (FakeTracker::start().await, FakeTracker::start().await);
    let public = make_single(tmp.path(), 1, &own).await;
    let _seed = serve(&public, &own).await;

    let cfg = test_config(tmp.path());
    let engine = Engine::start(cfg.clone(), FakeProbe::new(&cfg.interface, true), Handle::current()).unwrap();
    wait_until("downloads are up", 20, || engine.snapshot().intake_link.is_up()).await;
    let net = bolttorrent_core::NetExtras {
        add_trackers_enabled: true,
        add_trackers: own.url(),
        ..engine.snapshot().settings.net.clone()
    };
    engine.set_net_extras(net).await.unwrap();
    wait_until("downloads are up again", 20, || engine.snapshot().intake_link.is_up()).await;

    let paused = |link: String| AddRequest {
        start_paused: true,
        ..intake(Source::Magnet(link), tmp.path().join("dl"))
    };
    let hash = engine.add_request(paused(format!("magnet:?xt=urn:btih:{}", public.hash))).await.unwrap();
    let trackers = |hash: &str| engine.trackers(hash).unwrap().into_iter().map(|t| t.url).collect::<Vec<_>>();
    assert_eq!((&hash, trackers(&hash)), (&public.hash, vec![own.url()]));
    // It came with the add, as for any public download. What was found names no tracker, and a
    // private torrent would be left without the user's.
    let found = engine.cached_torrent(&hash).unwrap();
    assert!(!String::from_utf8_lossy(&found).contains("announce"));

    let other = "ab".repeat(20);
    let link = format!("magnet:?xt=urn:btih:{other}&tr={}", theirs.url());
    let looking = engine.preview_any(bolttorrent_core::Kind::Intake, Source::Magnet(link), None);
    let looking = tokio::spawn(async move { looking.await.map(|p| p.info_hash) });
    wait_until("its own tracker is asked", 20, || !theirs.announces_for(&other).is_empty()).await;
    assert!(own.announces_for(&other).is_empty());
    looking.abort();
    engine.shutdown().await;
}
