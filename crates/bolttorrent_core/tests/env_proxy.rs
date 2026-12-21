//! A proxy that the system gives every program (HTTP_PROXY) does not stand between Intake and a
//! local indexer. Alone in its own test program: the environment is the whole process's, and the
//! other tests must not go through the proxy set here.
#![cfg(any(windows, target_os = "macos"))]

mod common;

use common::*;
use bolttorrent_core::{AddRequest, Engine, Source};
use tokio::runtime::Handle;

/// The proxy here answers nobody, so a link sent through it would fail; Intake has no proxy of
/// its own in the settings.
#[test]
fn intake_fetches_local_links_past_the_proxy_of_the_environment() {
    let dead = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap();
    // SAFETY: the only thread of this program that runs yet; the runtime starts below.
    unsafe {
        for name in ["HTTP_PROXY", "http_proxy", "ALL_PROXY", "all_proxy"] {
            std::env::set_var(name, format!("http://{dead}"));
        }
        for name in ["NO_PROXY", "no_proxy"] {
            std::env::remove_var(name);
        }
    }
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .enable_all()
        .build()
        .unwrap();
    runtime.block_on(async {
        init_logs();
        let tmp = tempfile::tempdir().unwrap();
        let tracker = FakeTracker::start().await;
        let tor = make_single(tmp.path(), 1, &tracker).await;
        let http = FakeHttp::start(vec![(
            "/dl/1.torrent",
            HttpReply::Body(std::fs::read(&tor.torrent_file).unwrap()),
        )])
        .await;
        let cfg = test_config(tmp.path());
        let engine = Engine::start(
            cfg.clone(),
            FakeProbe::new(&cfg.interface, true),
            Handle::current(),
        )
        .unwrap();
        wait_link(&engine).await;
        wait_until("Intake is up", 15, || engine.snapshot().intake_link.is_up()).await;
        let hash = engine
            .add_request(AddRequest {
                start_paused: true,
                ..intake(
                    Source::Url(format!("http://{}/dl/1.torrent", http.addr)),
                    tmp.path().join("dl"),
                )
            })
            .await
            .unwrap();
        assert_eq!(hash, tor.hash);
        engine.shutdown().await;
    });
}
