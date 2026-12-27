//! BoltTorrent: peers through a SOCKS5 proxy.

use std::{
    net::{IpAddr, Ipv6Addr, SocketAddr},
    sync::Arc,
    time::Duration,
};

use parking_lot::Mutex;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
};

use crate::{
    AddTorrent, AddTorrentOptions, ConnectionOptions, CreateTorrentOptions, Session, SessionOptions,
    create_torrent, spawn_utils::BlockingSpawner, tests::test_util::create_new_file_with_random_content,
};

/// A proxy that writes down where it is sent, and gets nowhere.
struct FakeProxy {
    port: u16,
    asked: Arc<Mutex<Vec<SocketAddr>>>,
}

impl FakeProxy {
    async fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let asked: Arc<Mutex<Vec<SocketAddr>>> = Default::default();
        let to = asked.clone();
        tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                let to = to.clone();
                tokio::spawn(async move {
                    let target = Self::answer(stream).await.unwrap();
                    to.lock().push(target);
                });
            }
        });
        Self { port, asked }
    }

    async fn answer(mut s: TcpStream) -> std::io::Result<SocketAddr> {
        let mut hello = [0u8; 2];
        s.read_exact(&mut hello).await?;
        s.read_exact(&mut vec![0u8; hello[1].into()]).await?;
        s.write_all(&[5, 0]).await?;
        let mut head = [0u8; 4];
        s.read_exact(&mut head).await?;
        let ip = match head[3] {
            1 => IpAddr::from(s.read_u32().await?.to_be_bytes()),
            4 => Ipv6Addr::from(s.read_u128().await?).into(),
            other => panic!("an address of kind {other}"),
        };
        let target = SocketAddr::new(ip, s.read_u16().await?);
        // "Host unreachable".
        s.write_all(&[5, 4, 0, 1, 0, 0, 0, 0, 0, 0]).await?;
        Ok(target)
    }
}

/// Whom the proxy is asked for when a download knows `peers`.
async fn asked_for(ipv4_only: bool, peers: &[&str]) -> Vec<SocketAddr> {
    let proxy = FakeProxy::start().await;
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("data.bin");
    create_new_file_with_random_content(&file, 30_000);
    let torrent = create_torrent(&file, CreateTorrentOptions::default(), &BlockingSpawner::new(1)).await.unwrap();
    let out = dir.path().join("out");
    let options = SessionOptions {
        dht: None,
        disable_trackers: true,
        disable_local_service_discovery: true,
        ipv4_only,
        connect: Some(ConnectionOptions {
            // By its name, which has an address of IPv6 too on most systems: nobody is there.
            proxy_url: Some(format!("socks5://localhost:{}", proxy.port)),
            ..Default::default()
        }),
        ..Default::default()
    };
    let session = Session::new_with_opts(out, options).await.unwrap();
    let mut peers: Vec<SocketAddr> = peers.iter().map(|p| p.parse().unwrap()).collect();
    let add = AddTorrentOptions { initial_peers: Some(peers.clone()), ..Default::default() };
    session.add_torrent(AddTorrent::from_bytes(torrent.as_bytes().unwrap()), Some(add)).await.unwrap();
    peers.sort();
    let all = async {
        loop {
            let mut asked = proxy.asked.lock().clone();
            asked.sort();
            asked.dedup();
            if asked == peers {
                return asked;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    let asked = tokio::time::timeout(Duration::from_secs(10), all).await;
    session.stop().await;
    asked.unwrap_or_else(|_| proxy.asked.lock().clone())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_proxy_is_found_by_its_name() {
    let peers = ["203.0.113.5:6881", "203.0.113.6:6881", "[2001:db8::5]:6881"];
    assert_eq!(asked_for(false, &peers).await.len(), 3);
}

/// Issue #128: our own side has no IPv6, and that is nothing to the proxy.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_proxy_is_asked_for_ipv6_peers_from_an_adapter_without_ipv6() {
    let asked = asked_for(true, &["203.0.113.5:6881", "[2001:db8::5]:6881"]).await;
    assert_eq!(asked, ["203.0.113.5:6881".parse().unwrap(), "[2001:db8::5]:6881".parse().unwrap()]);
}
