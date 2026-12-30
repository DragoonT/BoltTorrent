//! Issue #195: a number is in force and saved while another command holds `op_lock`, and the last one wins.
use super::*;
use crate::{
    engine::{check_queue::tests::session_with_slots, moves::storage_tests},
    share::{LimitChoice, SeedLimits, ShareAction, ShareSettings},
    speed_rules::PeerRules,
    store::{saves_fail_after, saves_work_again, stalled::Stalled},
};
use futures::poll;
use std::pin::pin;

fn kib(n: u32) -> Option<NonZeroU32> {
    NonZeroU32::new(n * 1024)
}

/// Its answer, which must not wait for whoever holds `op_lock`.
async fn at_once<T>(what: &str, answer: impl Future<Output = anyhow::Result<T>>) -> T {
    let answer = tokio::time::timeout(Duration::from_secs(20), answer).await;
    answer.unwrap_or_else(|_| panic!("{what} waited for its turn")).unwrap()
}

/// A finished download in a session, and a session of Air's beside it.
async fn running() -> (tempfile::TempDir, Engine, String, Sessions) {
    let (dir, engine, hash) = storage_tests::setup().await;
    let sh = engine.shared.clone();
    let sessions = Sessions {
        air: Some(session_with_slots(dir.path(), "session", 0).await),
        intake: Some(session_with_slots(dir.path(), "session-intake", 0).await),
    };
    sh.view.lock().sessions = sessions.clone();
    let seed = sh.seed(&hash).unwrap();
    sh.attach(sessions.intake.as_ref().unwrap(), &seed, Vec::new(), false).await;
    (dir, engine, hash, sessions)
}

fn saved(engine: &Engine) -> Store {
    Store::load(engine.data_dir().join("seeds.json")).unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn numbers_do_not_wait_for_a_long_command() {
    let (_dir, engine, hash, sessions) = running().await;
    let sh = engine.shared.clone();
    let (air, intake) = (sessions.air.clone().unwrap(), sessions.intake.clone().unwrap());
    let handle = torrent_handle(Some(&intake), &hash).unwrap();
    let speeds = || (sh.upload_limiter.get_upload_bps(), intake.ratelimits.get_download_bps());
    let shown = || engine.snapshot().settings.clone();

    let long_command = sh.op_lock.lock().await;
    at_once("the limits", engine.set_limits(Some(500), Some(600))).await;
    assert_eq!(speeds(), (kib(500), kib(600)));
    assert_eq!((shown().upload_limit_kib, shown().download_limit_kib), (Some(500), Some(600)));
    assert_eq!(saved(&engine).settings.upload_limit_kib, Some(500));

    at_once("the limits of Quiet mode", engine.set_alt_limits(Some(50), Some(60))).await;
    assert_eq!(speeds(), (kib(500), kib(600)), "it is off");
    at_once("Quiet mode", engine.set_speed_mode(SpeedMode::Quiet)).await;
    assert_eq!(speeds(), (kib(50), kib(60)));
    at_once("its limits while it is on", engine.set_alt_limits(Some(70), Some(80))).await;
    assert_eq!(speeds(), (kib(70), kib(80)));
    assert_eq!(shown().speed_mode, SpeedMode::Quiet);

    let rules = PeerRules { max_peer_requests: Some(77), ..PeerRules::default() };
    at_once("the rules for peers", engine.set_peer_rules(rules)).await;
    for session in [&air, &intake] {
        assert_eq!(session.peer_rules().max_peer_requests, Some(77));
    }
    let pex = intake.pex();
    at_once("PEX", engine.set_pex(!pex)).await;
    assert_eq!(intake.pex(), !pex);

    at_once("limits of a torrent", engine.set_torrent_limits(&hash, Some(30), Some(40), Some(5))).await;
    let own = LimitsConfig { upload_bps: kib(30), download_bps: kib(40) };
    assert_eq!((handle.ratelimits(), handle.peer_limit()), (own, Some(5)));
    assert_eq!(engine.snapshot().torrents[0].up_limit_kib, Some(30));
    assert_eq!(saved(&engine).seeds[0].down_limit_kib, Some(40));

    let share = ShareSettings { action: ShareAction::SuperSeed, ..Default::default() };
    at_once("the share limits", engine.set_share_settings(share.clone())).await;
    at_once("the ratio", engine.set_default_ratio(Some(3.0))).await;
    at_once("how many at once", engine.set_max_active(7)).await;
    let options = EngineOptions { default_seed_time_mins: Some(90), max_active_seeds: Some(4), ..Default::default() };
    at_once("options that are numbers", engine.set_engine_options(options)).await;
    let now = shown();
    assert_eq!((now.share, now.default_ratio_limit, now.max_active_downloads), (share, Some(3.0), 7));
    assert_eq!((now.default_seed_time_mins, now.max_active_seeds), (Some(90), Some(4)));

    let limits = SeedLimits { ratio: LimitChoice::Own(9.0), ..Default::default() };
    at_once("share limits of a torrent", engine.set_share_limits(&hash, limits)).await;
    assert_eq!(saved(&engine).seeds[0].share_limits(), limits);
    at_once("its action kept", engine.keep_at_limit(vec![hash.clone()])).await;
    assert_eq!(sh.seed(&hash).unwrap().share.action, Some(ShareAction::SuperSeed));

    // Where files go is for its turn.
    let mut adding = pin!(sh.settings_in_turn(|s| {
        s.adding.add_to_top = true;
        Ok(())
    }));
    assert!(poll!(&mut adding).is_pending());
    assert!(!sh.store.lock().settings.adding.add_to_top);
    drop(long_command);
    adding.await.unwrap();
    assert!(sh.store.lock().settings.adding.add_to_top);
    air.stop().await;
    intake.stop().await;
}

/// What a new share limit means for a torrent that stands at the old one comes with the next look.
#[tokio::test]
async fn the_queue_follows_a_share_limit_when_its_turn_comes() {
    let (_dir, engine, hash) = storage_tests::setup().await;
    let sh = engine.shared.clone();
    let own = |ratio| SeedLimits { ratio: LimitChoice::Own(ratio), ..Default::default() };
    sh.edit_seed(&hash, |s| {
        s.finished_unix = Some(1);
        s.uploaded_total = s.total_bytes * 2;
        s.set_share_limits(own(9.0));
        Ok(())
    })
    .await
    .unwrap();
    let reason = || sh.seed(&hash).unwrap().pause_reason;
    let long_command = sh.op_lock.lock().await;
    at_once("a lower limit", engine.set_share_limits(&hash, own(1.0))).await;
    assert_eq!(reason(), None);
    drop(long_command);
    sh.tick().await;
    assert_eq!(reason(), Some(PauseReason::Ratio));
    let _long_command = sh.op_lock.lock().await;
    at_once("a higher one", engine.set_share_limits(&hash, own(5.0))).await;
    assert_eq!(reason(), None);
}

/// Two in a row, whichever of them comes to the limiter last: the later one holds.
#[tokio::test]
async fn the_later_of_two_changes_holds() {
    let (_dir, engine, hash, sessions) = running().await;
    let sh = engine.shared.clone();
    let _long_command = sh.op_lock.lock().await;
    let (first, second) = (engine.set_limits(Some(100), None), engine.set_limits(Some(200), None));
    second.await.unwrap();
    first.await.unwrap();
    assert_eq!(sh.upload_limiter.get_upload_bps(), kib(200));
    let limits = |up| engine.set_torrent_limits(&hash, Some(up), None, None);
    let (first, second) = (limits(100), limits(200));
    second.await.unwrap();
    first.await.unwrap();
    let handle = torrent_handle(sessions.intake.as_ref(), &hash).unwrap();
    assert_eq!(handle.ratelimits().upload_bps, kib(200));
    // One that is late with its look at the settings gives what holds now.
    sh.store.lock().settings.upload_limit_kib = Some(300);
    sh.bring_into_force();
    assert_eq!(sh.upload_limiter.get_upload_bps(), kib(300));
}

/// The disk refuses a change after somebody else has given it to the limiter already: it goes there too.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_is_not_saved_does_not_stay_in_force() {
    let (_dir, engine, hash, sessions) = running().await;
    let sh = engine.shared.clone();
    let list = engine.data_dir().join("seeds.json");
    engine.set_limits(Some(100), Some(100)).await.unwrap();
    engine.set_torrent_limits(&hash, Some(20), None, None).await.unwrap();
    let intake = sessions.intake.as_ref().unwrap();
    let handle = torrent_handle(Some(intake), &hash).unwrap();
    let now = || (sh.upload_limiter.get_upload_bps(), intake.ratelimits.get_download_bps(), handle.ratelimits().upload_bps);

    for of_torrent in [false, true] {
        // The disk is busy with a save for the counters.
        let disk = Stalled::writes_of(&list);
        sh.store.lock().seeds[0].uploaded_total += 1;
        let counters = tokio::spawn({
            let sh = sh.clone();
            async move { sh.save_list().await }
        });
        disk.wait_for_a_write();
        let change = if of_torrent {
            tokio::spawn(engine.set_torrent_limits(&hash, Some(90), None, None))
        } else {
            tokio::spawn(engine.set_limits(Some(900), Some(900)))
        };
        let is_changed = || {
            let store = sh.store.lock();
            store.settings.upload_limit_kib == Some(900) || store.seeds[0].up_limit_kib == Some(90)
        };
        while !is_changed() {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        // Another command has changed something meanwhile, or a session came into its place.
        sh.bring_into_force();
        sh.bring_limits_into_force(intake, |_| true);
        assert_ne!(now(), (kib(100), kib(100), kib(20)));
        saves_fail_after(&list, 0);
        drop(disk);
        counters.await.unwrap().unwrap();
        assert!(change.await.unwrap().is_err());
        saves_work_again(&list);
        assert_eq!(now(), (kib(100), kib(100), kib(20)), "of a torrent: {of_torrent}");
    }
}

/// The settings change while a session is on its way: it is made from older ones, and has the last ones once it is there.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_session_that_starts_has_the_limits_of_now() {
    let dir = tempfile::tempdir().unwrap();
    let engine = offline(dir.path());
    let sh = engine.shared.clone();
    {
        let mut store = sh.store.lock();
        let s = &mut store.settings;
        (s.intake_dht, s.intake_lsd, s.intake_upnp, s.intake_utp) = (false, false, false, false);
    }
    let long_command = sh.op_lock.lock().await;
    let mut n = 100;
    {
        let mut start = pin!(sh.start_intake());
        while poll!(&mut start).is_pending() {
            // As a command does that finds no session yet.
            if sh.session(Kind::Intake).is_none() {
                n += 1;
                let settings = &mut sh.store.lock().settings;
                (settings.download_limit_kib, settings.rules.max_peer_requests) = (Some(n), Some(n));
            }
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
    }
    let session = sh.session(Kind::Intake).expect("it is up");
    assert!(n > 100, "nothing changed while it started");
    assert_eq!(session.ratelimits.get_download_bps(), kib(n));
    let rules = sh.store.lock().settings.rules.for_session(Kind::Intake);
    assert_eq!(session.peer_rules().max_peer_requests, rules.max_peer_requests);
    drop(long_command);
    engine.shutdown().await;
}

/// The same for a torrent: it goes into its session by a copy of its record that is older than its limits.
#[tokio::test]
async fn a_torrent_that_comes_in_has_the_limits_of_now() {
    let (dir, engine, hash) = storage_tests::setup().await;
    let sh = engine.shared.clone();
    let session = session_with_slots(dir.path(), "session-intake", 0).await;
    sh.view.lock().sessions.intake = Some(session.clone());
    let copy = sh.seed(&hash).unwrap();
    let _long_command = sh.op_lock.lock().await;
    at_once("its limits", engine.set_torrent_limits(&hash, Some(30), None, Some(6))).await;
    sh.attach(&session, &copy, Vec::new(), false).await;
    let handle = torrent_handle(Some(&session), &hash).unwrap();
    assert_eq!((handle.ratelimits().upload_bps, handle.peer_limit()), (kib(30), Some(6)));
}

/// A removal at a limit has looked and waits to change the list. The limit goes, and that is answered: the download stays.
#[tokio::test]
async fn a_limit_lifted_at_the_last_moment_keeps_the_download() {
    let (dir, engine, hash) = storage_tests::setup().await;
    let sh = engine.shared.clone();
    let file = dir.path().join("in/file");
    std::fs::write(&file, b"keep").unwrap();
    sh.edit_seed(&hash, |s| {
        s.finished_unix = Some(1);
        s.set_share_limits(SeedLimits {
            seed_time_mins: LimitChoice::Own(0),
            action: Some(ShareAction::RemoveWithFiles),
            ..Default::default()
        });
        s.set_pause_reason(Some(PauseReason::Ratio));
        Ok(())
    })
    .await
    .unwrap();
    let saving = sh.commits.lock().await;
    let none = SeedLimits { seed_time_mins: LimitChoice::Unlimited, ..Default::default() };
    let mut lifted = pin!(sh.set_share_limits(&hash, none));
    let mut removal = pin!(sh.remove_at_limit(&hash, true));
    assert!(poll!(&mut lifted).is_pending());
    assert!(poll!(&mut removal).is_pending());
    assert!(sh.op_lock.try_lock().is_err(), "the removal is past its first look");
    drop(saving);
    let (lifted, removal) = tokio::join!(lifted, removal);
    lifted.unwrap();
    removal.unwrap();
    assert_eq!(sh.seed(&hash).unwrap().share_limits(), none);
    assert_eq!(std::fs::read(&file).unwrap(), b"keep");
}
