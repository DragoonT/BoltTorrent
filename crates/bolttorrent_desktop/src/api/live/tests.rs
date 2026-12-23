use super::*;
use super::convert::convert_snapshot;

#[test]
fn converts_a_core_snapshot() {
    let mut source = core::Snapshot::empty("Adapter not ready");
    source.link = core::Link::Up {
        adapter: core::AdapterInfo {
            name: "Loopback".into(),
            index: 1,
            ipv4: Some(std::net::Ipv4Addr::LOCALHOST),
            ipv6: None,
        },
        listen: Some("127.0.0.1:51413".parse().unwrap()),
    };
    source.settings.speed_mode = core::SpeedMode::Quiet;
    source.settings.intake_encryption = core::EncryptionMode::Require;
    source.blocklist_count = 7;
    let mut up_hours = vec![0; 24];
    up_hours[23] = 37;
    source.torrents.push(core::TorrentRow {
        name: "Shown name".into(),
        kind: core::Kind::Intake,
        state: core::SeedState::Checking { fraction: 0.25 },
        pause_reason: Some(core::PauseReason::Queue),
        up_speed_bps: 1024,
        copy_marks: vec![core::store::CopyMark {
            copies: 2,
            at_unix: None,
        }],
        up_hours: up_hours.clone(),
        stalled_secs: 7200,
        running_secs: 400,
        lone_pieces: Some(3),
        ..Default::default()
    });
    source.air_reach.hours[23] = Some(AirHour {
        incoming: 4,
        up_secs: 60,
    });

    let converted = convert_snapshot(&source, 2048, (true, false), "WireGuard", |_| "video");
    assert_eq!(
        converted.link,
        Link::Up {
            adapter: "Loopback".into(),
            address: "127.0.0.1".into(),
            listen_port: Some(51413),
        }
    );
    // Gone or looked for, the adapter keeps the name config.toml gives it (audit 5: the
    // window used to write "TorrentVPN" whatever the adapter was called).
    let gone = core::Snapshot::empty("Adapter \"WireGuard\" not found");
    let waiting = convert_snapshot(&gone, 0, (true, false), "WireGuard", |_| "video");
    assert!(matches!(waiting.link, Link::Waiting { .. }));
    assert_eq!(waiting.link.adapter(), "WireGuard");
    assert!(converted.settings.dht && !converted.settings.utp);
    assert_eq!(converted.settings.quiet_upload_bps, 2048);
    assert_eq!(converted.settings.speed_mode, SpeedMode::Quiet);
    assert_eq!(converted.settings.intake_encryption, Encryption::Require);
    assert_eq!(converted.settings.blocklist_count, 7);
    let torrent = &converted.torrents[0];
    assert_eq!(torrent.name, "Shown name");
    assert_eq!(torrent.kind, Kind::Intake);
    assert_eq!(torrent.state, StateName::Checking);
    assert_eq!(torrent.check_fraction, Some(0.25));
    assert_eq!(torrent.pause_reason, Some(PauseReason::Queue));
    assert_eq!(torrent.up_bps, 1024);
    assert_eq!(torrent.content, ContentHint::Video);
    assert_eq!(
        torrent.copy_marks,
        [CopyMark {
            copies: 2,
            at_unix: None
        }]
    );
    assert_eq!(torrent.up_hours, up_hours);
    assert_eq!(
        (torrent.stalled_secs, torrent.running_secs, torrent.lone_pieces),
        (7200, 400, Some(3))
    );
    assert_eq!(converted.air_reach.hours, source.air_reach.hours);
}

/// The engine's ranks have gaps where downloads finished; the window counts the places the
/// engine's own `move_in_queue` takes.
#[test]
fn places_in_the_queue_have_no_gaps_of_finished_downloads() {
    let mut source = core::Snapshot::empty("");
    for (name, finished, queue_pos) in [
        ("done", true, None),
        ("done too", true, None),
        ("next", false, Some(2)),
        ("last", false, Some(5)),
    ] {
        source.torrents.push(core::TorrentRow {
            name: name.into(),
            kind: core::Kind::Intake,
            state: core::SeedState::Queued,
            finished,
            queue_pos,
            ..Default::default()
        });
    }
    let got = convert_snapshot(&source, 0, (true, true), "", |_| "video");
    let places: Vec<_> = got.torrents.iter().map(|t| t.queue_pos).collect();
    assert_eq!(places, [None, None, Some(0), Some(1)]);
}

/// The web interface asks to quit: the window is told, and goes on hearing from the engine
/// for as long as it is open.
#[test]
fn an_outside_request_to_quit_does_not_deafen_the_window() {
    let rt = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    rt.block_on(async {
        let (services, source) = tokio::sync::broadcast::channel(8);
        let (tx, events) = async_channel::unbounded();
        let (window, actions) = async_channel::unbounded();
        assert!(services.send(ServiceEvent::ExitRequested).is_ok());
        assert!(services.send(ServiceEvent::RssChanged).is_ok());
        drop(services);
        relay(source, tx, window, |_| unreachable!()).await;
        assert_eq!(actions.recv().await.unwrap(), WindowAction::Exit);
        assert!(matches!(events.recv().await, Ok(BackendEvent::RssChanged)));
    });
}

/// Issue #37: settings brought in from a file reach the open window, also from the Web UI.
#[test]
fn imported_settings_are_told_to_the_window() {
    let rt = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    rt.block_on(async {
        let (services, source) = tokio::sync::broadcast::channel(8);
        let (tx, _events) = async_channel::unbounded();
        let (window, actions) = async_channel::unbounded();
        assert!(services.send(ServiceEvent::SettingsImported).is_ok());
        drop(services);
        relay(source, tx, window, |_| unreachable!()).await;
        assert_eq!(actions.recv().await.unwrap(), WindowAction::SettingsImported);
    });
}
