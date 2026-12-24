//! The whole engine through the tunnel inside the program (issue #75): the downloads and Air are bound to a
//! network of our own as to an adapter. At its other end stand a tracker, a seeder and a leecher, which
//! nobody can reach any other way: their addresses exist only in the tunnel.

use std::{
    net::{Ipv4Addr, SocketAddr},
    path::Path,
    sync::Arc,
    time::Duration,
};

use bolttorrent_core::{AddRequest, Engine, IntakeLink, Kind, SeedState, Source};
use bolttorrent_vpn::{
    testing::{CLIENT, SERVER, Server, conf},
    wg::Tunnel,
};
use librqbit::{
    AddTorrent, AddTorrentOptions, CreateTorrentOptions, ListenerMode, ListenerOptions, Session, SessionOptions,
    create_torrent,
    dualstack::{Registration, VirtualNet, register},
    spawn_utils::BlockingSpawner,
};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

use crate::common::{FakeProbe, init_logs, intake, noise, row, test_config, wait_until};

/// A tracker behind the tunnel, on port 80 of the server: it names one peer, the server's `peer`.
fn tracker(server: &Server, peer: u16) -> Arc<parking_lot::Mutex<Vec<SocketAddr>>> {
    let asked = Arc::new(parking_lot::Mutex::new(Vec::new()));
    let (l, log) = (server.listen(80).unwrap(), asked.clone());
    tokio::spawn(async move {
        while let Ok((mut s, from)) = std::future::poll_fn(|cx| l.poll_accept(cx)).await {
            log.lock().push(from);
            tokio::spawn(async move {
                let mut head = Vec::new();
                while !head.ends_with(b"\r\n\r\n") {
                    head.push(s.read_u8().await?);
                }
                let mut body = b"d8:completei1e10:incompletei0e8:intervali2e5:peers6:".to_vec();
                body.extend(SERVER.octets());
                body.extend(peer.to_be_bytes());
                body.push(b'e');
                s.write_all(format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n", body.len()).as_bytes()).await?;
                s.write_all(&body).await?;
                s.shutdown().await
            });
        }
    });
    asked
}

struct Made {
    hash: String,
    torrent: Vec<u8>,
    bytes: Vec<u8>,
}

async fn make(dir: &Path, name: &str) -> Made {
    std::fs::create_dir_all(dir).unwrap();
    let bytes = noise(75, 3_000_000);
    std::fs::write(dir.join(name), &bytes).unwrap();
    let options = CreateTorrentOptions {
        trackers: vec![format!("http://{SERVER}/announce")],
        piece_length: Some(64 * 1024),
        ..Default::default()
    };
    let made = create_torrent(&dir.join(name), options, &BlockingSpawner::new(2)).await.unwrap();
    Made { hash: made.as_info().info_hash.as_string(), torrent: made.as_bytes().unwrap().to_vec(), bytes }
}

/// A client at the other end of the tunnel.
async fn there(server: &Server, dir: &Path, port: u16) -> Arc<Session> {
    let options = SessionOptions {
        dht: None,
        disable_trackers: true,
        disable_local_service_discovery: true,
        bind_device_name: Some(server.system_name()),
        ipv4_only: true,
        listen: Some(ListenerOptions {
            mode: ListenerMode::TcpAndUtp,
            listen_addr: (Ipv4Addr::UNSPECIFIED, port).into(),
            ipv4_only: true,
            ..Default::default()
        }),
        ..Default::default()
    };
    Session::new_with_opts(dir.to_owned(), options).await.unwrap()
}

struct World {
    server: Arc<Server>,
    known: Registration,
    _tunnel: Registration,
    name: String,
}

/// A server and a tunnel to it under a name of this test's.
async fn world(name: &str) -> World {
    let server = Arc::new(Server::start("127.0.0.1:0".parse().unwrap(), None).await);
    let tunnel = Tunnel::start(name, "Test VPN", conf(server.at, None));
    World { known: register(server.clone()), _tunnel: register(tunnel), server, name: format!("vpn:{name}") }
}

/// `air`: its adapter is looked for.
fn start(dir: &Path, air: bool) -> Engine {
    Engine::start(test_config(dir), FakeProbe::new("", air), tokio::runtime::Handle::current()).unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn downloads_go_through_the_tunnel_and_stop_with_it() {
    init_logs();
    let tmp = tempfile::tempdir().unwrap();
    let world = world("e2e-downloads").await;
    let server = world.server;
    let made = make(&tmp.path().join("there"), "film.bin").await;
    let seeder = there(&server, &tmp.path().join("there"), 7001).await;
    let options = AddTorrentOptions { overwrite: true, ..Default::default() };
    let seeding = seeder.add_torrent(AddTorrent::from_bytes(made.torrent.clone()), Some(options)).await.unwrap();
    seeding.into_handle().unwrap().wait_until_completed().await.unwrap();
    let asked = tracker(&server, 7001);

    let engine = start(tmp.path(), false);
    // Chosen before it is there, like an adapter: waited for.
    engine.set_intake_adapter(Some("vpn:not-there".into())).await.unwrap();
    wait_until("the downloads wait", 10, || matches!(&engine.snapshot().intake_link, IntakeLink::Error { reason } if reason.contains("VPN"))).await;
    engine.set_intake_adapter(Some(world.name.clone())).await.unwrap();
    wait_until("the downloads are up", 30, || matches!(engine.snapshot().intake_link, IntakeLink::Up { .. })).await;

    let file = tmp.path().join("film.torrent");
    std::fs::write(&file, &made.torrent).unwrap();
    engine.add_request(intake(Source::File(file), tmp.path().join("here"))).await.unwrap();
    wait_until("downloaded", 60, || row(&engine, &made.hash).progress_bytes == made.bytes.len() as u64).await;
    wait_until("on the disk", 10, || std::fs::read(tmp.path().join("here/film.bin")).is_ok_and(|b| b == made.bytes)).await;
    assert!(asked.lock().iter().all(|from| from.ip() == CLIENT), "the tracker sees the address in the tunnel: {:?}", asked.lock());
    assert!(!asked.lock().is_empty());

    // The server goes: nobody is left behind it, and the downloads stop instead of going another way.
    seeder.stop().await;
    assert!(matches!(engine.snapshot().intake_link, IntakeLink::Up { .. }));
    drop((seeder, server, world.known));
    wait_until("stopped", 60, || !matches!(engine.snapshot().intake_link, IntakeLink::Up { .. })).await;
    engine.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn air_seeds_through_the_same_tunnel_to_who_comes() {
    init_logs();
    let tmp = tempfile::tempdir().unwrap();
    let world = world("e2e-air").await;
    let server = world.server.clone();
    // It opens one port, and Air has something to give.
    *server.opens.lock() = Some(50_505);
    let made = make(&tmp.path().join("mine"), "release.bin").await;
    let engine = start(tmp.path(), true);
    // Both networks of the program through one VPN.
    engine.set_intake_adapter(Some(world.name.clone())).await.unwrap();
    engine.set_air_adapter(Some(world.name.clone())).await.unwrap();
    wait_until("Air is up", 30, || engine.snapshot().link.is_up()).await;
    wait_until("the downloads are up", 30, || matches!(engine.snapshot().intake_link, IntakeLink::Up { .. })).await;

    let file = tmp.path().join("release.torrent");
    std::fs::write(&file, &made.torrent).unwrap();
    let request = AddRequest { kind: Kind::Air, ratio_limit: None, ..intake(Source::File(file), tmp.path().join("mine")) };
    engine.add_request(request).await.unwrap();
    wait_until("seeding", 30, || row(&engine, &made.hash).state == SeedState::Seeding).await;
    // Until now it was the downloads'.
    assert!(matches!(engine.snapshot().intake_link, IntakeLink::Up { listen_port: Some(50_505) }), "{:?}", engine.snapshot().intake_link);
    engine.set_intake_adapter(None).await.unwrap();
    engine.set_air_adapter(None).await.unwrap();
    engine.set_air_adapter(Some(world.name.clone())).await.unwrap();
    engine.set_intake_adapter(Some(world.name.clone())).await.unwrap();
    wait_until("Air is up", 30, || engine.snapshot().link.is_up()).await;
    wait_until("the downloads are up", 30, || matches!(engine.snapshot().intake_link, IntakeLink::Up { .. })).await;

    let listen = match engine.snapshot().link.clone() {
        bolttorrent_core::Link::Up { listen: Some(addr), .. } => addr,
        other => panic!("{other:?}"),
    };
    assert_eq!(listen, (CLIENT, 50_505).into(), "it listens in the tunnel, at the port that is open");
    let leecher = there(&server, &tmp.path().join("got"), 7002).await;
    let options = AddTorrentOptions { initial_peers: Some(vec![listen]), ..Default::default() };
    let got = leecher.add_torrent(AddTorrent::from_bytes(made.torrent.clone()), Some(options)).await.unwrap();
    tokio::time::timeout(Duration::from_secs(60), got.into_handle().unwrap().wait_until_completed()).await.unwrap().unwrap();
    assert!(std::fs::read(tmp.path().join("got/release.bin")).unwrap() == made.bytes);
    leecher.stop().await;
    engine.shutdown().await;
}
