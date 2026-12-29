//! Links as they come from the web, from their files to the add.

use bolttorrent_core::{AddOptions, AddRequest, Category, Engine, Kind, Source};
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
    let looking = engine.preview_any(Kind::Intake, Source::Magnet(link), None);
    let looking = tokio::spawn(async move { looking.await.map(|p| p.info_hash) });
    wait_until("its own tracker is asked", 20, || !theirs.announces_for(&other).is_empty()).await;
    assert!(own.announces_for(&other).is_empty());
    looking.abort();
    engine.shutdown().await;
}

/// Issue #127: such a link is taken as the magnet link it leads to, with all that was chosen for it.
/// It is opened once, for it may work only once.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_link_that_redirects_to_a_magnet_is_that_magnet() {
    init_logs();
    let tmp = tempfile::tempdir().unwrap();
    let tracker = FakeTracker::start().await;
    let one = make_single(tmp.path(), 1, &tracker).await;
    let two = make_single(tmp.path(), 2, &tracker).await;
    let (_one, _two) = (serve(&one, &tracker).await, serve(&two, &tracker).await);
    let magnet = |hash: &str| format!("magnet:?xt=urn:btih:{hash}&dn=x&so=0&tr={}", tracker.url());
    let http = FakeHttp::start(vec![
        ("/one", HttpReply::Redirect("/there".into())),
        ("/there", HttpReply::Redirect(magnet(&one.hash))),
        ("/two", HttpReply::Redirect(magnet(&two.hash).replacen('?', "%3F", 1))),
        ("/bad", HttpReply::Redirect("magnet:?dn=x".into())),
    ])
    .await;
    let cfg = test_config(tmp.path());
    let engine = Engine::start(cfg.clone(), FakeProbe::new(&cfg.interface, true), Handle::current()).unwrap();
    wait_until("downloads are up", 20, || engine.snapshot().intake_link.is_up()).await;
    engine.set_categories(vec![Category::new("Films", None)]).await.unwrap();

    let link = |path: &str| Source::Url(format!("http://{}{path}", http.addr));
    let folder = tmp.path().join("dl");
    let chosen = |source| AddRequest {
        start_paused: true,
        opts: AddOptions { category: Some("Films".into()), ..AddOptions::default() },
        ..intake(source, folder.clone())
    };
    let asked = |path: &str| http.hits.lock().iter().filter(|(p, _)| p == path).count();
    // Asked past the session: a program of this computer.
    let seen = engine.preview_any(Kind::Intake, link("/one"), None).await.unwrap();
    assert_eq!((&seen.info_hash, seen.select_only, seen.direct), (&one.hash, Some(vec![0]), None));
    assert_eq!(engine.add_any(chosen(link("/one"))).await.unwrap(), one.hash);
    assert_eq!((asked("/one"), asked("/there")), (1, 1));
    // Through the session, on its adapter; without a dialog, as RSS and the Web API do.
    engine.set_intake_adapter(Some(loopback_adapter_name())).await.unwrap();
    wait_until("downloads are up again", 20, || engine.snapshot().intake_link.is_up()).await;
    assert_eq!(engine.add_request(chosen(link("/two"))).await.unwrap(), two.hash);
    for hash in [&one.hash, &two.hash] {
        let r = row(&engine, hash);
        assert_eq!((r.category.as_deref(), r.pause_reason.is_some()), (Some("Films"), true));
        assert_eq!(r.folder, folder);
        assert_eq!(engine.trackers(hash).unwrap()[0].url, tracker.url());
    }
    let e = engine.add_any(chosen(link("/bad"))).await.unwrap_err();
    assert!(format!("{e:#}").contains("Invalid magnet link"), "{e:#}");
    engine.shutdown().await;
}

/// Issue #186: a site that writes its list of trackers as one string, and a line break after the torrent. It was
/// "not a .torrent file, or damaged"; it downloads from its main tracker, and is there after a restart.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_torrent_a_site_wrote_a_little_wrong_downloads() {
    init_logs();
    let tmp = tempfile::tempdir().unwrap();
    let tracker = FakeTracker::start().await;
    let one = make_single(tmp.path(), 1, &tracker).await;
    let _seed = serve(&one, &tracker).await;
    let (url, right) = (tracker.url(), std::fs::read(&one.torrent_file).unwrap());
    let list = format!("13:announce-listll{}:{url}ee", url.len());
    let at = right.windows(list.len()).position(|w| w == list.as_bytes()).unwrap();
    let string = format!("{url},{url}");
    let wrong = format!("13:announce-list{}:{string}", string.len());
    let bytes = [&right[..at], wrong.as_bytes(), &right[at + list.len()..], b"\r\n"].concat();
    let file = tmp.path().join("site.torrent");
    std::fs::write(&file, bytes).unwrap();

    let cfg = test_config(tmp.path());
    let engine = Engine::start(cfg.clone(), FakeProbe::new(&cfg.interface, true), Handle::current()).unwrap();
    wait_until("downloads are up", 20, || engine.snapshot().intake_link.is_up()).await;
    let folder = tmp.path().join("dl");
    let hash = engine.add_request(intake(Source::File(file), folder.clone())).await.unwrap();
    assert_eq!(hash, one.hash);
    let trackers = |engine: &Engine| engine.trackers(&hash).unwrap().into_iter().map(|t| t.url).collect::<Vec<_>>();
    wait_until("it is downloaded", 30, || row(&engine, &hash).finished).await;
    assert_eq!(trackers(&engine), vec![url.clone()]);
    assert!(std::fs::read(folder.join("payload-1.bin")).unwrap() == std::fs::read(&one.source_file).unwrap());
    engine.shutdown().await;

    let engine = Engine::start(cfg.clone(), FakeProbe::new(&cfg.interface, true), Handle::current()).unwrap();
    wait_until("downloads are up again", 20, || engine.snapshot().intake_link.is_up()).await;
    wait_until("it is there again", 20, || engine.trackers(&hash).is_ok_and(|t| !t.is_empty())).await;
    assert_eq!(trackers(&engine), [url]);
    wait_until("and whole", 20, || row(&engine, &hash).finished).await;
    engine.shutdown().await;
}
