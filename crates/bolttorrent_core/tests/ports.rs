//! Issue #69: "Peers in total" is changed while the sessions run. Nothing starts again for it, so
//! the port, the peers that fit and what they are sending all stay.

mod common;

use std::{path::Path, sync::Arc, time::Duration};

use bolttorrent_core::{Engine, EngineOptions, EventKind, Source};
use common::*;
use librqbit::{AddTorrent, AddTorrentOptions, Session};

/// Somebody who downloads the torrent from the engine, slowly.
async fn leecher(engine: &Engine, torrent: &SingleTorrent, to: &Path) -> Arc<Session> {
    let session = Session::new_with_opts(to.to_owned(), local_peer_options()).await.unwrap();
    let peers = vec![([127, 0, 0, 1], intake_port(engine)).into()];
    session
        .add_torrent(
            AddTorrent::from_bytes(std::fs::read(&torrent.torrent_file).unwrap()),
            Some(AddTorrentOptions { initial_peers: Some(peers), ..Default::default() }),
        )
        .await
        .unwrap();
    session
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_new_limit_of_peers_starts_nothing_again() {
    let tmp = tempfile::tempdir().unwrap();
    let cfg = test_config(tmp.path());
    let tracker = FakeTracker::start().await;
    let engine = Engine::start(
        cfg.clone(),
        FakeProbe::new(&cfg.interface, true),
        tokio::runtime::Handle::current(),
    )
    .unwrap();
    wait_link(&engine).await;
    let torrent = make_single(tmp.path(), 1, &tracker).await;
    let folder = torrent.source_file.parent().unwrap().to_owned();
    engine.add_request(intake(Source::File(torrent.torrent_file.clone()), folder)).await.unwrap();
    // So slow that nobody is done before the test is.
    engine.set_torrent_limits(&torrent.hash, Some(16), None, None).await.unwrap();
    let peers = || row(&engine, &torrent.hash).peers.len();
    let mut others = Vec::new();
    for i in 0..4 {
        others.push(leecher(&engine, &torrent, &tmp.path().join(format!("peer-{i}"))).await);
    }
    wait_until("four peers", 20, || peers() == 4).await;
    let port = intake_port(&engine);
    let limit = |peer_limit_global| {
        engine.set_engine_options(EngineOptions { peer_limit_global, ..Default::default() })
    };

    limit(Some(2)).await.unwrap();
    assert_eq!(intake_port(&engine), port, "up all the time");
    wait_until("two of them are let go", 10, || peers() == 2).await;
    others.push(leecher(&engine, &torrent, &tmp.path().join("peer-4")).await);
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert_eq!(peers(), 2, "no room for another");

    limit(None).await.unwrap();
    others.push(leecher(&engine, &torrent, &tmp.path().join("peer-5")).await);
    wait_until("there is room again", 10, || peers() >= 3).await;
    assert_eq!(intake_port(&engine), port);
    let lost = engine.events().iter().any(|e| e.kind == EventKind::PortFallback);
    assert!(!lost && engine.snapshot().settings.intake_port_lost.is_none());
    engine.shutdown().await;
}
